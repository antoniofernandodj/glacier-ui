use crate::ContextMap;
use iced::widget::tooltip::Position as TooltipPosition;
use iced::widget::{
    Space, Stack, Tooltip, button, checkbox, column, combo_box, container, image, mouse_area,
    pick_list, pin, progress_bar, radio, row, rule, scrollable, slider, svg, text, text_editor,
    text_input, vertical_slider,
};
use std::cell::RefCell;
use std::collections::HashMap;

/// Chave **global** onde vive a seção selecionada de um `timeedit`, no
/// formato `"chave-do-app:<h|m|s>"`.
///
/// Global porque foco é global: só uma seção da tela inteira pode estar
/// selecionada por vez. A identidade da instância viaja no valor, e é ela que
/// mantém dois `timeedit` independentes. Mesma família do `__drag_key`.
pub(crate) const TIMEEDIT_SEL_CONTEXT: &str = "__timeedit";

/// A seção selecionada de um `datetimeedit`, com a configuração da instância
/// dona dela — tudo numa chave global do motor (`__timeedit`), porque só uma
/// seção da tela pode estar selecionada por vez.
///
/// Ela carrega mais do que a identidade porque o **teclado** é tratado no
/// `update` do motor, que recebe a tecla solta e não tem o nó do widget em mãos:
/// sem `data`/`hora`/`segundos` ele não sabe serializar o valor, sem
/// `dia_primeiro` não sabe a ordem das seções para o ← →, e sem `acao` não sabe
/// se grava a chave ou delega ao app.
///
/// Formato: `chave|secao|dtsf|buf|acao` (`dtsf` = quatro `0`/`1`). `acao` vem
/// por último e é o resto da string, então uma ação com `|` no nome não quebra.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TimeEditSel {
    pub chave: String,
    pub secao: String,
    pub data: bool,
    pub hora: bool,
    pub segundos: bool,
    pub dia_primeiro: bool,
    /// Algarismos já digitados nesta seção desde que ela foi selecionada.
    pub buf: String,
    pub acao: String,
}

/// O que o teclado pode fazer com a seção selecionada de um
/// `datetimeedit` — o teclado do `QDateTimeEdit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeEditKey {
    /// ▲ / ▼: mesmo passo dos botões de seta, na seção selecionada.
    Passo(i8),
    /// ← / →: move a seleção entre as seções, sem alterar valor.
    Move(i8),
    /// Um algarismo digitado na seção selecionada.
    Algarismo(u8),
}

impl TimeEditSel {
    pub fn serializa(&self) -> String {
        let b = |v: bool| if v { '1' } else { '0' };
        format!(
            "{}|{}|{}{}{}{}|{}|{}",
            self.chave,
            self.secao,
            b(self.data),
            b(self.hora),
            b(self.segundos),
            b(self.dia_primeiro),
            self.buf,
            self.acao
        )
    }

    pub fn parse(bruto: Option<&String>) -> Option<Self> {
        let bruto = bruto?.as_str();
        if bruto.is_empty() {
            return None;
        }
        let mut it = bruto.splitn(5, '|');
        let chave = it.next()?.to_string();
        let secao = it.next()?.to_string();
        let flags: Vec<char> = it.next()?.chars().collect();
        if flags.len() < 4 || chave.is_empty() || secao.is_empty() {
            return None;
        }
        let buf = it.next().unwrap_or("").to_string();
        let acao = it.next().unwrap_or("").to_string();
        Some(Self {
            chave,
            secao,
            data: flags[0] == '1',
            hora: flags[1] == '1',
            segundos: flags[2] == '1',
            dia_primeiro: flags[3] == '1',
            buf,
            acao,
        })
    }
}

/// Um instante como as seções do `datetimeedit` o tratam. Sem dependência de
/// datas: o que o widget precisa é somar 1 numa seção e saber quantos dias o mês
/// tem — quatro linhas de aritmética, não um crate.
///
/// E é aritmética *anti*-calendário de propósito: cada seção vira dentro de si
/// (ver [`Instante::passo`]), que é o oposto do que um `NaiveDateTime` faria.
/// Foi um dos dois motivos de a decisão `chrono` vs. `time` (`PLANO_WIDGETS.md`
/// §4) ter sido fechada pela negativa na 0.72 — o outro é o global `date` do
/// prelúdio Luau, que cobre a aritmética de verdade sem crate nenhuma.
#[derive(Clone, Copy)]
pub(crate) struct Instante {
    ano: i64,
    mes: i64,
    dia: i64,
    hora: i64,
    min: i64,
    seg: i64,
}

/// Quantos dias tem o mês — com a regra de bissexto completa (múltiplo de 4,
/// exceto séculos que não são múltiplos de 400).
fn dias_no_mes(ano: i64, mes: i64) -> i64 {
    match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if ano % 4 == 0 && (ano % 100 != 0 || ano % 400 == 0) => 29,
        2 => 28,
        _ => 31,
    }
}

/// Dias decorridos desde 1970-01-01 — o `days_from_civil` de Howard Hinnant,
/// que é a forma fechada de contar dias sem tabela nem laço.
///
/// Existe por uma razão só: descobrir **em que dia da semana um mês começa**,
/// que é a única coisa que a grade do `calendar` precisa e que o `Instante`
/// não sabia dizer. O `PLANO_WIDGETS.md` §4 afirmava que isto já existia do
/// lado Rust; não existia — só no `prelude.luau`.
pub(crate) fn days_from_civil(ano: i64, mes: i64, dia: i64) -> i64 {
    let ano = if mes <= 2 { ano - 1 } else { ano };
    let era = if ano >= 0 { ano } else { ano - 399 } / 400;
    let yoe = ano - era * 400; // [0, 399]
    let mp = (mes + 9) % 12; // março = 0 — é o que faz o bissexto cair no fim
    let doy = (153 * mp + 2) / 5 + dia - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146097 + doe - 719468
}

/// 0 = domingo … 6 = sábado. (1970-01-01 foi uma quinta: `0 + 4 = 4`.)
pub(crate) fn dia_da_semana(ano: i64, mes: i64, dia: i64) -> i64 {
    (days_from_civil(ano, mes, dia) + 4).rem_euclid(7)
}

impl Instante {
    /// Lê `YYYY-MM-DD`, `HH:MM[:SS]` ou os dois separados por espaço. Tolerante
    /// de propósito: o que não parseia cai no default, para o campo nunca
    /// renderizar quebrado nem engolir a digitação de um app que ainda não
    /// semeou a chave.
    pub(crate) fn parse(bruto: &str) -> Self {
        let mut eu = Self {
            ano: 2000,
            mes: 1,
            dia: 1,
            hora: 0,
            min: 0,
            seg: 0,
        };
        let bruto = bruto.trim();
        let (parte_data, parte_hora) = match bruto.split_once([' ', 'T']) {
            Some((d, h)) => (Some(d), Some(h)),
            None if bruto.contains(':') => (None, Some(bruto)),
            None if bruto.contains('-') => (Some(bruto), None),
            None => (None, None),
        };
        if let Some(d) = parte_data {
            let mut it = d.split('-');
            eu.ano = it.next().and_then(|v| v.parse().ok()).unwrap_or(eu.ano);
            eu.mes = it.next().and_then(|v| v.parse().ok()).unwrap_or(eu.mes);
            eu.dia = it.next().and_then(|v| v.parse().ok()).unwrap_or(eu.dia);
        }
        if let Some(h) = parte_hora {
            let mut it = h.split(':');
            eu.hora = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
            eu.min = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
            eu.seg = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        }
        eu.normalizar();
        eu
    }

    /// Puxa cada campo para dentro da sua faixa. O dia é o único que depende
    /// dos outros: 31 de janeiro vira 28/29 de fevereiro ao trocar o mês, como
    /// o `QDateEdit` faz.
    fn normalizar(&mut self) {
        self.ano = self.ano.clamp(1, 9999);
        self.mes = self.mes.clamp(1, 12);
        self.dia = self.dia.clamp(1, dias_no_mes(self.ano, self.mes));
        self.hora = self.hora.clamp(0, 23);
        self.min = self.min.clamp(0, 59);
        self.seg = self.seg.clamp(0, 59);
    }

    /// O que vai para a chave de contexto — **sempre ISO**, independentemente da
    /// ordem em que as seções são desenhadas.
    pub(crate) fn serializa(&self, data: bool, hora: bool, segundos: bool) -> String {
        let d = format!("{:04}-{:02}-{:02}", self.ano, self.mes, self.dia);
        let h = if segundos {
            format!("{:02}:{:02}:{:02}", self.hora, self.min, self.seg)
        } else {
            format!("{:02}:{:02}", self.hora, self.min)
        };
        match (data, hora) {
            (true, true) => format!("{d} {h}"),
            (true, false) => d,
            _ => h,
        }
    }

    /// Soma `delta` numa seção. Cada uma vira **dentro de si** — mexer no
    /// minuto não empurra a hora —, que é o `wrapping` do `QAbstractSpinBox` e
    /// o que "editar por seção" quer dizer. O ano é a exceção: satura, porque
    /// virar de 9999 para 1 nunca é o que alguém quis.
    pub(crate) fn passo(&self, secao: &str, delta: i64) -> Self {
        let mut n = *self;
        match secao {
            "y" => n.ano = (n.ano + delta).clamp(1, 9999),
            "M" => n.mes = (n.mes - 1 + delta).rem_euclid(12) + 1,
            "d" => {
                let teto = dias_no_mes(n.ano, n.mes);
                n.dia = (n.dia - 1 + delta).rem_euclid(teto) + 1;
            }
            "m" => n.min = (n.min + delta).rem_euclid(60),
            "s" => n.seg = (n.seg + delta).rem_euclid(60),
            _ => n.hora = (n.hora + delta).rem_euclid(24),
        }
        // Trocar mês/ano pode ter deixado o dia fora da faixa (31/03 -> 31/02).
        n.dia = n.dia.min(dias_no_mes(n.ano, n.mes));
        n
    }

    /// Faixa válida de uma seção, e quantos dígitos ela comporta. O dia depende
    /// do mês corrente — 31/01 aceita "31", 31/02 não.
    fn faixa(&self, secao: &str) -> (i64, i64, usize) {
        match secao {
            "y" => (1, 9999, 4),
            "M" => (1, 12, 2),
            "d" => (1, dias_no_mes(self.ano, self.mes), 2),
            "m" | "s" => (0, 59, 2),
            _ => (0, 23, 2),
        }
    }

    /// Grava um valor cru numa seção, sem mexer nas outras.
    fn com_secao(&self, secao: &str, valor: i64) -> Self {
        let mut n = *self;
        match secao {
            "y" => n.ano = valor,
            "M" => n.mes = valor,
            "d" => n.dia = valor,
            "m" => n.min = valor,
            "s" => n.seg = valor,
            _ => n.hora = valor,
        }
        n.normalizar();
        n
    }

    /// Digita um algarismo na seção selecionada, no modelo do `QDateTimeEdit`.
    ///
    /// `buf` são os algarismos já digitados NESTA seção desde que ela foi
    /// selecionada — ele existe porque o valor gravado na chave é normalizado
    /// (um "0" digitado num mês vira 1) e portanto não serve para reconstruir o
    /// que a pessoa está no meio de digitar.
    ///
    /// Devolve `(instante, buf_novo, avancar)`. `avancar` é verdadeiro quando a
    /// seção não comporta mais nenhum algarismo — ou porque encheu (`23` numa
    /// hora), ou porque qualquer próximo algarismo estouraria a faixa (`5` numa
    /// hora: não existe `5X` válido). É o que faz digitar "0930" numa hora
    /// atravessar as duas seções sozinho, como no Qt.
    pub(crate) fn digita(&self, secao: &str, algarismo: u8, buf: &str) -> (Self, String, bool) {
        let (min, max, max_digitos) = self.faixa(secao);
        let candidato_txt = format!("{buf}{algarismo}");
        // Estourou a faixa (ou o número de casas): recomeça a seção com este
        // algarismo, em vez de recusar a tecla — é o que o Qt faz, e é o que
        // deixa corrigir um engano sem apagar nada.
        let (valor, buf_novo) = match candidato_txt.parse::<i64>() {
            Ok(v) if v <= max && candidato_txt.len() <= max_digitos => (v, candidato_txt),
            _ => (i64::from(algarismo), algarismo.to_string()),
        };
        let cheio = buf_novo.len() >= max_digitos;
        let sem_futuro = valor * 10 > max;
        // O valor vai para a chave sempre dentro da faixa: um "0" digitado num
        // mês mostra 01 e não um mês zero. O `buf` guarda o "0" cru, então o
        // algarismo seguinte ainda compõe "05" corretamente.
        (
            self.com_secao(secao, valor.clamp(min, max)),
            buf_novo,
            cheio || sem_futuro,
        )
    }
}

/// As seções de um `datetimeedit` na ordem em que aparecem na tela — a mesma
/// que o render monta. Existe à parte porque o teclado (setas ← →, e o avanço
/// automático ao encher uma seção) precisa da ordem sem ter o nó em mãos.
pub(crate) fn secoes_visiveis(
    data: bool,
    hora: bool,
    segundos: bool,
    dia_primeiro: bool,
) -> Vec<&'static str> {
    let mut v = Vec::new();
    if data {
        v.extend_from_slice(if dia_primeiro {
            &["d", "M", "y"][..]
        } else {
            &["y", "M", "d"][..]
        });
    }
    if hora {
        v.push("h");
        v.push("m");
        if segundos {
            v.push("s");
        }
    }
    v
}

/// Casas decimais que a saída de um `Slider` deve ter/// Casas decimais que a saída de um `Slider` deve ter, deduzidas do `step`
/// **como escrito no markup** (`"0.05"` → 2). Sem isto, arrastar um passo
/// fracionário grava `0.30000001192092896` na chave de contexto.
///
/// Irmã da `casas_decimais` de [`crate::builtins::spin_box`] — mesma ideia,
/// entradas diferentes: lá o `step` já é texto o tempo todo, aqui ele também
/// vira `f32` para o `.step()` do iced, e o texto é preservado só para isto
/// (ver `NodeType::Slider::step_raw`). Deduzir do `f32` daria `0.1` → `0.1000000015`.
fn casas_decimais_do_step(step: &str) -> usize {
    match step.trim().split_once('.') {
        Some((_, decimais)) => decimais.trim().len().min(6),
        None => 0,
    }
}

/// One option of a `Select`: `label` is shown, `value` is dispatched. Equality
/// (used by `pick_list` to mark the current selection) is by `value` only.
#[derive(Debug, Clone)]
pub struct SelectOption {
    pub label: String,
    pub value: String,
}

impl SelectOption {
    /// Builds an option from a JSON array element: an object reads `label_field`/
    /// `value_field` (value falls back to label); a bare string is both.
    pub(crate) fn from_json(
        item: &serde_json::Value,
        label_field: &str,
        value_field: &str,
    ) -> Self {
        match item {
            serde_json::Value::Object(o) => {
                let get = |k: &str| {
                    o.get(k).map(|v| match v {
                        serde_json::Value::String(s) => s.clone(),
                        other => other.to_string(),
                    })
                };
                let label = get(label_field).unwrap_or_default();
                let value = get(value_field).unwrap_or_else(|| label.clone());
                Self { label, value }
            }
            serde_json::Value::String(s) => Self {
                label: s.clone(),
                value: s.clone(),
            },
            other => {
                let s = other.to_string();
                Self {
                    label: s.clone(),
                    value: s,
                }
            }
        }
    }
}

impl std::fmt::Display for SelectOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

impl PartialEq for SelectOption {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

/// Stateful `text_editor` buffers, keyed by a `TextArea`'s `value` binding.
/// Owned by [`crate::GlacierUI`] and borrowed during render so the editors keep
/// their content/cursor across frames (glacier is otherwise stateless).
pub type EditorMap = HashMap<String, crate::textarea::Content>;

/// Stateful `combo_box::State` buffers, keyed by a `ComboEdit`'s `value`
/// binding — same idea as `EditorMap` above, needed because
/// `combo_box::State` has no public "replace the options" setter other than
/// reconstructing it (see [`crate::GlacierUI::sync_combos`]).
pub type ComboMap = HashMap<String, combo_box::State<SelectOption>>;
use crate::parser::{NodeType, UiNode};
use iced::Radians;
use iced::gradient::Linear;
use iced::{Alignment, Background, Border, Color, Element, Font, Gradient, Length, Padding};

/// Selects an `iced::Font` from a `font="..."` hint. `mono`/`monospace`/`code`
/// map to the monospaced font, `bold` to a bold weight; anything else is looked
/// up in the family registry (Onda 10 — [`crate::fonts`]), and only a name
/// nobody registered falls through to `None` (the default font).
fn font_for(hint: Option<&str>) -> Option<Font> {
    let s = hint?;
    if igual_ci(s, "mono") || igual_ci(s, "monospace") || igual_ci(s, "code") {
        // A mono do app (`app(mono_font = …)`), ou a do sistema sem ela.
        Some(crate::fonts::mono_font())
    } else if igual_ci(s, "bold") {
        Some(negrito(crate::fonts::default_font()))
    } else {
        // Apelidos do motor primeiro (acima, compatibilidade); família
        // registrada depois. É o que faz `texteditor(font = "JetBrains Mono")`
        // — o `PlainTextEditor` da §2.2 — deixar de cair na fonte padrão.
        crate::fonts::resolve(s)
    }
}

/// A fonte com tudo o que o `.gss` diz dela: família (`font`), peso (`bold` ou
/// `font_weight`, que vence) e estilo (`font_style: italic`). Só troca o que
/// foi pedido; a família é sempre a da regra (ou a padrão do app).
///
/// Antes cada widget montava `Font { weight: Bold, ..Default::default() }`, que
/// zera a **família** — o negrito caía na sans do sistema mesmo com
/// `font: JetBrains Mono` na mesma regra, ou com outra fonte padrão no `app`.
pub(crate) fn fonte_completa(
    hint: Option<&str>,
    bold: bool,
    peso: Option<u16>,
    italico: bool,
) -> Option<Font> {
    if !bold && peso.is_none() && !italico {
        return font_for(hint);
    }
    let mut f = font_for(hint).unwrap_or_else(crate::fonts::default_font);
    if let Some(p) = peso {
        f.weight = peso_iced(p);
    } else if bold {
        f.weight = iced::font::Weight::Bold;
    }
    if italico {
        f.style = iced::font::Style::Italic;
    }
    Some(f)
}

/// A fonte de um nó: [`fonte_completa`] com o `font`, o `font_weight` e o
/// `font_style` dele.
fn fonte_de(node: &UiNode, bold: bool) -> Option<Font> {
    fonte_completa(node.font(), bold, node.font_weight(), node.italic())
}

/// `font_weight` (100…900) no peso do iced.
fn peso_iced(p: u16) -> iced::font::Weight {
    use iced::font::Weight as W;
    match p {
        0..=150 => W::Thin,
        151..=250 => W::ExtraLight,
        251..=350 => W::Light,
        351..=450 => W::Normal,
        451..=550 => W::Medium,
        551..=650 => W::Semibold,
        651..=750 => W::Bold,
        751..=850 => W::ExtraBold,
        _ => W::Black,
    }
}

/// `line_height` do `.gss` no `LineHeight` do iced.
fn altura_linha(v: Option<&str>) -> Option<iced::widget::text::LineHeight> {
    use crate::stylesheet::AlturaLinha;
    Some(match crate::stylesheet::parse_altura_linha(v?)? {
        AlturaLinha::Fator(f) => iced::widget::text::LineHeight::Relative(f),
        AlturaLinha::Px(p) => iced::widget::text::LineHeight::Absolute(iced::Pixels(p)),
    })
}

/// `box_shadow` do `.gss` na `Shadow` do iced. Ver `TROUBLESHOOTING.md`: em
/// drivers Vulkan incompletos a sombra pode acumular — por isso ela só existe
/// quando alguém a declara.
fn sombra(v: Option<&str>) -> Option<iced::Shadow> {
    let (x, y, desfoque, cor) = crate::stylesheet::parse_sombra(v?)?;
    Some(iced::Shadow {
        color: parse_hex_color(&cor)?,
        offset: iced::Vector::new(x, y),
        blur_radius: desfoque,
    })
}

/// `font` com peso negrito, mantendo família e estilo.
fn negrito(mut font: Font) -> Font {
    font.weight = iced::font::Weight::Bold;
    font
}

/// Compara sem diferenciar maiúsculas **e sem alocar**.
///
/// A forma óbvia — `s.to_ascii_lowercase() == "fill"` — aloca uma `String` por
/// chamada, e estas comparações rodam no caminho de render: largura, altura,
/// padding, fonte e alinhamento de **cada nó, a cada quadro**. Numa tela de 800
/// nós a 60 fps são ~150 mil alocações por segundo, jogadas fora em seguida —
/// e a alocação era 44% de todo o custo do render.
#[inline]
fn igual_ci(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// Maps `start`/`center`/`end` (and aliases) to a horizontal text alignment.
fn parse_text_align(s: Option<&str>) -> Option<iced::alignment::Horizontal> {
    use iced::alignment::Horizontal;
    let v = s?;
    if igual_ci(v, "start") || igual_ci(v, "left") {
        Some(Horizontal::Left)
    } else if igual_ci(v, "center") || igual_ci(v, "centre") {
        Some(Horizontal::Center)
    } else if igual_ci(v, "end") || igual_ci(v, "right") {
        Some(Horizontal::Right)
    } else {
        None
    }
}

/// Parses a gradient spec into an `iced::Gradient`.
///
/// Forms: `"#a #b"` (top→bottom, 180deg) or `"angle #a #b [#c ...]"` where
/// `angle` is in degrees (0 = upward). Needs at least two color stops.
pub(crate) fn parse_gradient(spec: &str) -> Option<Gradient> {
    let mut tokens = spec.split_whitespace().peekable();
    let mut angle_deg = 180.0_f32;
    // An optional leading numeric token is the angle in degrees.
    if let Some(first) = tokens.peek()
        && !first.starts_with('#')
        && let Ok(a) = first.trim_end_matches("deg").parse::<f32>()
    {
        angle_deg = a;
        tokens.next();
    }
    let colors: Vec<Color> = tokens.filter_map(parse_hex_color).collect();
    if colors.len() < 2 {
        return None;
    }
    let mut linear = Linear::new(Radians(angle_deg.to_radians()));
    let last = colors.len() - 1;
    for (i, c) in colors.into_iter().enumerate() {
        linear = linear.add_stop(i as f32 / last as f32, c);
    }
    Some(Gradient::Linear(linear))
}

/// Aplica `f` à cor de cada parada de um gradiente (hover/pressed/disabled de
/// um botão com `gradient`, no mesmo espírito do ±10% do fundo sólido).
fn map_gradient(g: Gradient, f: impl Fn(Color) -> Color) -> Gradient {
    match g {
        Gradient::Linear(mut l) => {
            for stop in l.stops.iter_mut().flatten() {
                stop.color = f(stop.color);
            }
            Gradient::Linear(l)
        }
    }
}

/// Resolves the background of a node: a `gradient` wins over a solid `background`.
fn background_for(node: &UiNode) -> Option<Background> {
    if let Some(g) = node.gradient().and_then(parse_gradient) {
        return Some(Background::Gradient(g));
    }
    node.background
        .as_ref()
        .and_then(|bg| parse_hex_color(bg))
        .map(Background::Color)
}

thread_local! {
    /// O fundo sólido opaco efetivo sob o nó que está sendo montado (pilha da
    /// recursão do `render_node`). Ver [`fundo_redundante`].
    static FUNDOS: std::cell::RefCell<Vec<Option<Color>>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn fundo_atual() -> Option<Color> {
    FUNDOS.with(|f| f.borrow().last().copied().flatten())
}

/// Empilha o fundo efetivo para os filhos e desempilha ao sair do nó (inclusive
/// por um `return` antecipado).
struct GuardaFundo;

impl GuardaFundo {
    fn entra(fundo: Option<Color>) -> Self {
        FUNDOS.with(|f| f.borrow_mut().push(fundo));
        GuardaFundo
    }
}

impl Drop for GuardaFundo {
    fn drop(&mut self) {
        FUNDOS.with(|f| {
            f.borrow_mut().pop();
        });
    }
}

/// O fundo deste nó se ele é uma cor sólida **opaca** (é o único caso em que
/// cobrir o de baixo é cobrir tudo).
fn fundo_solido(node: &UiNode) -> Option<Color> {
    match background_for(node)? {
        Background::Color(c) if c.a >= 1.0 => Some(c),
        _ => None,
    }
}

/// `true` quando pintar `bg` é repetir o fundo que já está por baixo: cor
/// sólida opaca igual à do ancestral, sem borda, raio nem sombra (que mudariam
/// a forma do que se vê).
fn fundo_redundante(
    bg: Option<Background>,
    pai: Option<Color>,
    raio: Option<f32>,
    borda: Option<f32>,
    sombra: Option<&str>,
) -> bool {
    let (Some(Background::Color(c)), Some(p)) = (bg, pai) else {
        return false;
    };
    c.a >= 1.0
        && c == p
        && raio.unwrap_or(0.0) == 0.0
        && borda.unwrap_or(0.0) == 0.0
        && sombra.is_none()
}

/// A regra **base** de um campo de texto (`textinput`, `textarea`): o
/// fundo, a borda e a cor do texto que a classe/tag declarou. Num campo, eles
/// vão no estilo do próprio widget — o `container` genérico pintaria o fundo
/// **atrás** do editor, que o cobre com a cor da paleta — e valem em todos os
/// estados, por baixo do `:hover`/`:focus`/`:disabled`/`:invalid`. `None`
/// quando nada foi declarado (o campo segue o tema, como sempre).
fn campo_base(node: &UiNode) -> Option<crate::stylesheet::StyleRule> {
    let r = crate::stylesheet::StyleRule {
        background: node.background.clone(),
        border_color: node.border_color().map(str::to_string),
        border_width: node.border_width,
        border_radius: node.border_radius,
        border_radius_corners: node.border_radius_corners(),
        text_color: node.text_color().map(str::to_string),
        ..Default::default()
    };
    (r != crate::stylesheet::StyleRule::default()).then_some(r)
}

/// Qual widget está por trás de um campo de texto — decide o que o menu de
/// contexto embutido (botão direito) consegue oferecer.
///
/// - `LineEditor`: `TextInput` não-`secure`, hoje renderizado com um
///   `text_editor` de uma linha (ver o arm de `NodeType::TextInput`). Menu
///   completo: desfazer/refazer, recortar/copiar/apagar seleção, selecionar
///   tudo, limpar tudo.
/// - `MultilineEditor`: `TextArea` — mesmo menu completo.
/// - `Secure`: `TextInput(secure)` (senha). Fica no `text_input` do iced, que
///   não expõe a seleção nem uma pilha de undo — menu reduzido (colar,
///   selecionar tudo, limpar tudo, e desfazer/refazer sobre o valor inteiro).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFlavor {
    LineEditor,
    MultilineEditor,
    Secure,
}

impl InputFlavor {
    /// `true` para os dois sabores apoiados num `crate::textarea::Content` — os que
    /// o motor consegue operar via `Content::perform`/`Content::selection`.
    pub fn is_editor(self) -> bool {
        matches!(self, Self::LineEditor | Self::MultilineEditor)
    }
}

/// A preferência de tema claro/escuro do sistema operacional, quando o app não
/// fixou um estilo próprio (`set_style`/`set_theme`). Espelha o
/// `iced::system::theme` sem vazar o tipo do iced pelo [`EngineMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SystemAppearance {
    /// Sem preferência conhecida (ainda não consultado, ou o SO não informa) —
    /// o motor mantém o default histórico (`Theme::Dark`).
    #[default]
    Unknown,
    Light,
    Dark,
}

/// O tipo do valor que um widget escreve no `ctx` (ver
/// [`EngineMessage::UiInputTyped`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputKind {
    /// `"true"` / `"false"` → `boolean` no script.
    Bool,
    /// Um número finito → `number` no script.
    Number,
}

impl InputKind {
    /// A tag a gravar para `valor`, se ele é de fato desse tipo (um checkbox
    /// tri-state escreve `"mixed"`, que fica texto).
    pub(crate) fn tag_para(self, valor: &str) -> Option<crate::ctx_types::Tag> {
        use crate::ctx_types::{Tag, texto_para_numero};
        match self {
            InputKind::Bool => matches!(valor, "true" | "false").then_some(Tag::Bool),
            InputKind::Number => texto_para_numero(valor).map(|_| Tag::Number),
        }
    }
}

#[derive(Clone, Debug)]
pub enum EngineMessage {
    UiClick(String),
    /// Uma tecla dirigida ao `datetimeedit` cuja seção está selecionada (a
    /// chave global `__timeedit`). Só chega aqui quando **nenhum** widget
    /// consumiu o evento (`event::Status::Ignored`) — é isso que impede a
    /// seta de um `TextInput` focado de virar um passo de hora.
    TimeEditKey(TimeEditKey),
    UiInputChanged {
        action: String,
        value: String,
    },
    /// Como [`Self::UiInputChanged`], de um widget cujo valor tem **tipo**
    /// (`checkbox`/`toggle` → booleano; `slider`/`rating`/`dial`/`pagination` →
    /// número). O texto e o roteamento são os mesmos; o `kind` só diz ao `ctx` com
    /// que tipo gravar a chave quando o app não tem handler próprio, para o script
    /// ler `true` e `3` (e não `"true"` e `"3"`). Ver [`crate::ctx_types`].
    UiInputTyped {
        action: String,
        value: String,
        kind: InputKind,
    },
    /// Uma edição num `MaskedInput`.
    ///
    /// `inner` é a mensagem que grava o valor — a mesma de sempre
    /// ([`Self::ContextPatch`] sem `onChange`, [`Self::UiInputChanged`] com
    /// ele): quem escuta o campo não vê diferença nenhuma. O que esta variante
    /// acrescenta é o **cursor**: `id` é o id estável do `text_input`
    /// (`masked_input_id`) e `cursor` a posição, em caracteres do texto
    /// exibido, onde ele deve ficar depois da remascaração. Ver
    /// `cursor_remascarado` para a razão de o `iced` não saber isso sozinho.
    MaskedEdit {
        id: String,
        cursor: usize,
        inner: Box<EngineMessage>,
    },
    /// Começou um arrasto — a alça de uma coluna de `tableheader`, a de um
    /// `splitter` ou o dedo sobre um `swipeview`.
    ///
    /// A mensagem carrega **o que o widget sabe** — qual chave, qual índice, em
    /// que eixo e qual o valor de partida — e nada mais. A posição inicial do
    /// cursor NÃO entra aqui: ela fica em aberto e é o primeiro
    /// [`Self::CursorMoved`] que a ancora, porque enquanto não há alça presa o
    /// motor não escuta o mouse (ver `crate::grip`). Um `mouse_area` também não
    /// serviria: ele só sabe a posição relativa aos próprios limites, que não
    /// mede um arrasto.
    ///
    /// Daí em diante quem trabalha é o motor: enquanto `__grip` existir, ele
    /// escuta o movimento (e **só** enquanto — ver
    /// `GlacierUI::precisa_do_cursor`) e reescreve a chave a cada quadro. O
    /// soltar chega como [`Self::DragEnd`], a mesma mensagem que encerra o
    /// arrasto de uma lista reordenável.
    ///
    /// Era `ColumnResizeStart`, com um consumidor só; virou o habilitador A da
    /// Onda 9 ao perder o mapeamento de pixel para largura para o
    /// [`crate::grip::Alvo`].
    GripStart(crate::grip::Arrasto),
    /// Um `delaybutton` foi apertado: começa a contar.
    ///
    /// O motor guarda a ação e o instante em `__hold` e liga um ticker — e
    /// **só** enquanto a chave existir, pela mesma economia do cursor: um tick
    /// permanente redesenharia o app 30 vezes por segundo sem nada ter mudado.
    HoldStart {
        action: String,
        duracao: f32,
    },
    /// Soltaram o `delaybutton` antes do fim: desiste, sem disparar nada.
    HoldEnd,
    /// Um tick do apertar em curso. Recalcula a fração do relógio e, quando ela
    /// fecha, despacha a ação — que é o único caminho pelo qual um
    /// `delaybutton` dispara.
    HoldTick,
    /// Uma combinação de teclas chegou ([`crate::keys`]).
    ///
    /// O mesmo evento serve às duas tags do habilitador B, e quem decide é o
    /// contexto: com um `shortcutinput` armado ele **grava**; sem, ele
    /// procura um `shortcut` que case na árvore avaliada.
    ShortcutKey {
        combo: String,
        capturado: bool,
    },
    /// Backspace, `Alt+←` ou o botão "voltar" do mouse: volta uma tela na pilha
    /// de navegação. O listener (`back_key_from_event`) já descarta o Backspace
    /// que um campo de texto consumiu; quem recusa o resto (diálogo aberto,
    /// atalhos desligados) é o `dispatch`.
    BackKey,
    /// O botão Voltar do Android (e a tecla "voltar" de alguns teclados): fecha o que estiver
    /// por cima, um de cada vez — menu, diálogo, tela. Sem nada para fechar, o app vai para o
    /// segundo plano no Android. Ver [`crate::component::Context::back_unhandled`].
    SystemBack,
    /// Um `shortcutinput` foi clicado: arma (ou desarma) a captura.
    ShortcutArm {
        value_var: String,
    },
    /// **Grava e depois despacha**: aplica `patch` no contexto e só então
    /// entrega `inner` ao caminho normal.
    ///
    /// Existe pelo mesmo motivo de [`Self::MaskedEdit`] — uma mensagem do motor
    /// carrega **uma** ação, e alguns widgets precisam mexer numa chave *do
    /// motor* no mesmo passo em que avisam o app. O `autocomplete` é o caso
    /// que a criou: uma tecla move o realce (chave `__ac_<valor>`, que é do
    /// motor) **e** notifica o `onChange` do app (que é dele). Sem esta
    /// variante, uma das duas coisas teria de esperar o quadro seguinte — e o
    /// realce piscaria.
    ///
    /// `patch` roda primeiro, para que o `update` do app já leia o contexto no
    /// estado novo.
    PatchThen {
        patch: Vec<(String, String)>,
        inner: Box<EngineMessage>,
    },
    /// An edit on a `TextArea` — or on a plain (non-`secure`) `TextInput`,
    /// which is now backed by a one-line `text_editor` too. `binding` is its
    /// `value` key, `action` is the editor action to apply to the kept
    /// `Content`, `on_change` is the action dispatched (with the new full text)
    /// after applying it. `single_line` (a `TextInput`) makes the engine drop
    /// `Edit::Enter` and strip newlines out of a paste, so the buffer stays on
    /// one line; `readonly` (a `TextArea(readonly)`) drops every `Edit`.
    UiEditorAction {
        binding: String,
        on_change: String,
        action: text_editor::Action,
        readonly: bool,
        single_line: bool,
    },
    /// Free text typed into a `ComboEdit` (fires on every keystroke):
    /// `binding` is its `value` key, `on_change` is the action dispatched
    /// (with the new text, if non-empty) after applying it. Auto-writes
    /// `binding` into the context and keeps `combo_synced` in step — like
    /// `UiEditorAction` does for `TextArea` — so the persisted
    /// `combo_box::State` never gets rebuilt mid-keystroke and stomps what
    /// the user is typing.
    UiComboInput {
        binding: String,
        on_change: String,
        value: String,
    },
    /// An existing option picked from a `ComboEdit` (click, or Enter on a
    /// filtered match): `binding` is its `value` key, `on_select` is the
    /// action dispatched (with the option's value, if non-empty).
    UiComboSelected {
        binding: String,
        on_select: String,
        value: String,
    },
    /// Navigate to the given screen (button with `navigateTo`).
    Navigate(String),
    /// Go back to the previous screen (button with `navigateBack`).
    NavigateBack,
    FileChanged(String),
    /// Merge `(key, value)` pairs into the context and re-evaluate. Produced by
    /// component subscriptions (long-lived streams emitting raw `EngineMessage`);
    /// the host app just forwards it to [`crate::GlacierUI::dispatch`].
    ContextPatch(Vec<(String, String)>),
    /// Como [`Self::ContextPatch`], mas cada par pode levar o tipo do valor
    /// (`None` = texto). É o que o widget sem `on_change` escreve direto no `ctx`.
    ContextPatchTyped(Vec<(String, String, Option<InputKind>)>),
    /// An async effect ([`crate::component::Effect::Perform`]) completed with an
    /// [`crate::component::EffectOutcome`]: merge its `patch` into the context,
    /// show its `toast` (if any), and re-evaluate. Lets a `ctx.perform` future
    /// request a toast of its result the same way sync `update()` code does,
    /// without smuggling it through reserved context keys.
    EffectOutcome(crate::component::EffectOutcome),
    /// Mouse-press on a reorderable item's `dragHandle`. `order` is the full
    /// identity snapshot (every item's `reorderKey` value, in current order) at
    /// the moment the drag started; `key` is this item's own identity.
    DragStart {
        list: String,
        reorder_key: String,
        on_reorder: String,
        order: Vec<String>,
        key: String,
    },
    /// Cursor entered another item of the same reorderable list while a drag is
    /// in progress — moves `key` to that item's position in the live order.
    DragHover {
        list: String,
        key: String,
    },
    /// Left mouse button released anywhere (global subscription): ends the
    /// drag in progress, if any, dispatching `on_reorder` with the final order.
    DragEnd,
    /// A `Form` was submitted — Enter inside a `formControl`-bound input, or
    /// a click on a `button(type = submit)`. `GlacierUI::dispatch` runs the
    /// form's declarative `rules` (if any control carries them): on success it
    /// routes `action` to `Component::on_form_submit`; on failure it publishes
    /// `{error_prefix}{control}` per field and routes `error_action` to
    /// `Component::on_form_validation_error`. A form with no `rules` keeps the
    /// old contract — `action` always routed to `on_form_submit`. `next_focus`
    /// (Enter only) is the next input's stable id, focused Tab-like.
    UiSubmit {
        action: String,
        /// The `Form`'s `on_validation_error` action (empty when unset).
        error_action: String,
        /// The `Form`'s `error_prefix` (already defaulted to `"erro_"`).
        error_prefix: String,
        /// `"{owner}::{form name}"` — identifies which form's subtree to scan
        /// for controls and their `rules`.
        scope: String,
        next_focus: Option<String>,
    },
    /// A `button(type = reset)` inside a `Form` was clicked. Clears every
    /// `{error_prefix}{control}` key for the form (dropping `:invalid`), then
    /// routes `reset_action` (the button's own `on_click`, empty when unset) so
    /// the script can re-seed the fields.
    UiFormReset {
        reset_action: String,
        error_prefix: String,
        scope: String,
    },
    /// A button of the active [`crate::dialogs::DialogSpec`] was clicked.
    /// Closes the dialog; `action` is then routed to the owning component's
    /// `update()` just like a normal `UiClick`.
    DialogButton(String),
    /// The active dialog's backdrop was clicked (or another dismiss gesture
    /// fired). Only takes effect if the dialog is `dismissible`; closes it
    /// without routing any action.
    DialogDismiss,
    /// A toast's "×" button was clicked (see [`crate::toasts`]). Removes the
    /// toast with this id from the active list; never routed to a component.
    ToastDismiss(u64),
    /// Periodic tick (see [`crate::GlacierUI::toast_subscription`]) that
    /// prunes expired toasts from the active list. Carries no data of its
    /// own — the engine compares each toast's own timestamp against `now`.
    ToastTick,
    /// O idioma mudou em alguma janela (`i18n.set_locale`): o daemon difunde para TODAS as
    /// janelas, e cada motor grava `__locale` no próprio contexto e reavalia.
    LocaleChanged(String),
    /// Tick de 100 ms enquanto um `audio` toca (ver [`crate::audio::ativo`]): pede o
    /// próximo quadro (a barra de posição anda) e entrega os eventos `on_ended`/`on_error`.
    AudioTick,
    /// Um `video` apareceu nesta janela, ou os atributos dele mudaram. Ver [`crate::video`].
    VideoMontado(std::sync::Arc<crate::video::Montagem>),
    /// Uma sessão de vídeo tem novidade. O daemon a entrega a todas as janelas, e só a que tem um
    /// `video` com esse nome a trata.
    VideoAviso {
        nome: String,
        aviso: crate::video::Acontecimento,
    },
    /// Tab / Shift+Tab pressed (global keyboard subscription): move focus to the
    /// next / previous focusable widget. iced's text inputs don't advance focus
    /// on Tab on their own, so the engine drives it (see `tab_focus_from_event`).
    FocusNext,
    FocusPrev,
    /// Window was resized (global window-event subscription): updates the
    /// engine's tracked viewport and re-evaluates so `@media` blocks re-resolve.
    /// `width`/`height` are logical px.
    Viewport {
        width: f32,
        height: f32,
    },
    /// Um ou mais containers (`container: true` no `.gss`) mudaram de tamanho a ponto de
    /// trocar um `@container`. As medidas estão na fila do motor. Ver [`crate::container`].
    Containers,
    /// A `fetch` requested by a component's Lua (`crate::lua`) finished: resume
    /// the suspended coroutine `id` on component `owner` with the HTTP result.
    LuauResume {
        owner: String,
        id: u64,
        result: crate::component::FetchResult,
    },
    /// Progress of a `fetch` with `on_progress`: routed to `owner`'s Lua handler.
    FetchProgress {
        owner: String,
        id: u64,
        progress: crate::component::Progress,
    },
    /// An event from a long-lived stream (`sse`/`websocket`) opened by a
    /// component's Lua: routed to `owner` so it can call the registered handler
    /// (`on_message`, …). `StreamEvent::Ready` also hands the engine the
    /// outbound command channel for WebSocket sends. See
    /// [`crate::GlacierUI::subscription`] and [`crate::net`].
    LuauStream {
        owner: String,
        id: u64,
        event: crate::net::StreamEvent,
    },
    /// Um temporizador pedido por `after(ms, fn)` na Lua de um componente
    /// venceu: chama [`crate::Component::resume_timer`] com o `id` do
    /// temporizador em `owner`. Ver [`crate::component::PendingTimer`].
    LuauTimer {
        owner: String,
        id: u64,
    },
    /// Um diálogo de arquivo/pasta nativo do SO (`open_file`/`open_files`/
    /// `save_file`/`pick_folder` na camada Lua) foi fechado pelo usuário:
    /// resume a corrotina suspensa `id` em `owner` com o resultado. Ver
    /// [`crate::file_dialog`] e [`crate::component::PendingFileDialog`].
    FileDialogResume {
        owner: String,
        id: u64,
        result: crate::file_dialog::FileDialogResult,
    },
    /// Posição do cursor (espaço da janela), atualizada por um listener
    /// global de movimento do mouse (ver `crate::cursor_from_event`). Existe
    /// só para dar a `OpenMenuBarDropdown`/`OpenContextMenu` um ponto-âncora
    /// fresco no momento em que disparam — `iced::widget::mouse_area::on_move`
    /// só expõe uma posição relativa aos PRÓPRIOS limites do widget, não à
    /// janela, então rastrear globalmente evita cada gatilho precisar saber
    /// sua própria posição de tela. Ver [`crate::menu`].
    CursorMoved(iced::Point),
    /// Um `scrollable` rolou. `key` é o `node_id` dele (estável no template),
    /// `offset` é o deslocamento absoluto no eixo principal.
    ///
    /// Existe só para a **virtualização**: guardar o deslocamento é o que
    /// permite ao render seguinte saber quais filhos de um `virtualize=` caem na
    /// janela visível. O `dispatch` grava e volta — **sem reavaliar nada**, que é
    /// a diferença entre rolar a 60 quadros e rolar a 6.
    Scrolled {
        key: u64,
        offset: f32,
    },
    /// Um gatilho de `MenuBar`/`Menu` (topo) foi clicado: abre `tree`
    /// ancorado na última posição de cursor conhecida.
    OpenMenuBarDropdown {
        tree: std::sync::Arc<Vec<crate::menu::MenuNode>>,
    },
    /// Um `ContextMenu` foi clicado com o botão direito: abre `tree`
    /// ancorado na última posição de cursor conhecida.
    OpenContextMenu {
        tree: std::sync::Arc<Vec<crate::menu::MenuNode>>,
    },
    /// Um campo com `on_blur`/`commit_on_blur` perdeu o foco: despacha o que
    /// vai dentro. É uma variante própria para a [`crate::camada::Camada`]
    /// reconhecê-la e pô-la ANTES da mensagem do clique que tirou o foco.
    Blur(Box<EngineMessage>),
    /// Cursor entrou numa linha de menu enquanto um menu/contexto está
    /// aberto: `path` é a nova cascata de índices abertos (raiz→folha) —
    /// vazio ao pairar uma linha-folha (fecha qualquer submenu mais fundo),
    /// mais longo ao pairar uma linha com submenu próprio (abre-o).
    MenuHoverSubmenu {
        path: Vec<usize>,
    },
    /// Um `MenuItem` folha foi clicado: despacha `action` como um
    /// `UiClick` comum, depois fecha o menu/cascata inteiro.
    MenuItemClick(String),
    /// Clique-fora ou Escape: fecha o menu/cascata aberto sem despachar
    /// nenhuma ação.
    MenuDismiss,
    /// A tecla Escape: fecha o menu aberto; sem menu, desiste do diálogo
    /// aberto (o botão de cancelar dele, ou o clique-fora se for dispensável).
    Escape,
    /// Botão direito sobre um campo de texto (`TextInput`/`TextArea` e os
    /// builtins que geram um): abre o menu de contexto embutido, ancorado na
    /// última posição de cursor conhecida (como `OpenContextMenu`). `binding` é
    /// a chave `value` do campo, `on_change` a ação que ele dispara ao mudar,
    /// `flavor` decide quais itens aparecem e `menu_class` (o atributo
    /// `menu_class="..."` do nó) é a classe `.gss` que estiliza o corpo do
    /// menu (`.classe`) e seus itens (`.classe-item`, com `:hover`/`:active`).
    OpenInputContextMenu {
        binding: String,
        on_change: String,
        flavor: InputFlavor,
        menu_class: Option<String>,
        /// Id estável do widget (o do `Form` ou um sintético) — só o item
        /// "Selecionar tudo" de um campo `secure` precisa dele, para a
        /// `operation` do iced achar o `text_input` mascarado.
        widget_id: String,
    },
    /// Resultado da leitura assíncrona do clipboard disparada pelo item
    /// "Colar" do menu de contexto de um campo (`iced::clipboard::read`).
    InputContextPasteResult {
        binding: String,
        on_change: String,
        flavor: InputFlavor,
        /// Id estável do widget — para refocá-lo depois de inserir o texto.
        widget_id: String,
        text: String,
    },
    /// A preferência de tema do SO mudou (ou foi consultada no boot). Só toca o
    /// tema efetivo quando o app **não** fixou um estilo — ver `GlacierUI::theme`.
    SystemAppearanceChanged(SystemAppearance),
}

impl EngineMessage {
    /// O nome da variante, para o relatório de [`crate::perf`].
    ///
    /// Saber **qual** mensagem chega 150 vezes por segundo é a diferença entre
    /// diagnosticar e adivinhar: no `iced`, toda mensagem provoca um quadro, e
    /// uma que o motor emite sozinho (a posição do cursor, por exemplo) faz o
    /// app redesenhar sem nada ter mudado.
    pub(crate) fn nome(&self) -> &'static str {
        match self {
            Self::UiClick { .. } => "UiClick",
            Self::TimeEditKey { .. } => "TimeEditKey",
            Self::UiInputChanged { .. } => "UiInputChanged",
            Self::UiInputTyped { .. } => "UiInputTyped",
            Self::ContextPatchTyped(..) => "ContextPatchTyped",
            Self::MaskedEdit { .. } => "MaskedEdit",
            Self::PatchThen { .. } => "PatchThen",
            Self::GripStart(..) => "GripStart",
            Self::HoldStart { .. } => "HoldStart",
            Self::HoldEnd => "HoldEnd",
            Self::HoldTick => "HoldTick",
            Self::ShortcutKey { .. } => "ShortcutKey",
            Self::BackKey { .. } => "BackKey",
            Self::SystemBack => "SystemBack",
            Self::ShortcutArm { .. } => "ShortcutArm",
            Self::UiEditorAction { .. } => "UiEditorAction",
            Self::UiComboInput { .. } => "UiComboInput",
            Self::UiComboSelected { .. } => "UiComboSelected",
            Self::Navigate { .. } => "Navigate",
            Self::NavigateBack { .. } => "NavigateBack",
            Self::FileChanged { .. } => "FileChanged",
            Self::ContextPatch { .. } => "ContextPatch",
            Self::EffectOutcome { .. } => "EffectOutcome",
            Self::DragStart { .. } => "DragStart",
            Self::DragHover { .. } => "DragHover",
            Self::DragEnd { .. } => "DragEnd",
            Self::UiSubmit { .. } => "UiSubmit",
            Self::UiFormReset { .. } => "UiFormReset",
            Self::DialogButton { .. } => "DialogButton",
            Self::DialogDismiss { .. } => "DialogDismiss",
            Self::ToastDismiss { .. } => "ToastDismiss",
            Self::ToastTick { .. } => "ToastTick",
            Self::AudioTick { .. } => "AudioTick",
            Self::VideoMontado { .. } => "VideoMontado",
            Self::VideoAviso { .. } => "VideoAviso",
            Self::LocaleChanged { .. } => "LocaleChanged",
            Self::FocusNext { .. } => "FocusNext",
            Self::FocusPrev { .. } => "FocusPrev",
            Self::Viewport { .. } => "Viewport",
            Self::Containers => "Containers",
            Self::LuauResume { .. } => "LuauResume",
            Self::LuauStream { .. } => "LuauStream",
            Self::FetchProgress { .. } => "FetchProgress",
            Self::LuauTimer { .. } => "LuauTimer",
            Self::FileDialogResume { .. } => "FileDialogResume",
            Self::CursorMoved { .. } => "CursorMoved",
            Self::Scrolled { .. } => "Scrolled",
            Self::OpenMenuBarDropdown { .. } => "OpenMenuBarDropdown",
            Self::OpenContextMenu { .. } => "OpenContextMenu",
            Self::Blur(..) => "Blur",
            Self::MenuHoverSubmenu { .. } => "MenuHoverSubmenu",
            Self::MenuItemClick { .. } => "MenuItemClick",
            Self::MenuDismiss { .. } => "MenuDismiss",
            Self::Escape => "Escape",
            Self::OpenInputContextMenu { .. } => "OpenInputContextMenu",
            Self::InputContextPasteResult { .. } => "InputContextPasteResult",
            Self::SystemAppearanceChanged { .. } => "SystemAppearanceChanged",
        }
    }
}

/// The stable focus id of a form-bound `TextInput`: `scope` is the enclosing
/// `Form`'s `"{owner}::{form name}"` prefix (shared by every control in that
/// form), `control` its own `formControl` name.
pub fn form_input_id(scope: &str, control: &str) -> String {
    format!("glacier_form::{scope}::{control}")
}

/// The enclosing `Form`'s `error_prefix` as hydrated onto this node, falling
/// back to `"erro_"` (the same default `eval.rs` applies).
fn form_error_prefix_of(node: &UiNode) -> String {
    node.form_error_prefix()
        .filter(|p| !p.is_empty())
        .unwrap_or("erro_")
        .to_string()
}

/// O id estável de um `MaskedInput`, derivado da chave a que ele se liga.
///
/// Existe por uma razão só: o motor precisa **operar o cursor** desse campo
/// depois de cada tecla (ver `cursor_remascarado`), e uma operação do `iced`
/// só encontra o widget por id. Dois campos ligados à mesma chave compartilham
/// o id — e também o valor, então mover o cursor nos dois é o certo.
pub fn masked_input_id(binding: &str) -> String {
    format!("glacier_mask::{binding}")
}

/// O id sintético de um `TextInput` que não está dentro de um `Form` —
/// dá ao item "Selecionar tudo" do menu de contexto de um campo `secure` um
/// alvo para a `operation` do iced (o único caminho para operar um
/// `text_input` mascarado). Derivado da chave, então dois campos na mesma
/// chave partilham id, o que é correto (partilham o valor).
pub fn synthetic_input_id(binding: &str) -> String {
    format!("glacier_input::{binding}")
}

/// A mensagem de um widget que escreve um valor: com `on_change`, delega (quem
/// trata grava); sem ele, o widget grava a própria chave. Sem este segundo ramo
/// o `::value = @chave` desenhava o campo e jogava fora o que se digitava.
fn grava_ou_delega(acao: &str, chave: &str, valor: String) -> EngineMessage {
    if acao.is_empty() {
        EngineMessage::ContextPatch(vec![(chave.to_string(), valor)])
    } else {
        EngineMessage::UiInputChanged {
            action: acao.to_string(),
            value: valor,
        }
    }
}

/// Um `TextInput` comum (não-`secure`): um `text_editor` preso a uma linha.
/// `Enter` e quebras vindas de um paste são barrados no `update` do motor via
/// a flag `single_line` de [`EngineMessage::UiEditorAction`]; aqui só montamos
/// o widget com a mesma paridade de estilo/tamanho do antigo `text_input`.
#[allow(clippy::too_many_arguments)]
fn single_line_editor<'a>(
    node: &'a UiNode,
    content: &'a crate::textarea::Content,
    field_id: &str,
    value_var: &str,
    on_change: &str,
    placeholder: &'a str,
    is_disabled: bool,
    autofocus: bool,
) -> Element<'a, EngineMessage> {
    // Enter num campo dentro de `Form` submete o formulário (e pode pular
    // para o próximo campo) — mesmíssimo contrato do `TextInput` de antes.
    let submit_msg: Option<EngineMessage> = if is_disabled {
        None
    } else if let (Some(scope), Some(submit_action)) =
        (node.form_scope(), node.form_submit_action())
    {
        Some(EngineMessage::UiSubmit {
            action: submit_action.to_string(),
            error_action: node.form_error_action().unwrap_or_default().to_string(),
            error_prefix: form_error_prefix_of(node),
            scope: scope.to_string(),
            next_focus: node.form_next_focus().map(|n| form_input_id(scope, n)),
        })
    } else {
        None
    };

    let binding = value_var.to_string();
    let on_change_owned = on_change.to_string();
    let submit = submit_msg.clone();

    // O que perder o foco faz: a ação do `on_blur` ou, com `commit_on_blur`, o
    // mesmo envio do Enter.
    let ao_sair: Option<EngineMessage> = match &node.kind {
        _ if is_disabled => None,
        NodeType::TextInput { on_blur, .. } if !on_blur.is_empty() => {
            Some(EngineMessage::UiClick(on_blur.clone()))
        }
        NodeType::TextInput {
            commit_on_blur: true,
            ..
        } => submit_msg.clone(),
        _ => None,
    };

    let mut ed = crate::textarea::TextArea::new(content)
        .scrollbar(false)
        .placeholder(placeholder)
        .wrapping(iced::widget::text::Wrapping::None)
        .autofocus(autofocus && !is_disabled);

    if !is_disabled {
        // `readonly`: o motor descarta as edições (seleção e cópia seguem).
        let somente_leitura = matches!(node.kind, NodeType::TextInput { readonly: true, .. });
        ed = ed.on_action(move |action| {
            use iced::widget::text_editor::{Action, Edit};
            if matches!(action, Action::Edit(Edit::Enter))
                && let Some(msg) = &submit
            {
                return msg.clone();
            }
            EngineMessage::UiEditorAction {
                binding: binding.clone(),
                on_change: on_change_owned.clone(),
                action,
                readonly: somente_leitura,
                single_line: true,
            }
        });
    }

    if let Some(msg) = ao_sair {
        ed = ed.on_blur(
            move || EngineMessage::Blur(Box::new(msg.clone())),
            submit_msg.is_some(),
        );
    }

    // `id` para o Tab/foco de `Form` (`text_editor` implementa `focusable`);
    // `field_id` já é o do form quando ligado a um, senão o sintético.
    ed = ed.id(field_id.to_string());

    // `bold: true` na classe (o mesmo de um `text`) muda só o peso da família.
    if let Some(f) = fonte_de(node, node.text_bold() == Some(true)) {
        ed = ed.font(f);
    }
    // `size` da classe: o campo de uma linha também pode ser um "título
    // editável" (input disfarçado de `text`), não só um campo de 13px.
    if let Some(sz) = node.text_size() {
        ed = ed.size(sz);
    }
    // Largura: o default do `text_editor` já é `Fill` (igual ao `text_input`);
    // só um px fixo do markup precisa ser aplicado (o setter é `impl Into<Pixels>`).
    if let Length::Fixed(px) = parse_length(&node.width) {
        ed = ed.width(iced::Pixels(px));
    }
    // Padding: sem declaração, mantém o default do `text_editor` (5px), que é
    // o mesmo do `text_input` — não colapsar para zero.
    if node.padding.is_some() {
        ed = ed.padding(parse_padding(&node.padding));
    }
    if node.height.is_some() {
        ed = ed.height(parse_length(&node.height));
    }

    let base = campo_base(node);
    if base.is_some()
        || node.hover_style().is_some()
        || node.focus_style().is_some()
        || node.disabled_style().is_some()
        || node.form_invalid()
    {
        let hover_ov = node.hover_style().cloned();
        let focus_ov = node.focus_style().cloned();
        let disabled_ov = node.disabled_style().cloned();
        let invalid_ov = node
            .form_invalid()
            .then(|| node.invalid_style().cloned())
            .flatten();
        ed = ed.style(move |theme, status| {
            use iced::widget::text_editor::Status;
            let mut style = iced::widget::text_editor::default(theme, status);
            let apply = |style: &mut iced::widget::text_editor::Style,
                         r: &crate::stylesheet::StyleRule| {
                if let Some(bg) = r.background.as_deref().and_then(parse_hex_color) {
                    style.background = Background::Color(bg);
                }
                if let Some(bc) = r.border_color.as_deref().and_then(parse_hex_color) {
                    style.border.color = bc;
                }
                if let Some(bw) = r.border_width {
                    style.border.width = bw;
                }
                if let Some(br) = r.border_radius {
                    style.border.radius = raio_de(br, r.border_radius_corners);
                }
                if let Some(tc) = r.text_color.as_deref().and_then(parse_hex_color) {
                    style.value = tc;
                }
            };
            if let Some(r) = base.as_ref() {
                apply(&mut style, r);
            }
            let overlay = match status {
                Status::Hovered => hover_ov.as_ref(),
                Status::Focused { .. } => focus_ov.as_ref(),
                Status::Disabled => disabled_ov.as_ref(),
                Status::Active => None,
            };
            if let Some(r) = overlay {
                apply(&mut style, r);
            }
            // `:invalid` is engine-tracked, not an iced Status — layer it on
            // top of whatever the pointer state resolved to (but never fight
            // the greyed-out `Disabled` look).
            if !matches!(status, Status::Disabled)
                && let Some(r) = invalid_ov.as_ref()
            {
                apply(&mut style, r);
            }
            style
        });
    }

    ed.into()
}

/// Helper to parse iced::Length from optional string.
///
/// Aceita: `fill`, `shrink`, um número (px fixo), e **pesos de flex**
/// `fill N` / `fill-N` → `Length::FillPortion(N)` (divide o espaço livre entre
/// irmãos proporcionalmente; `fill 2` ocupa o dobro de um `fill`). Tudo
/// case-insensitive. Valor inválido cai em `shrink`.
pub(crate) fn parse_length(s: &Option<String>) -> Length {
    let Some(raw) = s.as_deref() else {
        return Length::Shrink;
    };
    let v = raw.trim();
    if igual_ci(v, "fill") {
        return Length::Fill;
    }
    if igual_ci(v, "shrink") {
        return Length::Shrink;
    }
    // `fill 2` / `fill-2` → FillPortion(2).
    if v.len() > 4
        && igual_ci(&v[..4], "fill")
        && let Ok(p) = v[4..].trim_start_matches([' ', '-']).trim().parse::<u16>()
    {
        return Length::FillPortion(p.max(1));
    }
    match v.parse::<f32>() {
        Ok(f) => Length::Fixed(f),
        Err(_) => Length::Shrink,
    }
}

/// Helper to parse Padding
pub(crate) fn parse_padding(s: &Option<String>) -> Padding {
    if let Some(p_str) = s {
        let parts: Vec<f32> = p_str
            .split_whitespace()
            .filter_map(|p| p.parse::<f32>().ok())
            .collect();
        match parts.len() {
            1 => Padding::new(parts[0]),
            2 => Padding {
                top: parts[0],
                right: parts[1],
                bottom: parts[0],
                left: parts[1],
            },
            4 => Padding {
                top: parts[0],
                right: parts[1],
                bottom: parts[2],
                left: parts[3],
            },
            _ => Padding::ZERO,
        }
    } else {
        Padding::ZERO
    }
}

/// Helper to parse alignment
fn parse_alignment(s: Option<&str>) -> Option<Alignment> {
    match s {
        Some("start") | Some("Start") | Some("START") => Some(Alignment::Start),
        Some("center") | Some("Center") | Some("CENTER") => Some(Alignment::Center),
        Some("end") | Some("End") | Some("END") => Some(Alignment::End),
        _ => None,
    }
}

/// `anchor="…"` num filho de `stack`: um dos nove cantos da grade 3×3, sem
/// coordenada — o par de [`Alignment`] que um `container` `Fill` usa para
/// grudar naquele canto. Aceita hífen ou sublinhado; o que não casa cai no
/// canto superior esquerdo, como um `x="0" y="0"` teria dado.
fn anchor_align(s: &str) -> (Alignment, Alignment) {
    let norm = s.trim().to_lowercase().replace('_', "-");
    match norm.as_str() {
        "top" => (Alignment::Center, Alignment::Start),
        "top-right" | "topright" => (Alignment::End, Alignment::Start),
        "left" => (Alignment::Start, Alignment::Center),
        "center" | "middle" => (Alignment::Center, Alignment::Center),
        "right" => (Alignment::End, Alignment::Center),
        "bottom-left" | "bottomleft" => (Alignment::Start, Alignment::End),
        "bottom" => (Alignment::Center, Alignment::End),
        "bottom-right" | "bottomright" => (Alignment::End, Alignment::End),
        // "top-left"/"topleft" e qualquer grafia não reconhecida.
        _ => (Alignment::Start, Alignment::Start),
    }
}

/// Helper to parse hex colors like #RRGGBB or #RRGGBBAA
pub fn parse_hex_color(s: &str) -> Option<Color> {
    let s = s.trim().trim_start_matches('#');
    if s.len() == 6 {
        let r = u8::from_str_radix(&s[0..2], 16).ok()? as f32 / 255.0;
        let g = u8::from_str_radix(&s[2..4], 16).ok()? as f32 / 255.0;
        let b = u8::from_str_radix(&s[4..6], 16).ok()? as f32 / 255.0;
        Some(Color { r, g, b, a: 1.0 })
    } else if s.len() == 8 {
        let r = u8::from_str_radix(&s[0..2], 16).ok()? as f32 / 255.0;
        let g = u8::from_str_radix(&s[2..4], 16).ok()? as f32 / 255.0;
        let b = u8::from_str_radix(&s[4..6], 16).ok()? as f32 / 255.0;
        let a = u8::from_str_radix(&s[6..8], 16).ok()? as f32 / 255.0;
        Some(Color { r, g, b, a })
    } else {
        None
    }
}

thread_local! {
    /// Memoização de `image::Handle`/`svg::Handle` por caminho de origem, viva
    /// pelo processo. `render_node` roda a cada redraw; sem isto cada quadro
    /// releria o arquivo (dev/`DiskAssets`) ou recopiaria+re-hashearia os bytes
    /// embutidos (release) por nó de imagem. Os assets binários são imutáveis
    /// no processo, então a identidade é o caminho — e o cache atravessa todos
    /// os motores/janelas (mesma imagem = mesmo handle). Por-thread, o que casa
    /// com a thread única da UI (e isola threads de teste).
    static IMAGE_HANDLES: RefCell<HashMap<String, image::Handle>> =
        RefCell::new(HashMap::default());
    /// Largura e altura em pixels, lidas na mesma leitura do handle.
    static IMAGE_SIZES: RefCell<HashMap<String, (u32, u32)>> = RefCell::new(HashMap::default());
    static SVG_HANDLES: RefCell<HashMap<String, svg::Handle>> = RefCell::new(HashMap::default());
}

/// `image::Handle` para `source`, do cache ou construído (uma vez) a partir dos
/// bytes da fonte de assets. Leitura falha → handle vazio (degrada, não quebra).
pub(crate) fn cached_image_handle(
    source: &str,
    assets: &dyn crate::asset_source::AssetSource,
) -> image::Handle {
    if let Some(h) = IMAGE_HANDLES.with(|c| c.borrow().get(source).cloned()) {
        return h;
    }
    // Assets embutidos chegam emprestados do binário (`'static`): o `Bytes`
    // aponta para eles, sem copiar cada imagem para o heap.
    let bytes = assets.read_bytes(source).unwrap_or_default();
    let size = ::image::ImageReader::new(std::io::Cursor::new(&bytes[..]))
        .with_guessed_format()
        .ok()
        .and_then(|r| r.into_dimensions().ok());
    if let Some(size) = size {
        IMAGE_SIZES.with(|c| c.borrow_mut().insert(source.to_string(), size));
    }
    let h = match bytes {
        std::borrow::Cow::Borrowed(b) => image::Handle::from_bytes(b),
        std::borrow::Cow::Owned(v) => image::Handle::from_bytes(v),
    };
    IMAGE_HANDLES.with(|c| c.borrow_mut().insert(source.to_string(), h.clone()));
    h
}

pub(crate) fn image_size(source: &str) -> Option<(u32, u32)> {
    IMAGE_SIZES.with(|c| c.borrow().get(source).copied())
}

thread_local! {
    /// `qr_code::Data` por conteúdo — o análogo de `SVG_HANDLES`, mas sem
    /// clonar: `Data` guarda um `canvas::Cache` que não é `Clone`, então o
    /// que a `HashMap` guarda é a referência `'static` de um `Box::leak`, não
    /// o valor. Vaza uma vez por conteúdo **distinto** — aceitável para um
    /// widget "quase só encanamento" (`PLANO_WIDGETS.md`, Onda 11) que não se
    /// espera ver com dezenas de conteúdos diferentes trocando a cada quadro.
    static QR_DATA: RefCell<HashMap<String, &'static iced::widget::qr_code::Data>> =
        RefCell::new(HashMap::new());
}

/// `qr_code::Data` para `content`, cacheado por `QR_DATA`. Um conteúdo maior
/// que o que um QR code aguenta (a versão 40, o teto do padrão) devolve o
/// `Data` de uma string vazia — o mesmo "degrada em silêncio" de um
/// `image` sem `src`, em vez de um `panic` por causa de um texto grande
/// demais colado num atributo.
fn qr_data_for(content: &str) -> &'static iced::widget::qr_code::Data {
    use iced::widget::qr_code;
    if let Some(d) = QR_DATA.with(|c| c.borrow().get(content).copied()) {
        return d;
    }
    let data = qr_code::Data::new(content)
        .unwrap_or_else(|_| qr_code::Data::new("").expect("qr code de uma string vazia não falha"));
    let leaked: &'static qr_code::Data = Box::leak(Box::new(data));
    QR_DATA.with(|c| c.borrow_mut().insert(content.to_string(), leaked));
    leaked
}

/// `svg::Handle` para `source` — análogo a [`cached_image_handle`].
fn cached_svg_handle(source: &str, assets: &dyn crate::asset_source::AssetSource) -> svg::Handle {
    if let Some(h) = SVG_HANDLES.with(|c| c.borrow().get(source).cloned()) {
        return h;
    }
    // Idem: o `svg::Handle` aceita o `Cow` como veio, sem copiar o embutido.
    let bytes = crate::blocos::icones::embutido(source)
        .map(std::borrow::Cow::Borrowed)
        .or_else(|| assets.read_bytes(source).ok())
        .unwrap_or_default();
    let h = svg::Handle::from_memory(bytes);
    SVG_HANDLES.with(|c| c.borrow_mut().insert(source.to_string(), h.clone()));
    h
}

/// Generate Iced widgets recursively from UiNode tree.
/// References to strings are borrowed directly from the AST node with lifetime 'a.
/// O que o render sabe da **janela**, e que não está na árvore: onde cada
/// `scrollable` está rolado e qual a altura da área visível.
///
/// Desce junto com a recursão porque a virtualização de um `Column` precisa
/// saber a janela do `scrollable` que o envolve — informação que só existe um
/// nível acima dele.
#[derive(Clone, Copy)]
pub struct RenderView<'a> {
    /// Deslocamento de cada `scrollable`, pelo `node_id`.
    pub scroll: &'a crate::eval::FxMapPub<u64, f32>,
    /// Altura da janela do app — o teto de quanto um `scrollable` pode
    /// mostrar. Usar a altura da janela (e não a do próprio scrollable, que só
    /// o layout do iced conhece) faz a conta pecar **por excesso**: monta-se
    /// alguns itens a mais, nunca de menos.
    pub altura_janela: f32,
    /// A janela do `scrollable` mais próximo acima: `(deslocamento, altura)`.
    /// `None` fora de um scrollable — e aí não há o que virtualizar.
    pub janela: Option<(f32, f32)>,
}

/// A chave de um item de lista: a do `each`, ou o nó do AST e a posição `i`.
fn chave_de_item(c: &UiNode, i: usize) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    match c.item_key() {
        Some(k) => ("item", k).hash(&mut h),
        None => ("no", c.node_id, i).hash(&mut h),
    }
    h.finish()
}

impl RenderView<'_> {
    /// A fatia de filhos que cai na janela visível deste `scrollable`.
    fn fatia(&self, total: usize, passo: f32) -> Option<(usize, usize)> {
        let (deslocamento, altura) = self.janela?;
        janela_visivel(total, passo, deslocamento, altura, MARGEM_VIRTUAL)
    }
}

/// Itens montados **fora** da tela, de cada lado. É o que evita a faixa branca
/// de um quadro quando a rolagem anda mais rápido que o render.
const MARGEM_VIRTUAL: usize = 3;

/// Quais filhos montar, dado que cada um ocupa `passo` pixels (altura mais o
/// `spacing`), a rolagem está em `deslocamento` e a área visível tem `altura`.
///
/// Devolve `(quantos pular, quantos mostrar)`, ou `None` quando não vale a pena
/// virtualizar — lista vazia, passo inválido, ou tudo já cabendo na tela (aí a
/// virtualização só acrescentaria dois vãos e nenhum ganho).
///
/// Separada do render por ser a única parte com aritmética que pode errar: um
/// deslocamento maior que a lista (a lista encolheu e a rolagem não acompanhou)
/// precisa sair pelo lado seguro, não estourar um `usize`.
fn janela_visivel(
    total: usize,
    passo: f32,
    deslocamento: f32,
    altura: f32,
    margem: usize,
) -> Option<(usize, usize)> {
    if total == 0 || !passo.is_finite() || passo <= 0.0 || !altura.is_finite() || altura <= 0.0 {
        return None;
    }
    let bruto = (deslocamento.max(0.0) / passo).floor();
    let cabem = (altura / passo).ceil() as usize + 1 + margem * 2;
    // A última janela é a do fim da lista. Um deslocamento além dela é de antes de a lista
    // encolher, e o `scrollable` não avisa o novo quando tudo passa a caber: sem este teto
    // ficariam montados só os últimos itens, com o resto em branco.
    let primeiro = if bruto.is_finite() && bruto >= 0.0 {
        (bruto as usize)
            .saturating_sub(margem)
            .min(total.saturating_sub(cabem))
    } else {
        0
    };
    let quantos = cabem.min(total - primeiro);
    (primeiro > 0 || quantos < total).then_some((primeiro, quantos))
}

// ── O calendário: uma primitiva, três tags ───────────────────────────────────

/// Chave **global** com o dia sob o cursor num `daterangepicker` cujo fim
/// ainda não foi escolhido — é ela que pinta a faixa provisória entre o início
/// e o cursor.
///
/// Global, e legitimamente: só uma célula da tela inteira está sob o cursor por
/// vez. Mesma família do [`TIMEEDIT_SEL_CONTEXT`] e do `__drag_key`.
pub(crate) const CAL_HOVER_CONTEXT: &str = "__cal_hover";

/// Prefixo da chave (por instância, não global) onde mora o mês visível e o
/// nível da escada de drill-up: `__cal_<chave-do-app>`.
pub(crate) const CAL_VIEW_PREFIX: &str = "__cal_";

/// Rótulos padrão, em pt-BR. Sobrescritíveis por prop (`month_names`,
/// `day_names`) — o motor não tem camada de i18n, e inventar uma para três
/// tags seria o rabo abanando o cachorro.
const MESES_PT: [&str; 12] = [
    "Janeiro",
    "Fevereiro",
    "Março",
    "Abril",
    "Maio",
    "Junho",
    "Julho",
    "Agosto",
    "Setembro",
    "Outubro",
    "Novembro",
    "Dezembro",
];
const DIAS_PT: [&str; 7] = ["D", "S", "T", "Q", "Q", "S", "S"];

/// O que a chave `__cal_<chave>` guarda: o mês visível e o degrau da escada.
#[derive(Clone, Copy)]
struct CalView {
    ano: i64,
    mes: i64,
    /// `d` dia · `M` mês · `y` ano.
    nivel: char,
}

impl CalView {
    /// `"2026-09|M"`. O nível vai junto porque o drill-up é navegação, não
    /// valor: subir para a tela de meses não pode mexer na chave do app.
    fn serializa(&self) -> String {
        format!("{:04}-{:02}|{}", self.ano, self.mes, self.nivel)
    }

    /// Tolerante como todo parse deste arquivo: o que faltar cai no default,
    /// para uma chave semeada à mão (ou não semeada) nunca desenhar quebrado.
    fn parse(bruto: Option<&String>, padrao_ano: i64, padrao_mes: i64, padrao_nivel: char) -> Self {
        let mut eu = Self {
            ano: padrao_ano,
            mes: padrao_mes,
            nivel: padrao_nivel,
        };
        let Some(bruto) = bruto.map(|s| s.trim()).filter(|s| !s.is_empty()) else {
            return eu;
        };
        let (data, nivel) = match bruto.split_once('|') {
            Some((d, n)) => (d, n.chars().next()),
            None => (bruto, None),
        };
        let mut it = data.split('-');
        if let Some(a) = it.next().and_then(|v| v.parse::<i64>().ok()) {
            eu.ano = a.clamp(1, 9999);
        }
        if let Some(m) = it.next().and_then(|v| v.parse::<i64>().ok()) {
            eu.mes = m.clamp(1, 12);
        }
        if let Some(n) = nivel.filter(|n| matches!(n, 'd' | 'M' | 'y')) {
            eu.nivel = n;
        }
        eu
    }
}

/// `YYYY-MM-DD` (ou `YYYY-MM`, ou `YYYY`) → `(ano, mês, dia)`. `None` quando a
/// chave está vazia ou não é uma data — a diferença que o [`Instante`] apaga de
/// propósito (lá, o vazio vira 2000-01-01) e que aqui importa: uma chave sem
/// data escolhida não pode acender célula nenhuma.
fn iso_ymd(bruto: &str) -> Option<(i64, i64, i64)> {
    let bruto = bruto.trim();
    if bruto.is_empty() {
        return None;
    }
    // Um `YYYY-MM-DD HH:MM` também entra: quem grava a mesma chave com um
    // `datetimeedit` do lado não devia perder o realce por causa da hora.
    let data = bruto.split([' ', 'T']).next().unwrap_or(bruto);
    let mut it = data.split('-');
    let ano = it.next()?.trim().parse::<i64>().ok()?;
    let mes = it
        .next()
        .and_then(|v| v.trim().parse::<i64>().ok())
        .unwrap_or(1);
    let dia = it
        .next()
        .and_then(|v| v.trim().parse::<i64>().ok())
        .unwrap_or(1);
    (1..=9999)
        .contains(&ano)
        .then_some((ano, mes.clamp(1, 12), dia.clamp(1, 31)))
}

/// Chave de ordenação de uma data — o dia absoluto. Comparar `(a, m, d)` como
/// tupla daria o mesmo, mas o intervalo precisa de "está entre", e isso é mais
/// legível sobre um número só.
fn ordem(ymd: (i64, i64, i64)) -> i64 {
    days_from_civil(ymd.0, ymd.1, ymd.2)
}

/// O papel visual de uma célula do calendário. Uma enum, e não três `bool`s,
/// porque os estados são mutuamente exclusivos e a pintura é um `match` só.
#[derive(Clone, Copy, PartialEq)]
enum CelEstado {
    /// Fora do mês visível, fora de `min`/`max`, ou o cabeçalho da semana.
    Inerte,
    Normal,
    /// A ponta de um intervalo, ou o dia escolhido.
    Selecionada,
    /// O miolo de um intervalo (escolhido ou provisório, sob o cursor).
    Faixa,
    /// Hoje, quando não está selecionado — só o contorno.
    Hoje,
}

/// Uma célula da grade: um botão de tamanho fixo (é o que alinha as colunas sem
/// um `Grid`) pintado conforme o estado.
fn cal_celula<'a>(
    rotulo: String,
    estado: CelEstado,
    largura: f32,
    msg: Option<EngineMessage>,
) -> Element<'a, EngineMessage> {
    let mut b = button(
        text(rotulo)
            .size(13)
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center),
    )
    .width(Length::Fixed(largura))
    .padding(Padding {
        top: 5.0,
        right: 0.0,
        bottom: 5.0,
        left: 0.0,
    })
    .style(move |theme: &iced::Theme, status| {
        let p = theme.extended_palette();
        let pairado = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let (fundo, cor, borda) = match estado {
            CelEstado::Inerte => (None, p.background.weak.color, None),
            CelEstado::Selecionada => (Some(p.primary.base.color), p.primary.base.text, None),
            CelEstado::Faixa => (Some(p.primary.weak.color), p.primary.weak.text, None),
            CelEstado::Hoje => (
                pairado.then_some(p.background.weak.color),
                p.background.base.text,
                Some(p.primary.base.color),
            ),
            CelEstado::Normal => (
                pairado.then_some(p.background.weak.color),
                p.background.base.text,
                None,
            ),
        };
        button::Style {
            background: fundo.map(Background::Color),
            text_color: cor,
            border: match borda {
                Some(c) => Border {
                    color: c,
                    width: 1.0,
                    radius: 4.0.into(),
                },
                None => Border::default().rounded(4),
            },
            ..button::Style::default()
        }
    });
    if let Some(m) = msg {
        b = b.on_press(m);
    }
    b.into()
}

/// O `calendar` / `monthyearpicker` / `daterangepicker`: a grade, a
/// navegação e a escada de drill-up.
///
/// Longa porque a grade é um laço e os três níveis são três laços — mas é tudo
/// aritmética local: o único estado que sai daqui são as duas chaves do motor
/// (`__cal_<chave>`, `__cal_hover`) e a(s) chave(s) que o app nomeou.
#[allow(clippy::too_many_arguments)]
fn render_calendar<'a>(
    largura: Length,
    context: &'a ContextMap,
    value_var: &'a str,
    end_var: &'a str,
    month_var: &'a str,
    today: &'a str,
    min: &'a str,
    max: &'a str,
    mode: char,
    monday_first: bool,
    months: u8,
    range: bool,
    month_names: &'a str,
    day_names: &'a str,
    on_change: &'a str,
    // Pares gravados **junto com a escolha de um valor** — nunca com a
    // navegação de mês, que não escolhe nada.
    //
    // Existe por causa de um consumidor só, e ele explica a forma: o
    // `calendarPopup` do `dateedit` precisa **fechar o painel** no mesmo
    // passo em que o dia é escolhido. Fosse uma segunda mensagem, o painel
    // ficaria um quadro no ar depois do clique.
    //
    // No modo que delega (`onChange` preenchido) eles viajam num
    // `EngineMessage::PatchThen`: são estado do MOTOR, e não é o handler do
    // app que decide se um painel fecha.
    extra_ao_escolher: Vec<(String, String)>,
) -> Element<'a, EngineMessage> {
    let hoje = iso_ymd(today);
    let inicio_sel = iso_ymd(context.get(value_var).map(String::as_str).unwrap_or(""));
    let fim_sel = if range {
        iso_ymd(context.get(end_var).map(String::as_str).unwrap_or(""))
    } else {
        None
    };
    let piso_min = iso_ymd(min).map(ordem);
    let teto_max = iso_ymd(max).map(ordem);

    // O mês visível: a chave do app quando `month=` a nomeia, senão a do motor.
    // As duas guardam o mesmo formato, então trocar de uma para a outra não
    // muda uma linha do resto.
    let chave_view = if month_var.is_empty() {
        format!("{CAL_VIEW_PREFIX}{value_var}")
    } else {
        month_var.to_string()
    };
    // Sem nada gravado, a grade abre no mês da data escolhida — e, sem data, no
    // de hoje. Abrir em 2000-01 seria tecnicamente correto e inútil.
    let (pa, pm) = inicio_sel
        .or(hoje)
        .map(|(a, m, _)| (a, m))
        .unwrap_or((2000, 1));
    let view = CalView::parse(context.get(&chave_view), pa, pm, mode);

    let nomes_mes: Vec<&str> = if month_names.trim().is_empty() {
        MESES_PT.to_vec()
    } else {
        month_names.split_whitespace().collect()
    };
    let nome_mes = |m: i64| -> String {
        nomes_mes
            .get((m - 1).clamp(0, 11) as usize)
            .copied()
            .unwrap_or("?")
            .to_string()
    };
    let nomes_dia: Vec<&str> = if day_names.trim().is_empty() {
        DIAS_PT.to_vec()
    } else {
        day_names.split_whitespace().collect()
    };

    let acao = on_change.to_string();
    let chave = value_var.to_string();
    let chave_fim = end_var.to_string();
    let chave_view_c = chave_view.clone();

    // Gravar é sempre a mesma decisão, e é o contrato do `TextInput`: sem
    // `onChange` o widget escreve; com ele, avisa. `extra` são os pares do
    // MOTOR (mês visível, nível, hover) — esses vão junto no modo que grava, e
    // sozinhos no modo que delega, porque navegar não é escolher.
    let commit = move |valor: Vec<(String, String)>, delegado: String| -> EngineMessage {
        if acao.is_empty() {
            let mut pares = valor;
            pares.extend_from_slice(&extra_ao_escolher);
            EngineMessage::ContextPatch(pares)
        } else {
            let avisa = EngineMessage::UiInputChanged {
                action: acao.clone(),
                value: delegado,
            };
            if extra_ao_escolher.is_empty() {
                avisa
            } else {
                EngineMessage::PatchThen {
                    patch: extra_ao_escolher.clone(),
                    inner: Box::new(avisa),
                }
            }
        }
    };

    // ‹ › e o título. O passo depende do degrau: um mês na grade de dias, um
    // ano na de meses, um bloco de 16 na de anos — a mesma escada do Qt.
    let passo_nav = move |delta: i64| -> (i64, i64) {
        match view.nivel {
            'M' => (view.ano + delta, view.mes),
            'y' => (view.ano + delta * 16, view.mes),
            _ => {
                let bruto = (view.ano * 12 + view.mes - 1) + delta;
                (bruto.div_euclid(12), bruto.rem_euclid(12) + 1)
            }
        }
    };
    let nav = |delta: i64| -> EngineMessage {
        let (a, m) = passo_nav(delta);
        EngineMessage::ContextPatch(vec![(
            chave_view_c.clone(),
            CalView {
                ano: a.clamp(1, 9999),
                mes: m,
                nivel: view.nivel,
            }
            .serializa(),
        )])
    };

    let titulo = match view.nivel {
        'M' => format!("{}", view.ano),
        'y' => {
            let base = view.ano - view.ano.rem_euclid(16);
            format!("{}–{}", base, base + 15)
        }
        _ if months > 1 => {
            let bruto = view.ano * 12 + view.mes - 1 + (months as i64 - 1);
            format!(
                "{} {} – {} {}",
                nome_mes(view.mes),
                view.ano,
                nome_mes(bruto.rem_euclid(12) + 1),
                bruto.div_euclid(12)
            )
        }
        _ => format!("{} {}", nome_mes(view.mes), view.ano),
    };

    // Subir a escada é navegação pura: sempre um `ContextPatch`, mesmo quando o
    // widget delega a escrita da chave.
    let sobe = (view.nivel != 'y').then(|| {
        EngineMessage::ContextPatch(vec![(
            chave_view.clone(),
            CalView {
                ano: view.ano,
                mes: view.mes,
                nivel: if view.nivel == 'd' { 'M' } else { 'y' },
            }
            .serializa(),
        )])
    });

    let seta = |glifo: &'static str, msg: EngineMessage| {
        button(text(glifo).size(14))
            .padding(Padding {
                top: 2.0,
                right: 9.0,
                bottom: 2.0,
                left: 9.0,
            })
            .on_press(msg)
            .style(|theme: &iced::Theme, status| {
                let p = theme.extended_palette();
                button::Style {
                    background: matches!(status, button::Status::Hovered | button::Status::Pressed)
                        .then_some(Background::Color(p.background.weak.color)),
                    text_color: p.background.strong.text,
                    border: Border::default().rounded(4),
                    ..button::Style::default()
                }
            })
    };

    let mut btn_titulo = button(
        text(titulo)
            .size(14)
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center),
    )
    .width(Length::Fill)
    .padding(Padding {
        top: 2.0,
        right: 6.0,
        bottom: 2.0,
        left: 6.0,
    })
    .style(|theme: &iced::Theme, status| {
        let p = theme.extended_palette();
        button::Style {
            background: matches!(status, button::Status::Hovered | button::Status::Pressed)
                .then_some(Background::Color(p.background.weak.color)),
            text_color: p.background.base.text,
            border: Border::default().rounded(4),
            ..button::Style::default()
        }
    });
    if let Some(m) = sobe {
        btn_titulo = btn_titulo.on_press(m);
    }

    let cabecalho = row![seta("‹", nav(-1)), btn_titulo, seta("›", nav(1))]
        .spacing(2)
        .align_y(iced::Alignment::Center);

    const CEL: f32 = 34.0;
    let largura_grade = CEL * 7.0;

    // Um dia é escolhível? Fora de `min`/`max` a célula fica inerte — que é o
    // que "limite" significa aqui: nem clique, nem realce de hover.
    let na_faixa =
        |o: i64| -> bool { piso_min.is_none_or(|p| o >= p) && teto_max.is_none_or(|t| o <= t) };

    let corpo: Element<'a, EngineMessage> = match view.nivel {
        // ── a grade de dias ─────────────────────────────────────────────────
        'd' => {
            let hover = if range {
                iso_ymd(
                    context
                        .get(CAL_HOVER_CONTEXT)
                        .map(String::as_str)
                        .unwrap_or(""),
                )
                .map(ordem)
            } else {
                None
            };
            let o_inicio = inicio_sel.map(ordem);
            let o_fim = fim_sel.map(ordem);
            // A faixa provisória: do início até o cursor, enquanto o fim não
            // foi escolhido. É o único motivo de o hover existir.
            let (faixa_a, faixa_b) = match (o_inicio, o_fim, hover) {
                (Some(a), Some(b), _) => (Some(a.min(b)), Some(a.max(b))),
                (Some(a), None, Some(h)) if h >= a => (Some(a), Some(h)),
                _ => (None, None),
            };

            let mut grades = row![].spacing(14).align_y(iced::Alignment::Start);
            for k in 0..months as i64 {
                let bruto = view.ano * 12 + view.mes - 1 + k;
                let (ano, mes) = (bruto.div_euclid(12), bruto.rem_euclid(12) + 1);
                let mut grade = column![].spacing(2);

                if months > 1 {
                    grade = grade.push(
                        text(format!("{} {}", nome_mes(mes), ano))
                            .size(12)
                            .width(Length::Fixed(largura_grade))
                            .align_x(iced::alignment::Horizontal::Center),
                    );
                }

                // O cabeçalho da semana. `monday_first` gira a lista de sete
                // iniciais, em vez de exigir uma segunda lista na prop.
                let mut semana = row![].spacing(0);
                for i in 0..7usize {
                    let idx = if monday_first { (i + 1) % 7 } else { i };
                    semana = semana.push(cal_celula(
                        nomes_dia.get(idx).copied().unwrap_or("?").to_string(),
                        CelEstado::Inerte,
                        CEL,
                        None,
                    ));
                }
                grade = grade.push(semana);

                let primeiro = dia_da_semana(ano, mes, 1);
                let vao = if monday_first {
                    (primeiro + 6).rem_euclid(7)
                } else {
                    primeiro
                };
                let total = dias_no_mes(ano, mes);
                for linha in 0..6i64 {
                    let mut r = row![].spacing(0);
                    for col in 0..7i64 {
                        let dia = linha * 7 + col - vao + 1;
                        if dia < 1 || dia > total {
                            // Célula do mês vizinho: aparece vazia e inerte.
                            // Deixá-la clicável exigiria mover o mês visível
                            // junto com a escolha, e no modo que DELEGA a
                            // escrita o widget não pode fazer as duas coisas
                            // numa mensagem só — as setas ‹ › cobrem o caso.
                            r = r.push(cal_celula(String::new(), CelEstado::Inerte, CEL, None));
                            continue;
                        }
                        let o = days_from_civil(ano, mes, dia);
                        let iso = format!("{ano:04}-{mes:02}-{dia:02}");
                        let selecionado = o_inicio == Some(o) || o_fim == Some(o);
                        let estado = if !na_faixa(o) {
                            CelEstado::Inerte
                        } else if selecionado {
                            CelEstado::Selecionada
                        } else if faixa_a.is_some_and(|a| o > a) && faixa_b.is_some_and(|b| o < b) {
                            CelEstado::Faixa
                        } else if hoje.map(ordem) == Some(o) {
                            CelEstado::Hoje
                        } else {
                            CelEstado::Normal
                        };

                        let msg = na_faixa(o).then(|| {
                            if range {
                                // Início e fim numa mordida: primeiro clique
                                // (ou clique depois de um par fechado, ou antes
                                // do início) recomeça; o segundo fecha.
                                let recomeca = o_inicio.is_none()
                                    || o_fim.is_some()
                                    || o_inicio.is_some_and(|a| o < a);
                                let (ini, fim) = if recomeca {
                                    (iso.clone(), String::new())
                                } else {
                                    (
                                        context.get(&chave).cloned().unwrap_or_default(),
                                        iso.clone(),
                                    )
                                };
                                commit(
                                    vec![
                                        (chave.clone(), ini.clone()),
                                        (chave_fim.clone(), fim.clone()),
                                    ],
                                    format!("{ini} {fim}").trim_end().to_string(),
                                )
                            } else {
                                commit(vec![(chave.clone(), iso.clone())], iso.clone())
                            }
                        });

                        let cel = cal_celula(dia.to_string(), estado, CEL, msg);
                        // O hover só é rastreado enquanto há uma ponta aberta:
                        // fora disso seria uma mensagem por célula visitada,
                        // 42 por grade, sem nada para pintar com ela.
                        let rastreia_hover =
                            range && o_inicio.is_some() && o_fim.is_none() && na_faixa(o);
                        r = r.push(if rastreia_hover {
                            mouse_area(cel)
                                .on_enter(EngineMessage::ContextPatch(vec![(
                                    CAL_HOVER_CONTEXT.to_string(),
                                    iso,
                                )]))
                                .into()
                        } else {
                            cel
                        });
                    }
                    grade = grade.push(r);
                }
                grades = grades.push(grade);
            }
            grades.into()
        }
        // ── a grade de meses (o drill-up do Qt, promovido a tag) ────────────
        'M' => {
            let sel_mes = inicio_sel
                .filter(|(a, _, _)| *a == view.ano)
                .map(|(_, m, _)| m);
            let mut grade = column![].spacing(4);
            for linha in 0..4i64 {
                let mut r = row![].spacing(4);
                for col in 0..3i64 {
                    let m = linha * 3 + col + 1;
                    let estado = if sel_mes == Some(m) && mode == 'M' {
                        CelEstado::Selecionada
                    } else if hoje.is_some_and(|(a, hm, _)| a == view.ano && hm == m) {
                        CelEstado::Hoje
                    } else {
                        CelEstado::Normal
                    };
                    // Clicar num mês GRAVA quando o piso da escada é o mês
                    // (`monthyearpicker`); senão só desce um degrau.
                    let msg = if mode == 'M' {
                        let iso = format!("{:04}-{m:02}", view.ano);
                        Some(commit(vec![(chave.clone(), iso.clone())], iso))
                    } else {
                        Some(EngineMessage::ContextPatch(vec![(
                            chave_view.clone(),
                            CalView {
                                ano: view.ano,
                                mes: m,
                                nivel: 'd',
                            }
                            .serializa(),
                        )]))
                    };
                    r = r.push(cal_celula(
                        nome_mes(m).chars().take(3).collect::<String>(),
                        estado,
                        (largura_grade - 8.0) / 3.0,
                        msg,
                    ));
                }
                grade = grade.push(r);
            }
            grade.into()
        }
        // ── a grade de anos ─────────────────────────────────────────────────
        _ => {
            let base = view.ano - view.ano.rem_euclid(16);
            let sel_ano = inicio_sel.map(|(a, _, _)| a);
            let mut grade = column![].spacing(4);
            for linha in 0..4i64 {
                let mut r = row![].spacing(4);
                for col in 0..4i64 {
                    let a = base + linha * 4 + col;
                    let estado = if sel_ano == Some(a) && mode == 'y' {
                        CelEstado::Selecionada
                    } else if hoje.is_some_and(|(ha, _, _)| ha == a) {
                        CelEstado::Hoje
                    } else {
                        CelEstado::Normal
                    };
                    let msg = if mode == 'y' {
                        let iso = format!("{a:04}");
                        Some(commit(vec![(chave.clone(), iso.clone())], iso))
                    } else {
                        Some(EngineMessage::ContextPatch(vec![(
                            chave_view.clone(),
                            CalView {
                                ano: a,
                                mes: view.mes,
                                nivel: 'M',
                            }
                            .serializa(),
                        )]))
                    };
                    r = r.push(cal_celula(
                        a.to_string(),
                        estado,
                        (largura_grade - 12.0) / 4.0,
                        msg,
                    ));
                }
                grade = grade.push(r);
            }
            grade.into()
        }
    };

    // Uma caixa só em volta de tudo, como o `QCalendarWidget` — e, como o
    // `DateTimeEdit`, pintada aqui dentro: a primitiva é uma composição em
    // Rust, então ela já controla o próprio tamanho e o wrap genérico de
    // background/borda nunca precisa decidir por ela (ver `PRIMITIVAS.md`).
    container(column![cabecalho, corpo].spacing(6))
        .padding(8)
        .width(largura)
        .style(|theme: &iced::Theme| {
            let p = theme.extended_palette();
            container::Style {
                background: Some(Background::Color(p.background.base.color)),
                border: Border {
                    color: p.background.strong.color,
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            }
        })
        .into()
}

// ── Paginação, nota por estrelas e campo mascarado ───────────────────────────

/// Chave **global** com a estrela sob o cursor num `rating`, no formato
/// `"chave:<n>"`.
///
/// Global pelo mesmo motivo do [`CAL_HOVER_CONTEXT`]: só uma estrela da tela
/// inteira está sob o cursor por vez. A identidade da instância viaja no valor,
/// e é ela que mantém dois `rating` independentes.
pub(crate) const RATING_HOVER_CONTEXT: &str = "__rating";

/// A janela de números de uma paginação: quais páginas aparecem, dado o total,
/// a atual e quantos números cabem.
///
/// A janela **anda** com a página, mas gruda nas pontas: perto do começo ela
/// não sai de 1, perto do fim não passa do total. É o que evita o efeito de
/// ver `3 4 5 6 7` quando se está na página 1.
///
/// Isto é a razão de o `Pagination` ser primitiva e não builtin: é repetição
/// dirigida por um **número**, e o `for-each` do motor lê uma coleção.
fn janela_paginas(pagina: usize, total: usize, largura: usize) -> std::ops::RangeInclusive<usize> {
    // `total = 0` não chega aqui pelo render (ele esconde o widget antes), mas
    // a função é pública para o teste e um `max(1)` custa menos do que um
    // intervalo vazio que o chamador teria de tratar.
    let total = total.max(1);
    let largura = largura.clamp(1, total);
    let meia = largura / 2;
    let inicio = pagina
        .saturating_sub(meia)
        .max(1)
        .min(total.saturating_sub(largura) + 1);
    inicio..=(inicio + largura - 1).min(total)
}

/// Aplica a máscara a um valor **cru**, parando no primeiro símbolo que o cru
/// não alimenta.
///
/// Os literais entram **antes** do dado seguinte, não depois do anterior: com
/// `"###.###"` e o cru `"123"` a saída é `"123"`, não `"123."` — um separador
/// pendurado no fim faz o cursor parecer estar no lugar errado enquanto se
/// digita.
fn aplica_mascara(cru: &str, mascara: &str) -> String {
    let mut saida = String::with_capacity(mascara.len());
    let mut fonte = cru.chars().peekable();
    let mut pendentes = String::new();
    for simbolo in mascara.chars() {
        match simbolo {
            '#' | 'A' | '*' => {
                let Some(c) = fonte.next() else { break };
                saida.push_str(&pendentes);
                pendentes.clear();
                saida.push(c);
            }
            // Literal: só entra se ainda houver dado depois dele.
            literal => pendentes.push(literal),
        }
    }
    saida
}

/// Extrai de um texto **qualquer** os caracteres que a máscara aceita, na
/// ordem, respeitando o tipo de cada posição.
///
/// É a volta do [`aplica_mascara`]: o `on_input` do `iced` entrega a string
/// exibida já editada (com os separadores dentro), e o que a chave guarda é o
/// cru. Filtrar por posição — e não só "tira o que não é dígito" — é o que faz
/// uma máscara mista (`AAA#*##`, a placa Mercosul) aceitar letra e dígito no
/// lugar certo.
fn extrai_cru(texto: &str, mascara: &str) -> String {
    let tipos: Vec<char> = mascara
        .chars()
        .filter(|c| matches!(c, '#' | 'A' | '*'))
        .collect();
    // Sem símbolos, a máscara é toda literal: nada a guardar.
    if tipos.is_empty() {
        return String::new();
    }
    let mut cru = String::with_capacity(tipos.len());
    for c in texto.chars() {
        let Some(tipo) = tipos.get(cru.chars().count()) else {
            break; // a máscara encheu — o resto da digitação cai fora
        };
        let serve = match tipo {
            '#' => c.is_ascii_digit(),
            'A' => c.is_alphabetic(),
            _ => c.is_alphanumeric(),
        };
        if serve {
            cru.push(if *tipo == 'A' || *tipo == '*' {
                c.to_ascii_uppercase()
            } else {
                c
            });
        }
    }
    cru
}

/// Onde o cursor deve ficar depois de uma edição remascarada — em caracteres
/// do texto **exibido**.
///
/// O `iced` edita a string que ele mostra e move o cursor dele pelo que ele
/// mesmo fez: uma tecla, um caractere. Só que o que volta para a tela não é
/// essa string — é o cru remascarado, e a máscara pode ter enfiado um
/// separador junto. Digitar o `4` de um CPF leva `123` a `123.4`: dois
/// caracteres a mais para um cursor que andou um. Ele fica **atrás** do dígito
/// recém-digitado e, dali em diante, cada tecla entra uma casa antes do fim —
/// quem não estiver olhando para a tela digita o CPF inteiro fora de ordem.
///
/// A conta é feita sobre o **dado**, não sobre o texto: quantos caracteres
/// crus existem antes do cursor do `iced`, e onde essa mesma quantidade de
/// dado termina no texto já remascarado. Assim ela vale para o fim da string
/// (o caso de digitar), para o meio (corrigir um dígito) e para uma colagem,
/// sem um caso especial para cada.
///
/// A posição do cursor do `iced` é **inferida**: `on_input` só entrega a
/// string editada, mas o prefixo e o sufixo que ela ainda tem em comum com a
/// anterior cercam exatamente o trecho que a edição tocou, e o cursor fica no
/// fim dele.
fn cursor_remascarado(antes: &str, digitado: &str, mascara: &str) -> usize {
    let antes: Vec<char> = antes.chars().collect();
    let dig: Vec<char> = digitado.chars().collect();

    let mut prefixo = 0;
    while prefixo < antes.len() && prefixo < dig.len() && antes[prefixo] == dig[prefixo] {
        prefixo += 1;
    }
    let mut sufixo = 0;
    while sufixo < antes.len() - prefixo
        && sufixo < dig.len() - prefixo
        && antes[antes.len() - 1 - sufixo] == dig[dig.len() - 1 - sufixo]
    {
        sufixo += 1;
    }
    // Fim do trecho inserido (numa remoção pura o trecho é vazio, e isto é o
    // ponto de onde se apagou).
    let cursor = dig.len() - sufixo;

    let crus_antes = extrai_cru(&dig[..cursor].iter().collect::<String>(), mascara)
        .chars()
        .count();
    let cru: String = extrai_cru(&dig.iter().collect::<String>(), mascara)
        .chars()
        .take(crus_antes)
        .collect();
    // `aplica_mascara` não pendura separador no fim, então o comprimento do
    // cru até aqui remascarado É a posição logo depois do último dado.
    aplica_mascara(&cru, mascara).chars().count()
}

/// Por que **não** existe um tratamento especial de backspace aqui.
///
/// A tentação é óbvia: apagar um **separador** não muda o cru (ele não estava
/// lá), então a remascaração devolveria a tela ao estado anterior e a tecla
/// pareceria não funcionar. A correção usual é "se o texto encolheu e o cru
/// não, come um caractere do cru".
///
/// Duas razões para não fazer isso:
///
/// 1. **O caso comum não acontece.** O [`aplica_mascara`] nunca emite um
///    separador pendurado no fim (`"123"`, não `"123."`), então apagar no fim
///    da string — que é onde se digita — sempre remove um caractere do cru.
/// 2. **O caso raro é uma decisão, não uma limitação.** Apagar o `.` do *meio*
///    de `"123.456"` poderia remover o `3` — o `cursor_remascarado` sabe onde
///    a tecla caiu, então dá para fazer. Não fazemos: um backspace que apaga
///    um caractere que não é o que está sob o cursor é destrutivo, e o cursor
///    fica onde estava, de modo que a tecla seguinte remove o dígito de
///    verdade. Não mexer é o comportamento seguro.
///
/// O que o cursor conhecido mudou, então, foi só o **cursor** — o valor
/// continua saindo da mesma volta pura `extrai_cru` → `aplica_mascara`.
///
/// `pagination`: primeira · anterior · a janela de números · próxima · última.
/// `shortcutinput` — ver [`NodeType::ShortcutInput`], e [`crate::keys`] para o
/// listener que o alimenta.
///
/// Um botão, e não um `textinput`: o que se faz aqui não é digitar. Um campo
/// de texto de verdade consumiria as teclas (`Status::Captured`) antes de o
/// listener global as ver — e é exatamente o que o `Ctrl+S` **não** pode
/// encontrar pela frente.
fn render_shortcut_input<'a>(
    context: &'a ContextMap,
    value_var: &'a str,
    placeholder: &'a str,
    on_change: &'a str,
) -> Element<'a, EngineMessage> {
    let armado = context
        .get(crate::keys::CAPTURA_CONTEXT)
        .is_some_and(|c| c == value_var);
    let atual = context.get(value_var).cloned().unwrap_or_default();

    let dica = if placeholder.is_empty() {
        "Clique e tecle"
    } else {
        placeholder
    };
    let rotulo = if armado {
        "Tecle a combinação…".to_string()
    } else if atual.is_empty() {
        dica.to_string()
    } else {
        atual
    };

    let _ = on_change;
    button(text(rotulo).size(13))
        .padding([6, 10])
        .on_press(EngineMessage::ShortcutArm {
            value_var: value_var.to_string(),
        })
        .style(move |theme: &iced::Theme, status| {
            let pal = theme.extended_palette();
            let borda = if armado {
                pal.primary.base.color
            } else {
                pal.background.strong.color
            };
            button::Style {
                background: Some(Background::Color(match status {
                    button::Status::Hovered => pal.background.weak.color,
                    _ => pal.background.base.color,
                })),
                text_color: pal.background.base.text,
                border: Border {
                    color: borda,
                    width: if armado { 2.0 } else { 1.0 },
                    radius: 4.0.into(),
                },
                ..Default::default()
            }
        })
        .into()
}

fn render_pagination<'a>(
    context: &'a ContextMap,
    value_var: &'a str,
    total: &'a str,
    window: usize,
    ends: bool,
    on_change: &'a str,
    dots: bool,
) -> Element<'a, EngineMessage> {
    // `total` chega como texto (ver o campo em `NodeType::Pagination`): o que
    // não é número conta como zero, e zero esconde o widget — que é a mesma
    // degradação de uma chave ainda não semeada.
    let total = total.trim().parse::<usize>().unwrap_or(0);
    // Uma paginação de zero ou uma página é ruído, não informação — o Qt
    // esconde a barra de rolagem pelo mesmo motivo.
    if total <= 1 {
        return Space::new()
            .width(Length::Shrink)
            .height(Length::Shrink)
            .into();
    }
    // As duas tags contam de bases diferentes, e não é capricho: o
    // `pagination` numera páginas para gente ler (a primeira é a 1), o
    // `pageindicator` marca o índice de um `swipeview`, que é o
    // `currentIndex` do QML e começa em zero. Aqui dentro tudo é base 1, e o
    // `desloca` traduz nas duas pontas.
    let desloca = usize::from(dots);
    let atual = context
        .get(value_var)
        .and_then(|v| v.trim().parse::<usize>().ok())
        .map(|n| n + desloca)
        .unwrap_or(1)
        .clamp(1, total);

    let chave = value_var.to_string();
    let acao = on_change.to_string();
    let ir = move |n: usize| -> EngineMessage {
        let n = (n - desloca).to_string();
        if acao.is_empty() {
            EngineMessage::ContextPatchTyped(vec![(chave.clone(), n, Some(InputKind::Number))])
        } else {
            EngineMessage::UiInputTyped {
                action: acao.clone(),
                value: n,
                kind: InputKind::Number,
            }
        }
    };

    // Um degrau (‹ › « ») ou um número. `destaque` é a página atual; `None` em
    // `msg` deixa o botão inerte — é como as pontas se desabilitam no limite,
    // que é justamente o que o `SpinBox` **não** consegue fazer por ser builtin
    // (ver os limites conhecidos dele).
    let celula = |rotulo: String, destaque: bool, msg: Option<EngineMessage>| {
        // `ativo` é lido dentro do `.style()`, que é `move` e não pode tomar a
        // mensagem emprestada — daí o `bool` extraído antes.
        let ativo = msg.is_some();
        let mut b = button(text(rotulo).size(13))
            .padding(Padding {
                top: 5.0,
                right: 10.0,
                bottom: 5.0,
                left: 10.0,
            })
            .style(move |theme: &iced::Theme, status| {
                let p = theme.extended_palette();
                let pairado = matches!(status, button::Status::Hovered | button::Status::Pressed);
                button::Style {
                    background: if destaque {
                        Some(Background::Color(p.primary.base.color))
                    } else if pairado {
                        Some(Background::Color(p.background.weak.color))
                    } else {
                        None
                    },
                    text_color: match (destaque, ativo) {
                        (true, _) => p.primary.base.text,
                        (_, true) => p.background.base.text,
                        // Inerte: o cinza fraco, que é a única pista de que
                        // clicar ali não faz nada.
                        (_, false) => p.background.weak.color,
                    },
                    border: Border::default().rounded(5),
                    ..button::Style::default()
                }
            });
        if let Some(m) = msg {
            b = b.on_press(m);
        }
        b
    };

    // `pageindicator`: os pontinhos. Sem setas, sem reticências e sem
    // janela — um indicador de página mostra TODAS as páginas ou não indica
    // nada, e é por isso que a janela de números (a parte cara do
    // `pagination`) não entra aqui.
    if dots {
        let mut pontos = row![].spacing(6).align_y(iced::Alignment::Center);
        for n in 1..=total {
            let atual_ = n == atual;
            pontos = pontos.push(
                button(Space::new().width(8).height(8))
                    .padding(2)
                    .on_press(ir(n))
                    .style(move |theme: &iced::Theme, status| {
                        let p = theme.extended_palette();
                        let pairado =
                            matches!(status, button::Status::Hovered | button::Status::Pressed);
                        button::Style {
                            background: Some(Background::Color(if atual_ {
                                p.primary.base.color
                            } else if pairado {
                                p.background.strong.color
                            } else {
                                p.background.weak.color
                            })),
                            // Um ponto é um círculo, e um `border_radius` de
                            // metade do lado é o que faz um quadrado virar um.
                            border: Border::default().rounded(6),
                            ..button::Style::default()
                        }
                    }),
            );
        }
        return pontos.into();
    }

    let mut linha = row![].spacing(2).align_y(iced::Alignment::Center);
    if ends {
        linha = linha.push(celula("«".into(), false, (atual > 1).then(|| ir(1))));
    }
    linha = linha.push(celula(
        "‹".into(),
        false,
        (atual > 1).then(|| ir(atual - 1)),
    ));

    let janela = janela_paginas(atual, total, window);
    // As reticências só aparecem quando há mesmo algo escondido — e são texto
    // inerte, não botão: um "…" clicável não tem destino óbvio.
    if *janela.start() > 1 {
        linha = linha.push(celula("1".into(), false, Some(ir(1))));
        if *janela.start() > 2 {
            linha = linha.push(celula("…".into(), false, None));
        }
    }
    for n in janela.clone() {
        linha = linha.push(celula(
            n.to_string(),
            n == atual,
            (n != atual).then(|| ir(n)),
        ));
    }
    if *janela.end() < total {
        if *janela.end() + 1 < total {
            linha = linha.push(celula("…".into(), false, None));
        }
        linha = linha.push(celula(total.to_string(), false, Some(ir(total))));
    }

    linha = linha.push(celula(
        "›".into(),
        false,
        (atual < total).then(|| ir(atual + 1)),
    ));
    if ends {
        linha = linha.push(celula(
            "»".into(),
            false,
            (atual < total).then(|| ir(total)),
        ));
    }
    linha.into()
}

/// `rating`: N alvos numa linha, com pré-visualização no hover.
#[allow(clippy::too_many_arguments)]
fn render_rating<'a>(
    context: &'a ContextMap,
    value_var: &'a str,
    max: &'a str,
    filled: &'a str,
    empty: &'a str,
    size: f32,
    color: &'a str,
    readonly: bool,
    on_change: &'a str,
) -> Element<'a, EngineMessage> {
    // Como o `total` da paginação, `max` chega como texto para poder
    // interpolar. Preso em `[1, 20]`: um `max="0"` não desenharia nada e um
    // `max="500"` não é uma nota, é uma régua.
    let max = max.trim().parse::<usize>().unwrap_or(5).clamp(1, 20);
    let nota = context
        .get(value_var)
        .and_then(|v| v.trim().parse::<f64>().ok())
        .unwrap_or(0.0)
        .round()
        .clamp(0.0, max as f64) as usize;

    // O hover é da instância certa? A chave é global, e carrega a identidade
    // junto (`avaliacao:4`) — a mesma forma do `__timeedit`.
    let previa = (!readonly)
        .then(|| {
            context
                .get(RATING_HOVER_CONTEXT)
                .and_then(|v| v.split_once(':'))
                .filter(|(chave, _)| *chave == value_var)
                .and_then(|(_, n)| n.parse::<usize>().ok())
        })
        .flatten();
    // Enquanto o cursor está sobre uma estrela, é ELA que a linha desenha —
    // que é o ponto todo da pré-visualização.
    let ate = previa.unwrap_or(nota);

    let cor = parse_hex_color(color);
    let chave = value_var.to_string();
    let acao = on_change.to_string();

    let mut linha = row![].spacing(2).align_y(iced::Alignment::Center);
    for n in 1..=max {
        let cheia = n <= ate;
        let glifo = if cheia { filled } else { empty }.to_string();
        let mut alvo = button(text(glifo).size(size))
            .padding(Padding {
                top: 0.0,
                right: 1.0,
                bottom: 0.0,
                left: 1.0,
            })
            .style(move |theme: &iced::Theme, _status| button::Style {
                background: None,
                text_color: match (cheia, cor) {
                    (true, Some(c)) => c,
                    (true, None) => theme.extended_palette().primary.base.color,
                    (false, _) => theme.extended_palette().background.strong.color,
                },
                border: Border::default(),
                ..button::Style::default()
            });

        if readonly {
            // Sem `on_press` e sem `mouse_area`: o `Status::Disabled` nativo do
            // iced entra em vigor sozinho, e nenhuma mensagem de hover é
            // emitida por uma lista de avaliações que ninguém vai editar.
            linha = linha.push(alvo);
            continue;
        }

        // Clicar na estrela já marcada **zera** a nota: é como se tira uma
        // avaliação sem um botão "limpar" ao lado, e é o que todo site de
        // resenha faz.
        let novo = if n == nota { 0 } else { n }.to_string();
        alvo = alvo.on_press(if acao.is_empty() {
            EngineMessage::ContextPatchTyped(vec![
                (chave.clone(), novo, Some(InputKind::Number)),
                (RATING_HOVER_CONTEXT.to_string(), String::new(), None),
            ])
        } else {
            EngineMessage::UiInputTyped {
                action: acao.clone(),
                value: novo,
                kind: InputKind::Number,
            }
        });
        linha = linha.push(
            mouse_area(alvo)
                .on_enter(EngineMessage::ContextPatch(vec![(
                    RATING_HOVER_CONTEXT.to_string(),
                    format!("{chave}:{n}"),
                )]))
                .on_exit(EngineMessage::ContextPatch(vec![(
                    RATING_HOVER_CONTEXT.to_string(),
                    String::new(),
                )])),
        );
    }
    linha.into()
}

/// `maskedinput`: cru na chave, mascarado na tela.
fn render_masked_input<'a>(
    node: &'a UiNode,
    context: &'a ContextMap,
    value_var: &'a str,
    mask: &'a str,
    placeholder: &'a str,
    on_change: &'a str,
) -> Element<'a, EngineMessage> {
    let cru = context.get(value_var).cloned().unwrap_or_default();
    let exibido = aplica_mascara(&cru, mask);

    let chave = value_var.to_string();
    let acao = on_change.to_string();
    let mascara = mask.to_string();

    // A dica default é a própria máscara com os símbolos virados `_`: ela diz
    // o formato sem o app precisar repetir "000.000.000-00" em toda tela.
    let dica = if placeholder.is_empty() {
        mask.chars()
            .map(|c| if matches!(c, '#' | 'A' | '*') { '_' } else { c })
            .collect::<String>()
    } else {
        placeholder.to_string()
    };

    let id = masked_input_id(value_var);
    let anterior = exibido.clone();
    let mut campo = text_input(&dica, &exibido)
        .id(id.clone())
        .on_input(move |digitado| {
            let novo = extrai_cru(&digitado, &mascara);
            // O mesmo contrato do `TextInput`: sem `onChange` o widget grava a
            // chave sozinho; com ele, entrega o valor **cru** — nunca o mascarado,
            // que é exatamente a separação que o widget existe para manter.
            let grava = if acao.is_empty() {
                EngineMessage::ContextPatch(vec![(chave.clone(), novo)])
            } else {
                EngineMessage::UiInputChanged {
                    action: acao.clone(),
                    value: novo,
                }
            };
            // ...e, por cima, o cursor: a máscara pode ter crescido mais do que
            // o cursor do `iced` andou, e sem recolocá-lo a próxima tecla entra
            // no lugar errado.
            EngineMessage::MaskedEdit {
                id: id.clone(),
                cursor: cursor_remascarado(&anterior, &digitado, &mascara),
                inner: Box::new(grava),
            }
        });
    campo = campo.padding(8);
    // Como o `text_input` do iced é `Length::Fill` por padrão, só chamamos
    // `.width()` quando o nó declara uma — a mesma ressalva que o `TextInput`
    // já carregava (ver `PRIMITIVAS.md`).
    if node.width.is_some() {
        campo = campo.width(parse_length(&node.width));
    }
    // Dentro de um `Form`: Enter submete (e pode pular para o próximo
    // campo), como no `TextInput`.
    if !node.disabled.unwrap_or(false)
        && let (Some(scope), Some(submit_action)) = (node.form_scope(), node.form_submit_action())
    {
        let next_focus = node.form_next_focus().map(|n| form_input_id(scope, n));
        campo = campo.on_submit(EngineMessage::UiSubmit {
            action: submit_action.to_string(),
            error_action: node.form_error_action().unwrap_or_default().to_string(),
            error_prefix: form_error_prefix_of(node),
            scope: scope.to_string(),
            next_focus,
        });
    }
    // `:invalid` — pintado quando o `Form` marcou este controle.
    if node.form_invalid() && node.invalid_style().is_some() {
        let invalid_ov = node.invalid_style().cloned();
        campo = campo.style(move |theme, status| {
            use iced::widget::text_input::Status;
            let mut style = iced::widget::text_input::default(theme, status);
            if !matches!(status, Status::Disabled)
                && let Some(r) = invalid_ov.as_ref()
            {
                if let Some(bg) = r.background.as_deref().and_then(parse_hex_color) {
                    style.background = Background::Color(bg);
                }
                if let Some(bc) = r.border_color.as_deref().and_then(parse_hex_color) {
                    style.border.color = bc;
                }
                if let Some(bw) = r.border_width {
                    style.border.width = bw;
                }
                if let Some(br) = r.border_radius {
                    style.border.radius = raio_de(br, r.border_radius_corners);
                }
                if let Some(tc) = r.text_color.as_deref().and_then(parse_hex_color) {
                    style.value = tc;
                }
            }
            style
        });
    }
    campo.into()
}

/// Prefixo da chave do motor que guarda o realce de um `autocomplete` —
/// `-1` (ou ausente) = painel fechado. Derivada da chave editada, como o
/// `__cal_` do `calendar`: duas buscas na mesma tela navegam sozinhas.
const AC_PREFIX: &str = "__ac_";

/// Prefixo da chave do motor que diz se o `calendarPopup` de um `dateedit`
/// está aberto. Derivada da chave editada, como o `__cal_` — dois campos na
/// mesma tela abrem e fecham sem se ver.
const DTPOP_PREFIX: &str = "__dtpop_";

/// Os nomes que marcam o **gatilho** de um `popover`, no `slot` do filho.
fn e_ancora(node: &UiNode) -> bool {
    matches!(node.slot_name().map(str::trim), Some("anchor" | "trigger"))
}

/// Empilha um punhado de filhos num elemento só, sem embrulhar quando é um.
///
/// Não embrulhar o caso de um filho é o que deixa o painel escrito no markup
/// (`column(class = painel)`) ser ele mesmo a caixa pintada: uma `Column`
/// implícita por fora seria uma camada a mais medindo a mesma área, que é
/// exatamente o que o `AGENTS.md` dos templates manda evitar.
fn empilha<'a>(
    filhos: &[&'a UiNode],
    context: &'a ContextMap,
    editors: &'a EditorMap,
    combos: &'a ComboMap,
    assets: &'a dyn crate::asset_source::AssetSource,
    view: RenderView<'a>,
) -> Element<'a, EngineMessage> {
    match filhos {
        [] => Space::new().width(0).height(0).into(),
        [um] => render_node(um, context, editors, combos, assets, view),
        muitos => {
            let mut col = column![];
            for f in muitos {
                col = col.push(render_node(f, context, editors, combos, assets, view));
            }
            col.into()
        }
    }
}

/// `popover` / `popup` — ver [`NodeType::Popover`] e [`crate::anchored`].
#[allow(clippy::too_many_arguments)]
fn render_popover<'a>(
    node: &'a UiNode,
    context: &'a ContextMap,
    editors: &'a EditorMap,
    combos: &'a ComboMap,
    assets: &'a dyn crate::asset_source::AssetSource,
    view: RenderView<'a>,
    value_var: &'a str,
    placement: crate::anchored::Placement,
    align: crate::anchored::Align,
    offset: f32,
    largura: crate::anchored::Largura,
    dismiss: bool,
    trigger: bool,
    on_close: &'a str,
) -> Element<'a, EngineMessage> {
    use crate::anchored::{Placement, anchored};

    let visiveis: Vec<&UiNode> = node
        .children
        .iter()
        .filter(|c| c.hidden != Some(true))
        .collect();

    // A partição, em duas regras e nesta ordem:
    //  1. algum filho marcado `slot="anchor"` → é ele o gatilho, e o resto é o
    //     painel (a forma explícita, e a que sobrevive a reordenar o markup);
    //  2. ninguém marcado → num `popup` centrado não há gatilho nenhum (todos
    //     os filhos são painel); num ancorado, o PRIMEIRO é o gatilho.
    let (ancoras, painel): (Vec<&UiNode>, Vec<&UiNode>) = if visiveis.iter().any(|c| e_ancora(c)) {
        visiveis.iter().partition(|c| e_ancora(c))
    } else if placement == Placement::Center {
        (Vec::new(), visiveis.clone())
    } else {
        let (primeiro, resto) = visiveis.split_at(visiveis.len().min(1));
        (primeiro.to_vec(), resto.to_vec())
    };

    let gatilho = match ancoras.as_slice() {
        [] => Space::new().width(0).height(0).into(),
        [um] => render_node(um, context, editors, combos, assets, view),
        muitos => {
            let mut linha = row![];
            if let Some(sp) = node.spacing {
                linha = linha.spacing(sp);
            }
            for m in muitos {
                linha = linha.push(render_node(m, context, editors, combos, assets, view));
            }
            linha.into()
        }
    };
    let conteudo = empilha(&painel, context, editors, combos, assets, view);

    let aberto = crate::ctx_path::verdade(context, value_var);

    // Fechar é a mesma decisão de sempre — o contrato do `textinput`: sem
    // `onClose` o widget zera a chave; com ele, delega. O valor entregue é
    // vazio de propósito: quem fecha não escolheu nada.
    let fechar = (dismiss && !value_var.is_empty()).then(|| {
        if on_close.is_empty() {
            EngineMessage::ContextPatch(vec![(value_var.to_string(), String::new())])
        } else {
            EngineMessage::UiInputChanged {
                action: on_close.to_string(),
                value: String::new(),
            }
        }
    });

    // Abrir é do widget, como fechar — e é o que dispensa o app de escrever um
    // handler por painel. `trigger="none"` devolve a decisão a ele.
    let abrir = (trigger && !value_var.is_empty())
        .then(|| EngineMessage::ContextPatch(vec![(value_var.to_string(), "true".to_string())]));

    anchored(gatilho, conteudo, aberto)
        .placement(placement)
        .align(align)
        .offset(offset)
        .largura(largura)
        .on_dismiss(fechar)
        .on_open(abrir)
        .into()
}

/// As sugestões que um `autocomplete` mostra agora: a lista inteira recortada
/// pelo texto digitado, sem acento e sem caixa, limitada a `max_items`.
///
/// Separada do render porque as mensagens de teclado precisam do **mesmo**
/// recorte para saber quantos itens há — e recalculá-lo com outra regra dentro
/// de um `move ||` seria a forma clássica de o realce apontar para um item que
/// a tela não mostra.
fn sugestoes(
    candidatos: &[SelectOption],
    digitado: &str,
    filter: bool,
    min_chars: usize,
    max_items: usize,
) -> Vec<SelectOption> {
    if digitado.chars().count() < min_chars {
        return Vec::new();
    }
    if !filter {
        return candidatos.iter().take(max_items).cloned().collect();
    }
    let alvo = dobra(digitado);
    candidatos
        .iter()
        .filter(|o| dobra(&o.label).contains(&alvo))
        .take(max_items)
        .cloned()
        .collect()
}

/// Minúsculas e sem acento — a comparação que uma busca em pt-BR precisa para
/// "sao paulo" achar "São Paulo".
///
/// Uma tabela dos acentos que a língua usa, não uma normalização Unicode: a
/// segunda pediria uma crate inteira para o mesmo resultado nas cinco vogais
/// que importam aqui.
fn dobra(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            outro => outro,
        })
        .collect()
}

/// `autocomplete` / `completer` — ver [`NodeType::Autocomplete`].
#[allow(clippy::too_many_arguments)]
fn render_autocomplete<'a>(
    node: &'a UiNode,
    context: &'a ContextMap,
    value_var: &'a str,
    items_var: &'a str,
    placeholder: &'a str,
    min_chars: usize,
    max_items: usize,
    filter: bool,
    on_change: &'a str,
    on_select: &'a str,
) -> Element<'a, EngineMessage> {
    use crate::anchored::{Align, Largura, Placement, anchored};

    let digitado = context.get(value_var).cloned().unwrap_or_default();
    let candidatos: Vec<SelectOption> = crate::ctx_path::lista(context, items_var)
        .iter()
        .map(|item| SelectOption::from_json(item, "label", "id"))
        .collect();

    let visiveis = sugestoes(&candidatos, &digitado, filter, min_chars, max_items);

    let chave_realce = format!("{AC_PREFIX}{value_var}");
    // `-1` e "ausente" são a mesma coisa — painel fechado. Um índice que
    // sobreviveu a uma lista que encolheu é preso na faixa nova, senão a seta
    // ▼ ficaria presa apontando para o vazio.
    let realce: i64 = context
        .get(&chave_realce)
        .and_then(|v| v.trim().parse::<i64>().ok())
        .unwrap_or(-1);
    let aberto = realce >= 0 && !visiveis.is_empty();
    let realce = if aberto {
        realce.min(visiveis.len() as i64 - 1)
    } else {
        -1
    };

    // ── O que cada mensagem escreve ──────────────────────────────────────
    //
    // Sempre as MESMAS duas coisas, em proporções diferentes: a chave do app
    // (o texto ou a escolha) e a chave do motor (o realce). Quando o app não
    // pediu `onChange`/`onSelect`, um `ContextPatch` faz as duas de uma vez;
    // quando pediu, o `PatchThen` grava o realce e entrega a ação a ele.
    let entrega = |patch: Vec<(String, String)>, acao: &str, valor: String| -> EngineMessage {
        if acao.is_empty() {
            EngineMessage::ContextPatch(patch)
        } else {
            EngineMessage::PatchThen {
                patch,
                inner: Box::new(EngineMessage::UiInputChanged {
                    action: acao.to_string(),
                    value: valor,
                }),
            }
        }
    };

    let escolhe = |o: &SelectOption| -> EngineMessage {
        // Sem `onSelect`, o widget grava o RÓTULO na chave editada: é o texto
        // que a pessoa vê no campo, e o que ela esperaria ler ali depois de
        // clicar. O `id` vai para quem pediu `onSelect` — é ele que serve para
        // ligar a escolha a um registro.
        let patch = vec![
            (value_var.to_string(), o.label.clone()),
            (chave_realce.clone(), "-1".to_string()),
        ];
        entrega(patch, on_select, o.value.clone())
    };

    // ── O campo ──────────────────────────────────────────────────────────
    let candidatos_input = candidatos.clone();
    let chave = value_var.to_string();
    let chave_realce_input = chave_realce.clone();
    let acao_change = on_change.to_string();
    let mut campo = text_input(placeholder, &digitado).on_input(move |novo| {
        // O realce volta para o topo a cada tecla: a lista mudou debaixo dele,
        // e manter o índice antigo apontaria para outro item — o pior tipo de
        // bug de autocomplete, porque só aparece no Enter.
        let quantos = sugestoes(&candidatos_input, &novo, filter, min_chars, max_items).len();
        let idx = if quantos > 0 { "0" } else { "-1" };
        let patch = vec![
            (chave.clone(), novo.clone()),
            (chave_realce_input.clone(), idx.to_string()),
        ];
        if acao_change.is_empty() {
            EngineMessage::ContextPatch(patch)
        } else {
            EngineMessage::PatchThen {
                patch,
                inner: Box::new(EngineMessage::UiInputChanged {
                    action: acao_change.clone(),
                    value: novo,
                }),
            }
        }
    });
    campo = campo.padding(8);
    if node.width.is_some() {
        campo = campo.width(parse_length(&node.width));
    }

    // ── O painel ─────────────────────────────────────────────────────────
    //
    // O painel se pinta pela paleta do tema, como o `select` e o
    // `calendar`: uma primitiva não tem props por nó interno (isso é
    // capacidade de builtin, 0.89), e cravar cor aqui brigaria com o
    // `theme.json` do app.
    let mut lista = column![].width(Length::Fill);
    for (i, o) in visiveis.iter().enumerate() {
        let ativa = i as i64 == realce;
        let rotulo = text(o.label.clone()).size(13);
        let mut b = button(rotulo)
            .width(Length::Fill)
            .padding([6, 10])
            .on_press(escolhe(o));
        b = b.style(move |theme: &iced::Theme, status: button::Status| {
            let pal = theme.extended_palette();
            let realcada = ativa || matches!(status, button::Status::Hovered);
            button::Style {
                background: realcada.then_some(Background::Color(pal.primary.weak.color)),
                text_color: pal.background.base.text,
                border: Border {
                    radius: iced::border::Radius::new(4.0),
                    ..Default::default()
                },
                ..Default::default()
            }
        });
        lista = lista.push(b);
    }
    // E **sem `shadow`**, o que não é gosto — ver `TROUBLESHOOTING.md`. Nos
    // drivers Vulkan incompletos (Intel Ivy Bridge/Haswell na Mesa) o quad da
    // sombra não é apagado junto com o corpo do container: o preto a 0,35 se
    // soma quadro após quadro e a lista fica preta em segundos. Só as linhas
    // por onde o cursor passa voltam ao normal, porque o `button` realçado
    // desenha um fundo OPACO ali — e com uma opção só o efeito nem aparece, já
    // que a única linha é sempre a realçada. A elevação aqui vem do fundo mais
    // claro e da borda: opacos, e por isso imunes ao acúmulo.
    let painel = container(lista).padding(4).style(|theme: &iced::Theme| {
        let pal = theme.extended_palette();
        container::Style {
            background: Some(Background::Color(pal.background.weak.color)),
            border: Border {
                radius: iced::border::Radius::new(6.0),
                width: 1.0,
                color: pal.background.strong.color,
            },
            ..Default::default()
        }
    });

    // ── Teclado ──────────────────────────────────────────────────────────
    //
    // As três teclas só existem com o painel aberto — e é o overlay que as
    // consome, antes de o `text_input` focado vê-las. `Esc` é o `on_dismiss`
    // logo abaixo, que zera o realce como qualquer outro fechamento.
    let n = visiveis.len() as i64;
    let anda = |delta: i64| -> EngineMessage {
        // Circula: ▼ no último volta ao primeiro. Numa lista de oito
        // sugestões, chegar ao fim e continuar apertando é mais comum do que
        // parece, e travar ali não ajuda ninguém.
        let novo = (realce + delta).rem_euclid(n.max(1));
        EngineMessage::ContextPatch(vec![(chave_realce.clone(), novo.to_string())])
    };
    let aceita = visiveis.get(realce.max(0) as usize).map(escolhe);

    // Clicar no campo abre a lista, se houver o que mostrar — é o que faz
    // `min_chars="0"` querer dizer "abre a lista inteira ao focar". Com o
    // default (1 caractere), clicar num campo vazio não abre nada, que é o
    // comportamento esperado: não há o que sugerir ainda.
    let abre_ao_focar = (!visiveis.is_empty() && !aberto)
        .then(|| EngineMessage::ContextPatch(vec![(chave_realce.clone(), "0".to_string())]));

    anchored(campo, painel, aberto)
        .on_open(abre_ao_focar)
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(2.0)
        .largura(Largura::Ancora)
        .on_dismiss(Some(EngineMessage::ContextPatch(vec![(
            chave_realce.clone(),
            "-1".to_string(),
        )])))
        .on_keys(
            aberto.then(|| anda(-1)),
            aberto.then(|| anda(1)),
            aceita.filter(|_| aberto),
        )
        .into()
}

// ─────────────────────────────────────────────────────────────────────────────
// Onda 6 — a grade, e a família que sai dela
//
// A medição bidimensional mora em `crate::grid`; o que está aqui é o que cada
// widget FAZ com ela: ordenar, selecionar, recuar, arrastar uma alça.
// ─────────────────────────────────────────────────────────────────────────────

/// A chave do motor que guarda o arrasto de coluna em curso:
/// `"chave_larguras|indice|x_inicial|largura_inicial"`.
///
/// Global, e legitimamente: só uma alça do app inteiro está sob o cursor por
/// vez — a mesma família do `__timeedit` e do `__cal_hover`. A identidade da
/// instância viaja no valor.
/// O piso e o teto de uma coluna arrastada à mão. O piso não é estética: uma
/// coluna de largura zero some da tela **junto com a alça dela**.
pub(crate) const LARGURA_MINIMA_COLUNA: f32 = 48.0;
pub(crate) const LARGURA_MAXIMA_COLUNA: f32 = 1200.0;

/// Altura da alça de arrasto entre duas colunas, em pixels. Declarada, não
/// medida — ver o comentário em `celulas_cabecalho`.
const ALTURA_ALCA: f32 = 20.0;

/// Uma coluna de `tableview`, como o app a declarou.
#[derive(Debug, Clone)]
struct Coluna {
    /// A chave lida de cada linha.
    campo: String,
    /// O que aparece no cabeçalho.
    rotulo: String,
    /// A trilha desta coluna (medida, fixa ou flexível).
    trilha: crate::grid::Trilha,
    /// `left` (default), `center` ou `right` — o alinhamento do texto na
    /// célula. `right` é o que uma coluna de número quer.
    align: iced::alignment::Horizontal,
}

impl Coluna {
    /// Lê uma coluna de um objeto `{key, label, width, align}` do array de
    /// `columns`. Uma string solta é a chave e o rótulo ao mesmo tempo.
    fn from_json(v: &serde_json::Value) -> Self {
        let texto = |x: Option<&serde_json::Value>| -> Option<String> {
            x.map(|v| match v {
                serde_json::Value::String(s) => s.clone(),
                outro => outro.to_string(),
            })
        };
        match v {
            serde_json::Value::Object(o) => {
                let campo = texto(o.get("key"))
                    .or_else(|| texto(o.get("id")))
                    .unwrap_or_default();
                let rotulo = texto(o.get("label")).unwrap_or_else(|| campo.clone());
                let trilha = texto(o.get("width"))
                    .map(|w| crate::grid::Trilha::parse_uma(&w))
                    .unwrap_or(crate::grid::Trilha::Auto);
                let align = match texto(o.get("align"))
                    .unwrap_or_default()
                    .trim()
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "right" | "end" => iced::alignment::Horizontal::Right,
                    "center" => iced::alignment::Horizontal::Center,
                    _ => iced::alignment::Horizontal::Left,
                };
                Self {
                    campo,
                    rotulo,
                    trilha,
                    align,
                }
            }
            outro => {
                let s = match outro {
                    serde_json::Value::String(s) => s.clone(),
                    x => x.to_string(),
                };
                Self {
                    campo: s.clone(),
                    rotulo: s,
                    trilha: crate::grid::Trilha::Auto,
                    align: iced::alignment::Horizontal::Left,
                }
            }
        }
    }
}

/// A ordenação corrente, lida de `sort_var`: `"nome asc"` / `"nome desc"`.
///
/// Uma chave só para as duas metades, e não duas, porque coluna e direção nunca
/// mudam separadamente: clicar num cabeçalho decide as duas ao mesmo tempo.
#[derive(Debug, Clone, Default)]
struct Ordem {
    campo: String,
    desc: bool,
}

impl Ordem {
    fn parse(bruto: Option<&String>) -> Self {
        let Some(t) = bruto.map(|s| s.trim()).filter(|s| !s.is_empty()) else {
            return Self::default();
        };
        let (campo, dir) = t.split_once(char::is_whitespace).unwrap_or((t, "asc"));
        Self {
            campo: campo.to_string(),
            desc: {
                let d = dir.trim().to_ascii_lowercase();
                d == "desc" || d == "decrescente" || d == "-"
            },
        }
    }

    fn serializa(&self) -> String {
        format!("{} {}", self.campo, if self.desc { "desc" } else { "asc" })
    }

    /// O que um clique nesta coluna produz: a primeira vez ordena crescente, a
    /// segunda inverte. Clicar noutra coluna sempre recomeça crescente — que é
    /// o que todo gerenciador de arquivos faz, e o que evita a surpresa de uma
    /// coluna nova já nascer invertida.
    fn ao_clicar(&self, campo: &str) -> Self {
        Self {
            campo: campo.to_string(),
            desc: self.campo == campo && !self.desc,
        }
    }
}

/// O valor de uma linha numa coluna, já como texto.
fn celula_texto(linha: &serde_json::Value, campo: &str) -> String {
    match linha.get(campo) {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Null) | None => String::new(),
        Some(outro) => outro.to_string(),
    }
}

/// A identidade de uma linha: o `id` dela, ou o valor da primeira coluna, ou o
/// índice — nessa ordem.
///
/// A cascata existe porque a seleção precisa de uma chave estável e o app nem
/// sempre tem um `id` a dar: uma tabela de leitura montada de um CSV não tem.
fn identidade_linha(linha: &serde_json::Value, colunas: &[Coluna], i: usize) -> String {
    let id = celula_texto(linha, "id");
    if !id.is_empty() {
        return id;
    }
    match colunas.first() {
        Some(c) => {
            let v = celula_texto(linha, &c.campo);
            if v.is_empty() { i.to_string() } else { v }
        }
        None => i.to_string(),
    }
}

/// Ordena as linhas pela chave de `sort` (`"coluna asc|desc"`), como o
/// `tableview` ordena — para o eval, que avalia as células de um
/// `tablecolumn` já na ordem em que o widget vai desenhá-las.
pub(crate) fn ordena_tabela(linhas: &mut [serde_json::Value], ordem: Option<&str>) {
    let ordem = Ordem::parse(ordem.map(str::to_string).as_ref());
    if !ordem.campo.is_empty() {
        ordena(linhas, &ordem.campo, ordem.desc);
    }
}

/// Ordena as linhas por uma coluna.
///
/// **Numérica quando os dois lados parseiam como número**, textual (sem caixa e
/// sem acento, via [`dobra`]) quando não. Sem isso, uma coluna de contagem
/// coloca `"10"` antes de `"9"` — o bug de tabela mais clássico que existe.
fn ordena(linhas: &mut [serde_json::Value], campo: &str, desc: bool) {
    linhas.sort_by(|a, b| {
        let (x, y) = (celula_texto(a, campo), celula_texto(b, campo));
        let cmp = match (x.trim().parse::<f64>(), y.trim().parse::<f64>()) {
            (Ok(nx), Ok(ny)) => nx.partial_cmp(&ny).unwrap_or(std::cmp::Ordering::Equal),
            _ => dobra(&x).cmp(&dobra(&y)),
        };
        if desc { cmp.reverse() } else { cmp }
    });
}

/// As colunas de um `tableview`: do array JSON na chave, ou — quando o
/// atributo não nomeia chave nenhuma — da própria especificação de trilhas.
fn colunas_de(context: &ContextMap, spec: &str) -> Vec<Coluna> {
    if let Some(serde_json::Value::Array(arr)) = context.container(spec).map(|v| &**v) {
        return arr.iter().map(Coluna::from_json).collect();
    }
    // Sem chave, `columns="140 fill 80"` ainda descreve a grade — só que sem
    // rótulos. É a saída de quem monta o cabeçalho à mão com `tableheader`.
    crate::grid::Trilha::parse_faixas(spec)
        .into_iter()
        .enumerate()
        .map(|(i, trilha)| Coluna {
            campo: i.to_string(),
            rotulo: String::new(),
            trilha,
            align: iced::alignment::Horizontal::Left,
        })
        .collect()
}

/// Aplica as larguras arrastadas por cima das declaradas.
///
/// A chave de `widths` guarda o MESMO formato de `columns` (`"160 fill 90"`),
/// e é isso que permite ao app semeá-la com a configuração salva de um usuário
/// sem conhecer nenhuma estrutura interna do widget.
fn aplica_larguras(colunas: &mut [Coluna], context: &ContextMap, widths_var: &str) {
    if widths_var.is_empty() {
        return;
    }
    let Some(bruto) = context.get(widths_var).filter(|s| !s.trim().is_empty()) else {
        return;
    };
    for (c, t) in colunas
        .iter_mut()
        .zip(crate::grid::Trilha::parse_faixas(bruto))
    {
        c.trilha = t;
    }
}

/// A largura corrente de uma coluna, para o arrasto ter de onde partir.
///
/// Uma trilha flexível não tem número, e o arrasto precisa de um: aí ele parte
/// de um valor plausível (160) e a primeira alça já a converte em fixa. É a
/// simplificação honesta — o alternativo seria devolver a largura MEDIDA, que
/// só o `layout()` conhece e que este lado não vê.
fn largura_corrente(trilha: crate::grid::Trilha) -> f32 {
    match trilha {
        crate::grid::Trilha::Fixa(w) => w,
        _ => 160.0,
    }
}

/// O cabeçalho: uma célula por coluna, clicável quando há `sort_var`, com uma
/// alça de arrasto entre colunas quando há `widths_var`.
#[allow(clippy::too_many_arguments)]
fn celulas_cabecalho(
    colunas: &[Coluna],
    ordem: &Ordem,
    sort_var: &str,
    widths_var: &str,
    on_sort: &str,
) -> Vec<Element<'static, EngineMessage>> {
    colunas
        .iter()
        .enumerate()
        .map(|(i, col)| {
            let marca = if ordem.campo == col.campo {
                if ordem.desc { " ▾" } else { " ▴" }
            } else {
                ""
            };
            let rotulo = text(format!("{}{marca}", col.rotulo))
                .size(12)
                .width(Length::Fill)
                .align_x(col.align);

            let ordenavel = !sort_var.is_empty() && !col.campo.is_empty();
            let mut celula: Element<'static, EngineMessage> = if ordenavel {
                let nova = ordem.ao_clicar(&col.campo);
                let msg = if on_sort.is_empty() {
                    EngineMessage::ContextPatch(vec![(sort_var.to_string(), nova.serializa())])
                } else {
                    EngineMessage::UiInputChanged {
                        action: on_sort.to_string(),
                        value: nova.serializa(),
                    }
                };
                button(rotulo)
                    .width(Length::Fill)
                    .padding([5, 6])
                    .on_press(msg)
                    .style(
                        |theme: &iced::Theme, status: button::Status| button::Style {
                            background: matches!(status, button::Status::Hovered).then(|| {
                                Background::Color(theme.extended_palette().background.weak.color)
                            }),
                            text_color: theme.extended_palette().background.base.text,
                            border: Border::default().rounded(3),
                            ..Default::default()
                        },
                    )
                    .into()
            } else {
                container(rotulo).padding([5, 6]).into()
            };

            // A alça: uma faixa fina no fim da célula que começa o arrasto. Ela
            // é irmã do rótulo dentro de uma `Row`, não um nó por cima — um
            // overlay aqui roubaria o clique de ordenar.
            if !widths_var.is_empty() {
                // **Altura fixa, nunca `Fill`.** Uma tabela mora dentro de um
                // `scrollable`, e um scrollable oferece altura INFINITA aos
                // filhos: um `Length::Fill` aqui fazia a linha do cabeçalho
                // medir infinito e empurrar o corpo inteiro para fora da tela —
                // a tabela aparecia vazia, sem erro nenhum. É a mesma armadilha
                // do `Length::Fill` no wrap de background que o `PRIMITIVAS.md`
                // registra, do outro lado do eixo.
                let alca = mouse_area(
                    container(Space::new().width(1).height(ALTURA_ALCA))
                        .width(7)
                        .height(ALTURA_ALCA)
                        .align_x(iced::alignment::Horizontal::Center)
                        .style(|theme: &iced::Theme| container::Style {
                            background: Some(Background::Color(
                                theme.extended_palette().background.strong.color,
                            )),
                            ..Default::default()
                        }),
                )
                .interaction(iced::mouse::Interaction::ResizingHorizontally)
                .on_press(EngineMessage::GripStart(crate::grip::Arrasto {
                    chave: widths_var.to_string(),
                    chave_y: None,
                    chave_modo: None,
                    indice: i,
                    eixo: crate::grip::Eixo::X,
                    origem: None,
                    origem_y: None,
                    valor0: largura_corrente(col.trilha),
                    valor0_y: 0.0,
                    alvo: crate::grip::Alvo::Trilha {
                        min: LARGURA_MINIMA_COLUNA,
                        max: LARGURA_MAXIMA_COLUNA,
                    },
                }));
                celula = row![celula, alca].align_y(iced::Alignment::Center).into();
            }
            celula
        })
        .collect()
}

/// As linhas do corpo de um `tableview` que vão ser montadas. Com `row_height` e uma `height`
/// própria, só as visíveis e a margem; sem um dos dois, todas.
struct FatiaDaTabela {
    /// `0` = altura medida.
    altura_linha: f32,
    antes: usize,
    quantas: usize,
    depois: usize,
}

impl FatiaDaTabela {
    fn nova(node: &UiNode, view: RenderView<'_>, total: usize, row_height: f32) -> Self {
        let altura_linha = if row_height.is_finite() {
            row_height.max(0.0)
        } else {
            0.0
        };
        let area = match parse_length(&node.height) {
            Length::Shrink => 0.0,
            Length::Fixed(h) => h.min(view.altura_janela),
            _ => view.altura_janela,
        };
        // A tabela é o próprio `scrollable`: a rolagem dela é guardada pelo nó dela.
        let rolado = view.scroll.get(&node.node_id).copied().unwrap_or(0.0);
        let (antes, quantas) =
            janela_visivel(total, altura_linha, rolado, area, MARGEM_VIRTUAL).unwrap_or((0, total));
        Self {
            altura_linha,
            antes,
            quantas,
            depois: total - antes - quantas,
        }
    }

    /// As linhas da fatia, com o índice que têm na tabela inteira.
    fn de<'l>(
        &self,
        linhas: &'l [serde_json::Value],
    ) -> impl Iterator<Item = (usize, &'l serde_json::Value)> + use<'l> {
        linhas
            .iter()
            .enumerate()
            .skip(self.antes)
            .take(self.quantas)
    }

    fn na_grade<'a>(
        &self,
        grade: crate::grid::Grid<'a, EngineMessage>,
    ) -> crate::grid::Grid<'a, EngineMessage> {
        if self.altura_linha > 0.0 {
            grade.linhas_de(self.altura_linha, self.antes, self.depois)
        } else {
            grade
        }
    }
}

/// O `scrollable` de um `tableview` com `height`.
fn rolagem_da_tabela<'a>(
    grade: Element<'a, EngineMessage>,
    node: &UiNode,
    altura: Length,
    fatia: &FatiaDaTabela,
) -> Element<'a, EngineMessage> {
    // `.spacing(0)` não é enfeite: sem um `spacing` declarado, a barra de
    // rolagem do `iced` **flutua sobre** o conteúdo em vez de reservar espaço —
    // e o que ela cobre numa tabela é justamente a última coluna. Declarar o
    // vão (mesmo zero) faz o `scrollable` medir o filho contra a largura
    // descontada, e a coluna da direita volta a caber.
    let mut s = scrollable(grade)
        .spacing(0)
        .height(altura)
        .width(Length::Fill);
    // Como no `Scrollable`: só avisa a rolagem quem precisa dela para montar.
    if fatia.altura_linha > 0.0 {
        let key = node.node_id;
        s = s.on_scroll(move |vp| EngineMessage::Scrolled {
            key,
            offset: vp.absolute_offset().y,
        });
    }
    crate::smooth_scroll::smooth_scroll(s).into()
}

/// `tableview` / `tableheader` — ver [`NodeType::TableView`].
#[allow(clippy::too_many_arguments)]
fn render_tableview<'a>(
    node: &'a UiNode,
    context: &'a ContextMap,
    items_var: &'a str,
    columns_var: &'a str,
    value_var: &'a str,
    multi: bool,
    sort_var: &'a str,
    widths_var: &'a str,
    header_only: bool,
    row_height: f32,
    on_select: &'a str,
    on_sort: &'a str,
    view: RenderView<'a>,
) -> Element<'a, EngineMessage> {
    let mut colunas = colunas_de(context, columns_var);
    aplica_larguras(&mut colunas, context, widths_var);
    if colunas.is_empty() {
        return Space::new().into();
    }
    let ordem = Ordem::parse(context.get(sort_var));

    let mut celulas: Vec<Element<'a, EngineMessage>> =
        celulas_cabecalho(&colunas, &ordem, sort_var, widths_var, on_sort);

    // O corpo. A tabela e o cabeçalho são a MESMA grade — é o que garante que a
    // coluna do rótulo e a da célula tenham a mesma largura sem ninguém
    // combinar nada. Um cabeçalho numa grade e um corpo noutra sairiam
    // desalinhados no primeiro texto longo.
    let mut linhas: std::borrow::Cow<[serde_json::Value]> = if header_only {
        Vec::new().into()
    } else {
        crate::ctx_path::lista(context, items_var).into()
    };
    if !ordem.campo.is_empty() {
        ordena(linhas.to_mut(), &ordem.campo, ordem.desc);
    }

    let fatia = FatiaDaTabela::nova(node, view, linhas.len(), row_height);
    let selecao = context.get(value_var).cloned().unwrap_or_default();
    for (i, linha) in fatia.de(&linhas) {
        let id = identidade_linha(linha, &colunas, i);
        let marcada = if multi {
            selecao
                .split([',', ';', ' '])
                .map(str::trim)
                .any(|t| !t.is_empty() && t == id)
        } else {
            selecao == id
        };
        let msg = (!value_var.is_empty()).then(|| {
            let novo = if multi {
                crate::builtins::list_view::alterna_no_conjunto(&selecao, &id)
            } else {
                id.clone()
            };
            if on_select.is_empty() {
                EngineMessage::ContextPatch(vec![(value_var.to_string(), novo)])
            } else {
                EngineMessage::UiInputChanged {
                    action: on_select.to_string(),
                    value: novo,
                }
            }
        });
        for col in &colunas {
            let mut conteudo = text(celula_texto(linha, &col.campo))
                .size(13)
                .width(Length::Fill)
                .align_x(col.align);
            // Com altura declarada, a célula enche a linha e o texto fica no meio dela.
            if row_height > 0.0 {
                conteudo = conteudo
                    .height(Length::Fill)
                    .align_y(iced::alignment::Vertical::Center);
            }
            let celula: Element<'a, EngineMessage> = match &msg {
                // A linha inteira é clicável, célula a célula: um botão por
                // célula é o que mantém o realce alinhado à grade sem um
                // segundo nó por linha por cima dela.
                Some(m) => button(conteudo)
                    .width(Length::Fill)
                    .padding([6, 6])
                    .on_press(m.clone())
                    .style(move |theme: &iced::Theme, status: button::Status| {
                        let pal = theme.extended_palette();
                        let realce = marcada || matches!(status, button::Status::Hovered);
                        button::Style {
                            background: realce.then_some(Background::Color(if marcada {
                                pal.primary.weak.color
                            } else {
                                pal.background.weak.color
                            })),
                            text_color: pal.background.base.text,
                            border: Border::default(),
                            ..Default::default()
                        }
                    })
                    .into(),
                None => container(conteudo).padding([6, 6]).into(),
            };
            celulas.push(celula);
        }
    }

    let trilhas: Vec<crate::grid::Trilha> = colunas.iter().map(|c| c.trilha).collect();
    let grade = fatia.na_grade(crate::grid::grid(celulas, trilhas).spacing(0.0, 0.0).width(
        if node.width.is_some() {
            parse_length(&node.width)
        } else {
            Length::Fill
        },
    ));

    // `height` num `tableview` é a altura da JANELA de rolagem, não a da
    // grade: uma tabela de mil linhas dentro de um nó de 320px é o caso comum,
    // e é o `scrollable` que a torna usável.
    let altura = parse_length(&node.height);
    if header_only || altura == Length::Shrink {
        return grade.into();
    }
    rolagem_da_tabela(grade.into(), node, altura, &fatia)
}

/// As chaves de um `tableview` decorado, juntas para a assinatura de
/// [`render_tabela_decorada`] não passar de uma dúzia de argumentos.
struct TabelaChaves<'a> {
    items_var: &'a str,
    columns_var: &'a str,
    value_var: &'a str,
    multi: bool,
    sort_var: &'a str,
    widths_var: &'a str,
    header_only: bool,
    on_select: &'a str,
    on_sort: &'a str,
    row_key: &'a str,
    row_height: f32,
}

/// A [`crate::grid::Faixa`] de uma classe resolvida: `background`, o
/// `background` do `:hover`, `border-radius` e — `border-color` com
/// `border-width` (default 1) — o fio sob a linha.
fn faixa_de(
    regra: &crate::stylesheet::StyleRule,
    hover: Option<&crate::stylesheet::StyleRule>,
) -> crate::grid::Faixa {
    let cor = |c: &Option<String>| c.as_deref().and_then(parse_hex_color);
    crate::grid::Faixa {
        fundo: cor(&regra.background),
        hover: hover.and_then(|h| cor(&h.background)),
        raio: regra.border_radius.unwrap_or(0.0),
        fio: cor(&regra.border_color).map(|c| (c, regra.border_width.unwrap_or(1.0))),
    }
}

/// O texto de uma célula sem corpo (ou de um rótulo do cabeçalho) com a cor,
/// o tamanho e o negrito da classe da faixa.
fn texto_de_faixa<'a>(
    conteudo: String,
    regra: Option<&crate::stylesheet::StyleRule>,
    tamanho: f32,
    align: iced::alignment::Horizontal,
) -> iced::widget::Text<'a> {
    let mut t = text(conteudo)
        .size(regra.and_then(|r| r.size).unwrap_or(tamanho))
        .width(Length::Fill)
        .align_x(align);
    if let Some(r) = regra {
        let italico = matches!(r.font_style.as_deref(), Some("italic" | "oblique"));
        if let Some(f) = fonte_completa(
            r.font.as_deref(),
            r.bold == Some(true),
            r.font_weight,
            italico,
        ) {
            t = t.font(f);
        }
        if let Some(c) = r.color.as_deref().and_then(parse_hex_color) {
            t = t.color(c);
        }
    }
    t
}

/// O padding de cada célula de uma faixa: em cima e embaixo o da classe; à
/// esquerda o dela só na primeira coluna, à direita só na última — entre duas
/// colunas quem separa é o `spacing`. É o que faz o `padding: 13 18` de uma
/// linha valer para a linha, não para cada célula.
fn padding_da_celula(base: Padding, coluna: usize, total: usize) -> Padding {
    Padding {
        top: base.top,
        bottom: base.bottom,
        left: if coluna == 0 { base.left } else { 0.0 },
        right: if coluna + 1 == total { base.right } else { 0.0 },
    }
}

/// `tableview` com `tablecolumn`s e/ou `header_class`/`row_class`.
///
/// O mesmo widget de sempre — a mesma grade, a mesma ordenação, as mesmas
/// alças —, com três diferenças: as células de uma coluna com corpo são os nós
/// que o eval já avaliou por linha (ver `eval::expand_table`); cada linha é
/// pintada de ponta a ponta pela grade ([`crate::grid::Faixa`]) e é ela, não
/// um botão por célula, que recebe o clique de seleção; e o cabeçalho fica
/// preso no topo enquanto o corpo rola.
#[allow(clippy::too_many_arguments)]
fn render_tabela_decorada<'a>(
    node: &'a UiNode,
    context: &'a ContextMap,
    editors: &'a EditorMap,
    combos: &'a ComboMap,
    assets: &'a dyn crate::asset_source::AssetSource,
    view: RenderView<'a>,
    k: TabelaChaves<'a>,
    look: Option<&'a crate::parser::TableLook>,
) -> Element<'a, EngineMessage> {
    let cabecas: Vec<&UiNode> = node
        .children
        .iter()
        .take_while(|c| matches!(c.kind, NodeType::TableColumn { .. }))
        .collect();
    let corpo_avaliado = &node.children[cabecas.len()..];
    let mut colunas: Vec<Coluna> = if cabecas.is_empty() {
        colunas_de(context, k.columns_var)
    } else {
        cabecas
            .iter()
            .map(|c| {
                let NodeType::TableColumn {
                    key, label, align, ..
                } = &c.kind
                else {
                    unreachable!("take_while acima só deixa passar TableColumn")
                };
                Coluna {
                    campo: key.clone(),
                    rotulo: if label.is_empty() {
                        key.clone()
                    } else {
                        label.clone()
                    },
                    trilha: c
                        .width
                        .as_deref()
                        .filter(|w| !w.trim().is_empty())
                        .map(crate::grid::Trilha::parse_uma)
                        .unwrap_or(crate::grid::Trilha::Auto),
                    align: match align.trim().to_ascii_lowercase().as_str() {
                        "right" | "end" => iced::alignment::Horizontal::Right,
                        "center" => iced::alignment::Horizontal::Center,
                        _ => iced::alignment::Horizontal::Left,
                    },
                }
            })
            .collect()
    };
    aplica_larguras(&mut colunas, context, k.widths_var);
    if colunas.is_empty() {
        return Space::new().into();
    }
    let n = colunas.len();
    // O campo que cada cabeçalho ordena: o `sort_key` da coluna, ou o `key`.
    let chaves_ordem: Vec<&str> = (0..n)
        .map(|i| match cabecas.get(i).map(|c| &c.kind) {
            Some(NodeType::TableColumn { sort_key, .. }) if !sort_key.is_empty() => {
                sort_key.as_str()
            }
            _ => colunas[i].campo.as_str(),
        })
        .collect();
    let ordem = Ordem::parse(context.get(k.sort_var));

    let cab = look.map(|l| &l.header);
    let lin = look.map(|l| &l.row);
    let pad_cab = cab
        .and_then(|r| r.padding.clone())
        .map(|p| parse_padding(&Some(p)))
        .unwrap_or(Padding::from([5, 6]));
    let pad_lin = lin
        .and_then(|r| r.padding.clone())
        .map(|p| parse_padding(&Some(p)))
        .unwrap_or(Padding::from([6, 6]));
    let vao = lin.and_then(|r| r.spacing).unwrap_or(0.0);

    // ── O cabeçalho: os rótulos, ordenáveis, com as alças ──────────────────
    let mut celulas: Vec<Element<'a, EngineMessage>> = Vec::new();
    for (i, col) in colunas.iter().enumerate() {
        // `!chave.is_empty()`: uma coluna sem `key` (a de ações) casaria com a
        // ordem vazia e ganharia a seta sem ordenar nada.
        let chave = chaves_ordem[i];
        let marca = if !chave.is_empty() && ordem.campo == chave {
            if ordem.desc { " ▾" } else { " ▴" }
        } else {
            ""
        };
        let rotulo = texto_de_faixa(format!("{}{marca}", col.rotulo), cab, 12.0, col.align);
        let pad = padding_da_celula(pad_cab, i, n);
        let ordenavel = !k.sort_var.is_empty() && !chave.is_empty();
        let mut celula: Element<'a, EngineMessage> = if ordenavel {
            let nova = ordem.ao_clicar(chave);
            let msg = if k.on_sort.is_empty() {
                EngineMessage::ContextPatch(vec![(k.sort_var.to_string(), nova.serializa())])
            } else {
                EngineMessage::UiInputChanged {
                    action: k.on_sort.to_string(),
                    value: nova.serializa(),
                }
            };
            button(rotulo)
                .width(Length::Fill)
                .padding(pad)
                .on_press(msg)
                .style(
                    |_theme: &iced::Theme, _status: button::Status| button::Style {
                        // A faixa é da grade: o botão só existe para o clique.
                        background: None,
                        border: Border::default(),
                        ..Default::default()
                    },
                )
                .into()
        } else {
            container(rotulo).width(Length::Fill).padding(pad).into()
        };
        if !k.widths_var.is_empty() {
            let alca = mouse_area(
                container(Space::new().width(1).height(ALTURA_ALCA))
                    .width(7)
                    .height(ALTURA_ALCA)
                    .align_x(iced::alignment::Horizontal::Center)
                    .style(|theme: &iced::Theme| container::Style {
                        background: Some(Background::Color(
                            theme.extended_palette().background.strong.color,
                        )),
                        ..Default::default()
                    }),
            )
            .interaction(iced::mouse::Interaction::ResizingHorizontally)
            .on_press(EngineMessage::GripStart(crate::grip::Arrasto {
                chave: k.widths_var.to_string(),
                chave_y: None,
                chave_modo: None,
                indice: i,
                eixo: crate::grip::Eixo::X,
                origem: None,
                origem_y: None,
                valor0: largura_corrente(col.trilha),
                valor0_y: 0.0,
                alvo: crate::grip::Alvo::Trilha {
                    min: LARGURA_MINIMA_COLUNA,
                    max: LARGURA_MAXIMA_COLUNA,
                },
            }));
            celula = row![celula, alca].align_y(iced::Alignment::Center).into();
        }
        celulas.push(celula);
    }

    // ── O corpo ────────────────────────────────────────────────────────────
    let mut linhas: std::borrow::Cow<[serde_json::Value]> = if k.header_only {
        Vec::new().into()
    } else {
        crate::ctx_path::lista(context, k.items_var).into()
    };
    // A MESMA ordenação que o eval aplicou às células avaliadas — é o que
    // casa a linha `i` daqui com o `i`-ésimo bloco de `corpo_avaliado`.
    if !ordem.campo.is_empty() {
        ordena(linhas.to_mut(), &ordem.campo, ordem.desc);
    }

    let faixa_cab = cab.map(|r| faixa_de(r, None)).unwrap_or_default();
    let faixa_lin = lin
        .map(|r| faixa_de(r, look.map(|l| &l.row_hover)))
        .unwrap_or_default();
    let mut faixas = vec![faixa_cab];
    let mut cliques: Vec<Option<EngineMessage>> = vec![None];

    let fatia = FatiaDaTabela::nova(node, view, linhas.len(), k.row_height);
    let selecao = context.get(k.value_var).cloned().unwrap_or_default();
    for (i, linha) in fatia.de(&linhas) {
        let id = if k.row_key.is_empty() {
            identidade_linha(linha, &colunas, i)
        } else {
            celula_texto(linha, k.row_key)
        };
        let marcada = !k.value_var.is_empty()
            && if k.multi {
                selecao
                    .split([',', ';', ' '])
                    .map(str::trim)
                    .any(|t| !t.is_empty() && t == id)
            } else {
                selecao == id
            };
        cliques.push(
            (!k.value_var.is_empty() || !k.on_select.is_empty()).then(|| {
                let novo = if k.multi {
                    crate::builtins::list_view::alterna_no_conjunto(&selecao, &id)
                } else {
                    id.clone()
                };
                if k.on_select.is_empty() {
                    EngineMessage::ContextPatch(vec![(k.value_var.to_string(), novo)])
                } else {
                    EngineMessage::UiInputChanged {
                        action: k.on_select.to_string(),
                        value: novo,
                    }
                }
            }),
        );
        faixas.push(if marcada {
            // A linha escolhida fica com o fundo do `:hover` da classe, aceso;
            // sem um, um azul translúcido que lê em tema claro e escuro.
            crate::grid::Faixa {
                fundo: faixa_lin
                    .hover
                    .or(Some(Color::from_rgba(0.18, 0.51, 0.97, 0.22))),
                ..faixa_lin
            }
        } else {
            faixa_lin
        });

        let avaliadas = corpo_avaliado.get(i * n..(i + 1) * n);
        for (c, col) in colunas.iter().enumerate() {
            let pad = padding_da_celula(pad_lin, c, n);
            let conteudo: Element<'a, EngineMessage> = match avaliadas.map(|a| &a[c]) {
                Some(no) if !no.children.is_empty() => {
                    let filhos: Vec<Element<'a, EngineMessage>> = no
                        .children
                        .iter()
                        .filter(|f| f.hidden != Some(true))
                        .map(|f| render_node(f, context, editors, combos, assets, view))
                        .collect();
                    let linha_de_nos =
                        iced::widget::Row::with_children(filhos).align_y(iced::Alignment::Center);
                    // `align` vale para o corpo também: à esquerda a fileira
                    // ocupa a célula (um filho `fill` estica); centrada ou à
                    // direita ela encolhe e o container a empurra.
                    if col.align == iced::alignment::Horizontal::Left {
                        linha_de_nos.width(Length::Fill).into()
                    } else {
                        container(linha_de_nos)
                            .width(Length::Fill)
                            .align_x(col.align)
                            .into()
                    }
                }
                _ => texto_de_faixa(celula_texto(linha, &col.campo), lin, 13.0, col.align).into(),
            };
            celulas.push(container(conteudo).width(Length::Fill).padding(pad).into());
        }
    }

    // Sem linha nenhuma: o que o eval deixou depois das cabeças (os filhos
    // que não são coluna) aparece sob o cabeçalho, de ponta a ponta.
    let vazio: Vec<Element<'a, EngineMessage>> = if linhas.is_empty() && !k.header_only {
        corpo_avaliado
            .iter()
            .filter(|f| f.hidden != Some(true))
            .map(|f| render_node(f, context, editors, combos, assets, view))
            .collect()
    } else {
        Vec::new()
    };

    let trilhas: Vec<crate::grid::Trilha> = colunas.iter().map(|c| c.trilha).collect();
    let altura = parse_length(&node.height);
    let rola = !k.header_only && altura != Length::Shrink;
    let grade = crate::grid::grid(celulas, trilhas)
        .spacing(vao, 0.0)
        .align_y(iced::Alignment::Center)
        .faixas(faixas)
        .cliques(cliques)
        .primeira_fixa(rola)
        .width(if node.width.is_some() {
            parse_length(&node.width)
        } else {
            Length::Fill
        });
    let grade = fatia.na_grade(grade);
    let grade: Element<'a, EngineMessage> = if vazio.is_empty() {
        grade.into()
    } else {
        iced::widget::Column::with_children(std::iter::once(grade.into()).chain(vazio))
            .width(Length::Fill)
            .into()
    };
    if !rola {
        return grade;
    }
    rolagem_da_tabela(grade, node, altura, &fatia)
}

/// Um nó de árvore já achatado para desenho: o caminho, o rótulo, a
/// profundidade e se tem filhos.
struct NoPlano {
    caminho: String,
    rotulo: String,
    nivel: usize,
    tem_filhos: bool,
    aberto: bool,
}

/// Achata a árvore JSON na ordem em que ela aparece na tela, descendo só nos
/// nós **abertos**.
///
/// Recursão sobre a coleção, e o conjunto de abertos é uma string — as duas
/// coisas que o §3 achava que exigiam estado por instância. O conjunto é
/// nomeado (`"raiz,raiz/src"`), e o `contains` que o destrancou saiu na 0.84.
fn achata_arvore(
    itens: &[serde_json::Value],
    prefixo: &str,
    nivel: usize,
    abertos: &str,
    out: &mut Vec<NoPlano>,
) {
    for item in itens {
        let id = celula_texto(item, "id");
        let rotulo = {
            let l = celula_texto(item, "label");
            if l.is_empty() { id.clone() } else { l }
        };
        if id.is_empty() && rotulo.is_empty() {
            continue;
        }
        let caminho = if prefixo.is_empty() {
            id.clone()
        } else {
            format!("{prefixo}/{id}")
        };
        let filhos: &[serde_json::Value] = item
            .get("items")
            .or_else(|| item.get("children"))
            .or_else(|| item.get("filhos"))
            .and_then(|v| v.as_array())
            .map(|a| a.as_slice())
            .unwrap_or(&[]);
        let aberto = abertos
            .split([',', ';', ' '])
            .map(str::trim)
            .any(|t| !t.is_empty() && t == caminho);
        out.push(NoPlano {
            caminho: caminho.clone(),
            rotulo,
            nivel,
            tem_filhos: !filhos.is_empty(),
            aberto,
        });
        if aberto {
            achata_arvore(filhos, &caminho, nivel + 1, abertos, out);
        }
    }
}

/// `treeview` — ver [`NodeType::TreeView`].
fn render_treeview<'a>(
    node: &'a UiNode,
    context: &'a ContextMap,
    items_var: &'a str,
    value_var: &'a str,
    open_var: &'a str,
    indent: f32,
    on_select: &'a str,
) -> Element<'a, EngineMessage> {
    let raiz = crate::ctx_path::lista(context, items_var);
    let abertos = context.get(open_var).cloned().unwrap_or_default();
    let escolhido = context.get(value_var).cloned().unwrap_or_default();

    let mut planos = Vec::new();
    achata_arvore(raiz, "", 0, &abertos, &mut planos);

    let mut col = column![].width(Length::Fill);
    for no in &planos {
        // O triângulo é um botão SEPARADO do rótulo, e tem de ser: abrir um nó
        // e escolhê-lo são duas ações diferentes, e um clique só não pode
        // significar as duas. É a divisão que todo explorador de arquivos faz.
        let marca: Element<'a, EngineMessage> = if no.tem_filhos {
            let novo = crate::builtins::list_view::alterna_no_conjunto(&abertos, &no.caminho);
            button(text(if no.aberto { "▾" } else { "▸" }).size(11))
                .padding([2, 4])
                .on_press(EngineMessage::ContextPatch(vec![(
                    open_var.to_string(),
                    novo,
                )]))
                .style(|theme: &iced::Theme, _s| button::Style {
                    background: None,
                    text_color: theme.extended_palette().background.strong.text,
                    border: Border::default(),
                    ..Default::default()
                })
                .into()
        } else {
            Space::new().width(19).into()
        };

        let marcado = escolhido == no.caminho;
        let msg = if on_select.is_empty() {
            EngineMessage::ContextPatch(vec![(value_var.to_string(), no.caminho.clone())])
        } else {
            EngineMessage::UiInputChanged {
                action: on_select.to_string(),
                value: no.caminho.clone(),
            }
        };
        let rotulo = button(text(no.rotulo.clone()).size(13).width(Length::Fill))
            .width(Length::Fill)
            .padding([4, 6])
            .on_press(msg)
            .style(move |theme: &iced::Theme, status: button::Status| {
                let pal = theme.extended_palette();
                let realce = marcado || matches!(status, button::Status::Hovered);
                button::Style {
                    background: realce.then_some(Background::Color(if marcado {
                        pal.primary.weak.color
                    } else {
                        pal.background.weak.color
                    })),
                    text_color: pal.background.base.text,
                    border: Border::default().rounded(4),
                    ..Default::default()
                }
            });

        col = col.push(
            row![Space::new().width(indent * no.nivel as f32), marca, rotulo]
                .align_y(iced::Alignment::Center)
                .spacing(2),
        );
    }

    let altura = parse_length(&node.height);
    if altura == Length::Shrink {
        col.into()
    } else {
        crate::smooth_scroll::smooth_scroll(scrollable(col).height(altura).width(Length::Fill))
            .into()
    }
}

/// `columnview` — ver [`NodeType::ColumnView`].
fn render_columnview<'a>(
    node: &'a UiNode,
    context: &'a ContextMap,
    items_var: &'a str,
    value_var: &'a str,
    column_width: f32,
    on_select: &'a str,
) -> Element<'a, EngineMessage> {
    let raiz = crate::ctx_path::lista(context, items_var);
    let caminho = context.get(value_var).cloned().unwrap_or_default();
    let trilho: Vec<&str> = caminho.split('/').filter(|s| !s.is_empty()).collect();

    // Um nível por coluna: a raiz, mais um por segmento do caminho que tenha
    // filhos. É o Finder — e é quase de graça depois da árvore, porque a
    // identidade continua sendo o caminho.
    let mut niveis: Vec<(&[serde_json::Value], String)> = vec![(raiz, String::new())];
    for (i, seg) in trilho.iter().enumerate() {
        let Some((itens, prefixo)) = niveis.last() else {
            break;
        };
        let Some(no) = itens.iter().find(|n| celula_texto(n, "id") == **seg) else {
            break;
        };
        let filhos = no
            .get("items")
            .or_else(|| no.get("children"))
            .and_then(|v| v.as_array())
            .map_or(&[][..], Vec::as_slice);
        if filhos.is_empty() {
            break;
        }
        let novo_prefixo = if prefixo.is_empty() {
            (*seg).to_string()
        } else {
            format!("{prefixo}/{seg}")
        };
        let _ = i;
        niveis.push((filhos, novo_prefixo));
    }

    let mut linha = row![].spacing(1);
    for (itens, prefixo) in &niveis {
        let mut col = column![].width(Length::Fixed(column_width)).spacing(1);
        for item in *itens {
            let id = celula_texto(item, "id");
            let rotulo = {
                let l = celula_texto(item, "label");
                if l.is_empty() { id.clone() } else { l }
            };
            let cheio = if prefixo.is_empty() {
                id.clone()
            } else {
                format!("{prefixo}/{id}")
            };
            // Marcado quando este nó está NO caminho — não só quando é a ponta
            // dele: é o que mantém acesa a trilha inteira até a folha, que é
            // metade do que uma navegação Miller comunica.
            let no_caminho = caminho == cheio || caminho.starts_with(&format!("{cheio}/"));
            let tem_filhos = item
                .get("items")
                .or_else(|| item.get("children"))
                .and_then(|v| v.as_array())
                .is_some_and(|a| !a.is_empty());
            let msg = if on_select.is_empty() {
                EngineMessage::ContextPatch(vec![(value_var.to_string(), cheio.clone())])
            } else {
                EngineMessage::UiInputChanged {
                    action: on_select.to_string(),
                    value: cheio.clone(),
                }
            };
            col = col.push(
                button(
                    row![
                        text(rotulo).size(13).width(Length::Fill),
                        text(if tem_filhos { "›" } else { " " }).size(12),
                    ]
                    .align_y(iced::Alignment::Center)
                    .spacing(4),
                )
                .width(Length::Fill)
                .padding([5, 8])
                .on_press(msg)
                .style(move |theme: &iced::Theme, status: button::Status| {
                    let pal = theme.extended_palette();
                    let realce = no_caminho || matches!(status, button::Status::Hovered);
                    button::Style {
                        background: realce.then_some(Background::Color(if no_caminho {
                            pal.primary.weak.color
                        } else {
                            pal.background.weak.color
                        })),
                        text_color: pal.background.base.text,
                        border: Border::default().rounded(4),
                        ..Default::default()
                    }
                }),
            );
        }
        let altura = parse_length(&node.height);
        linha = linha.push(
            container(crate::smooth_scroll::smooth_scroll(scrollable(col).height(
                if altura == Length::Shrink {
                    Length::Fixed(220.0)
                } else {
                    altura
                },
            )))
            .style(|theme: &iced::Theme| container::Style {
                border: Border {
                    color: theme.extended_palette().background.strong.color,
                    width: 1.0,
                    radius: 0.0.into(),
                },
                ..Default::default()
            }),
        );
    }
    linha.into()
}

/// `canvas` (Onda 13): monta a lista de formas a partir dos filhos já
/// avaliados e entrega a um [`crate::shapes::ProgramaFormas`].
///
/// Os filhos-forma (`circle`, `path`, …) são [`NodeType::Shape`]; um
/// `text` continua um [`NodeType::Text`] normal (interpolação, `size` da
/// classe) e é lido aqui como forma de texto, pela posição em `x=`/`y=`. O
/// traço/preenchimento sai dos campos de `Look` que o `fill=`/`stroke=` (ou uma
/// classe `.gss`) já preencheram.
fn render_canvas<'a>(node: &UiNode) -> Element<'a, EngineMessage> {
    use crate::shapes::{Forma, FormaKind, ProgramaFormas};

    let cor = |s: Option<&str>| s.and_then(parse_hex_color);
    let mut formas: Vec<Forma> = Vec::new();

    for filho in &node.children {
        if filho.hidden == Some(true) {
            continue;
        }
        match &filho.kind {
            NodeType::Shape { kind, geo } => formas.push(Forma {
                kind: *kind,
                geo: geo.iter().cloned().collect(),
                texto: String::new(),
                fill: cor(filho.background.as_deref()),
                stroke: cor(filho.border_color()),
                stroke_width: filho.border_width.unwrap_or(1.0).max(0.0),
                text_size: 13.0,
            }),
            NodeType::Text {
                content,
                size,
                color,
                ..
            } => {
                let mut geo = std::collections::HashMap::new();
                geo.insert("x".to_string(), filho.pin_x().unwrap_or("0").to_string());
                geo.insert("y".to_string(), filho.pin_y().unwrap_or("0").to_string());
                formas.push(Forma {
                    kind: FormaKind::Text,
                    geo,
                    texto: content.clone(),
                    fill: cor(color.as_deref()).or_else(|| cor(filho.background.as_deref())),
                    stroke: None,
                    stroke_width: 1.0,
                    text_size: size.unwrap_or(13.0),
                });
            }
            _ => {}
        }
    }

    let dim = |v: &Option<String>, padrao: f32| {
        if v.is_some() {
            parse_length(v)
        } else {
            Length::Fixed(padrao)
        }
    };
    iced::widget::canvas::Canvas::new(ProgramaFormas { formas })
        .width(dim(&node.width, 300.0))
        .height(dim(&node.height, 200.0))
        .into()
}

/// `U+2060` (WORD JOINER): invisível, sem largura e sem ponto de quebra de linha.
const JUNTA_PALAVRA: char = '\u{2060}';

/// Se o trecho `proximo` precisa do [`JUNTA_PALAVRA`] na frente.
///
/// O `cosmic-text` 0.15 (o motor de texto do iced) tem um atalho em
/// `ShapeWord::build`: uma "palavra" só de ASCII é moldada **de uma vez, com a fonte
/// do primeiro caractere**, ignorando a troca de estilo no meio. As palavras são
/// unidades de quebra de linha (UAX #14), então `<b>Ana</b>!`, `<b>Ana</b>(x)` e
/// `<i>it</i>ab` saem inteiros em negrito/itálico — e o mesmo vale para ` !` e ` ...`,
/// que não podem abrir uma linha e por isso ficam presos à palavra de antes. Uma
/// palavra com um caractere não-ASCII cai no caminho completo, que respeita a troca
/// por grafema. O caractere invisível na fronteira basta, e como o `U+2060` não cria
/// ponto de quebra, o texto quebra exatamente onde quebraria sem ele.
///
/// Só quando a **fonte** muda (cor e sublinhado são por glifo e saem certos), e só
/// onde não há uma quebra legítima: com um espaço de cada lado, o `U+2060` proibiria
/// uma quebra que deve existir.
pub(crate) fn precisa_juntar(
    anterior: &str,
    fonte_anterior: Option<Font>,
    proximo: &str,
    fonte_proximo: Option<Font>,
) -> bool {
    if fonte_anterior == fonte_proximo {
        return false;
    }
    let (Some(a), Some(b)) = (anterior.chars().last(), proximo.chars().next()) else {
        return false;
    };
    if !a.is_whitespace() && !b.is_whitespace() {
        return true;
    }
    // Pontuação que não pode abrir uma linha: grudada à palavra mesmo depois de
    // espaço (LB13 do UAX #14), então o atalho a atinge do mesmo jeito. O espaço
    // que a separa da palavra pode estar no fim do trecho anterior OU no começo
    // deste — por isso o primeiro caractere que não é espaço.
    proximo
        .chars()
        .find(|c| !c.is_whitespace())
        .is_some_and(|c| {
            matches!(
                c,
                '!' | '?' | ',' | '.' | ':' | ';' | ')' | ']' | '}' | '%' | '»' | '”' | '’' | '…'
            )
        })
}

/// A mensagem de um clique num `<a>`: `href` abre no navegador do SO (a mesma
/// ação built-in `open:` do `on_click`), `navigate` troca de tela, `on_click` é
/// uma ação do app. Mais de um destino: vale o primeiro, nessa ordem.
fn link_message(l: &crate::parser::SpanLink) -> EngineMessage {
    if let Some(href) = l.href.as_ref().filter(|h| !h.trim().is_empty()) {
        return EngineMessage::UiClick(format!("open:{}", href.trim()));
    }
    if let Some(destino) = l.navigate.as_ref().filter(|n| !n.trim().is_empty()) {
        return EngineMessage::Navigate(destino.clone());
    }
    EngineMessage::UiClick(l.on_click.clone().unwrap_or_default())
}

/// Como um parágrafo de [`NodeType::Prose`] se veste, por cima do estilo de cada trecho.
#[derive(Clone, Copy)]
struct EstiloParagrafo {
    size: Option<f32>,
    cor: Option<Color>,
    negrito: bool,
    italico: bool,
    align: Option<iced::alignment::Horizontal>,
}

/// Um parágrafo: os trechos (`TextSpan`) num `rich_text`, e — se algum é link — o
/// embrulho que dá a ele foco de teclado (Tab, Enter, Espaço; ver `crate::link_focus`).
fn paragrafo<'a>(
    spans: &'a [crate::parser::TextSpan],
    e: EstiloParagrafo,
) -> Element<'a, EngineMessage> {
    use iced::widget::{rich_text, span};
    // Os índices (em `spans`) dos trechos que são link, na ordem do texto: é a ordem
    // do foco de teclado.
    let indices_link: Vec<usize> = spans
        .iter()
        .enumerate()
        .filter(|(_, s)| s.link.is_some())
        .map(|(i, _)| i)
        .collect();
    // Monta o parágrafo; `destaque` = ordinal do link em foco de teclado.
    let montar = |destaque: Option<usize>| -> Element<'a, EngineMessage> {
        let mut anterior: Option<(&str, Font)> = None;
        let itens: Vec<iced::widget::text::Span<'a, usize, Font>> = spans
            .iter()
            .enumerate()
            .map(|(i, sp)| {
                let mut f = crate::fonts::default_font();
                if sp.code {
                    f = crate::fonts::mono_font();
                }
                if sp.bold || e.negrito {
                    f.weight = iced::font::Weight::Bold;
                }
                if sp.italic || e.italico {
                    f.style = iced::font::Style::Italic;
                }
                // Ver `precisa_juntar`: um caractere invisível na fronteira de estilo
                // tira a palavra do atalho ASCII do `cosmic-text`.
                let junta = anterior.is_some_and(|(ant, fant)| {
                    precisa_juntar(ant, Some(fant), &sp.content, Some(f))
                });
                anterior = Some((sp.content.as_str(), f));
                let texto: std::borrow::Cow<'a, str> = if junta {
                    format!("{JUNTA_PALAVRA}{}", sp.content).into()
                } else {
                    sp.content.as_str().into()
                };
                let mut s = span(texto).font(f);
                if let Some(sz) = e.size {
                    s = s.size(sz);
                }
                // Link: azul, e sublinhado só sob o cursor (o `rich_text` do iced
                // sublinha o link em hover e troca o cursor do mouse). Cor explícita
                // no trecho vence; depois a do parágrafo.
                let propria = sp.color.as_deref().and_then(parse_hex_color);
                let col = propria.or(if sp.link.is_some() {
                    Some(Color::from_rgb8(0x89, 0xB4, 0xFA))
                } else {
                    e.cor
                });
                if let Some(c) = col {
                    s = s.color(c);
                }
                if sp.underline {
                    s = s.underline(true);
                }
                if sp.strike {
                    s = s.strikethrough(true);
                }
                if sp.link.is_some() {
                    s = s.link(i);
                }
                // O link em foco de teclado: fundo, borda e sublinhado.
                if destaque.is_some_and(|d| indices_link.get(d) == Some(&i)) {
                    s = s
                        .background(Color::from_rgba8(0x89, 0xB4, 0xFA, 0.28))
                        .border(Border {
                            radius: 3.0.into(),
                            ..Default::default()
                        })
                        .underline(true);
                }
                s
            })
            .collect();
        let mut t = rich_text(itens).on_link_click(move |i: usize| {
            match spans.get(i).and_then(|s| s.link.as_ref()) {
                Some(l) => link_message(l),
                None => EngineMessage::UiClick(String::new()),
            }
        });
        if let Some(sz) = e.size {
            t = t.size(sz);
        }
        if let Some(align) = e.align {
            t = t.align_x(align);
        }
        // Um parágrafo ocupa a largura que houver (e quebra nela); sem isso ele se
        // ajusta ao conteúdo e uma linha longa vaza em vez de quebrar.
        t.width(Length::Fill).into()
    };
    // Sem link não há o que focar: o parágrafo é o `rich_text` direto.
    if indices_link.is_empty() {
        return montar(None);
    }
    crate::link_focus::FocusLinks::new(
        montar(None),
        (0..indices_link.len()).map(|k| montar(Some(k))).collect(),
        indices_link
            .iter()
            .filter_map(|&i| spans[i].link.as_ref().map(link_message))
            .collect(),
    )
    .into()
}

/// O `prose`: uma coluna de blocos.
fn render_prose<'a>(
    node: &'a UiNode,
    blocos: &'a [crate::prose::Bloco],
    size: Option<f32>,
    color: Option<&str>,
    assets: &'a dyn crate::asset_source::AssetSource,
) -> Element<'a, EngineMessage> {
    use crate::prose::Bloco;
    let tam = size.unwrap_or(16.0);
    let base = EstiloParagrafo {
        size,
        cor: color.and_then(parse_hex_color),
        negrito: false,
        italico: false,
        align: parse_text_align(node.text_align()),
    };
    let mut itens: Vec<Element<'a, EngineMessage>> = Vec::new();
    for b in blocos {
        let el: Element<'a, EngineMessage> = match b {
            Bloco::Paragrafo(s) => paragrafo(s, base),
            Bloco::Titulo { nivel, spans } => {
                let escala = match nivel {
                    1 => 2.0,
                    2 => 1.6,
                    3 => 1.35,
                    4 => 1.2,
                    _ => 1.05,
                };
                paragrafo(
                    spans,
                    EstiloParagrafo {
                        size: Some(tam * escala),
                        negrito: true,
                        ..base
                    },
                )
            }
            Bloco::Citacao {
                paragrafos,
                autoria,
            } => {
                let barra = container(Space::new())
                    .width(3)
                    .height(Length::Fill)
                    .style(|_| container::Style {
                        background: Some(Background::Color(Color::from_rgba(0.5, 0.5, 0.5, 0.6))),
                        ..Default::default()
                    });
                let mut corpo = column![].spacing(6).width(Length::Fill);
                for p in paragrafos {
                    corpo = corpo.push(paragrafo(
                        p,
                        EstiloParagrafo {
                            italico: true,
                            ..base
                        },
                    ));
                }
                if !autoria.is_empty() {
                    corpo = corpo.push(paragrafo(
                        autoria,
                        EstiloParagrafo {
                            size: Some(tam * 0.85),
                            cor: Some(crate::markdown::LEGENDA),
                            ..base
                        },
                    ));
                }
                row![barra, corpo].spacing(10).height(Length::Shrink).into()
            }
            Bloco::Lista {
                ordenada,
                itens: li,
            } => {
                let mut c = column![].spacing(4).width(Length::Fill);
                for (n, item) in li.iter().enumerate() {
                    let marcador = if *ordenada {
                        format!("{}.", n + 1)
                    } else {
                        "•".to_string()
                    };
                    c = c.push(
                        row![text(marcador).size(tam), paragrafo(item, base)]
                            .spacing(8)
                            .width(Length::Fill),
                    );
                }
                c.into()
            }
            Bloco::Figura { src, alt, legenda } => {
                let leg = (!legenda.is_empty()).then(|| {
                    paragrafo(
                        legenda,
                        EstiloParagrafo {
                            size: Some(tam * 0.85),
                            cor: Some(crate::markdown::LEGENDA),
                            italico: true,
                            ..base
                        },
                    )
                });
                crate::markdown::figura(crate::markdown::imagem(src, alt, tam, assets), leg)
            }
            Bloco::Codigo(c) => crate::markdown::bloco_codigo(c.clone(), tam),
            Bloco::Regua => crate::markdown::regua(),
            Bloco::Markdown(m) => crate::markdown::view(m, tam, assets),
            Bloco::Erro(e) => text(e.as_str())
                .size(tam * 0.9)
                .color(Color::from_rgb(0.95, 0.45, 0.5))
                .into(),
        };
        itens.push(el);
    }
    let largura = if node.width.is_some() {
        parse_length(&node.width)
    } else {
        Length::Fill
    };
    crate::overflow::clip(
        column(itens)
            .spacing(node.spacing.unwrap_or(10.0))
            .width(largura)
            .height(parse_length(&node.height)),
    )
    .into()
}

/// Largura e altura de um `space` dentro de uma `row` (`em_linha`) ou `column`:
/// flexível no eixo do pai, `Shrink` no transversal; o declarado vence.
fn comprimentos_do_espacador(
    largura: &Option<String>,
    altura: &Option<String>,
    em_linha: bool,
) -> (Length, Length) {
    let declarado =
        |v: &Option<String>, padrao: Length| v.as_ref().map(|_| parse_length(v)).unwrap_or(padrao);
    if em_linha {
        (
            declarado(largura, Length::Fill),
            declarado(altura, Length::Shrink),
        )
    } else {
        (
            declarado(largura, Length::Shrink),
            declarado(altura, Length::Fill),
        )
    }
}

/// Um filho de `row`/`column`: o `space` pelado é flexível só no eixo do pai.
///
/// Fora daqui o `space` sem tamanho é `Fill` nos dois eixos (ver o arm de
/// `NodeType::Space`). Dentro de uma `row`, porém, o `Fill` VERTICAL do filho
/// sobe para a própria linha (`Row::push` faz `enclose`): a linha vira
/// `Height::Fill`, divide o espaço com os irmãos `Fill` da coluna e deixa um
/// vazio enorme no meio da tela. Por isso o eixo transversal fica `Shrink`;
/// só o que o markup declara (`width`/`height`) vence.
fn filho_do_pai<'a>(
    child: &'a UiNode,
    em_linha: bool,
    context: &'a ContextMap,
    editors: &'a EditorMap,
    combos: &'a ComboMap,
    assets: &'a dyn crate::asset_source::AssetSource,
    view: RenderView<'a>,
) -> Element<'a, EngineMessage> {
    if matches!(child.kind, NodeType::Space) {
        let (largura, altura) = comprimentos_do_espacador(&child.width, &child.height, em_linha);
        return Space::new().width(largura).height(altura).into();
    }
    render_node(child, context, editors, combos, assets, view)
}

/// A cor do laço e do destino quando o markup não dá uma.
const COR_DO_GESTO: Color = Color::from_rgb8(0x2F, 0x81, 0xF7);

/// O conteúdo de um invólucro que não muda o tamanho de quem embrulha; com mais
/// de um filho, empilhados.
fn um_filho<'a>(
    node: &'a UiNode,
    context: &'a ContextMap,
    editors: &'a EditorMap,
    combos: &'a ComboMap,
    assets: &'a dyn crate::asset_source::AssetSource,
    view: RenderView<'a>,
) -> Element<'a, EngineMessage> {
    let mut filhos: Vec<_> = node
        .children
        .iter()
        .filter(|c| c.hidden != Some(true))
        .map(|c| render_node(c, context, editors, combos, assets, view))
        .collect();
    match filhos.len() {
        1 => filhos.remove(0),
        _ => iced::widget::Column::with_children(filhos).into(),
    }
}

pub fn render_node<'a>(
    node: &'a UiNode,
    context: &'a ContextMap,
    editors: &'a EditorMap,
    combos: &'a ComboMap,
    assets: &'a dyn crate::asset_source::AssetSource,
    view: RenderView<'a>,
) -> Element<'a, EngineMessage> {
    // `hidden: true` (`display: none`) — sai do layout por completo. Os
    // contêineres Row/Column/Form já filtram filhos ocultos (sem `spacing`
    // fantasma); este retorno cobre os demais caminhos (raiz, filho único de
    // Container/Scrollable/MouseArea) com um `Space` de tamanho zero.
    if node.hidden == Some(true) {
        return Space::new()
            .width(Length::Shrink)
            .height(Length::Shrink)
            .into();
    }
    // O fundo sólido que já está pintado por baixo deste nó (o do ancestral
    // pintado mais próximo) — e, para os filhos, o deste nó se ele pinta um.
    let fundo_pai = fundo_atual();
    // Só os contêineres de layout põem os filhos SOBRE o próprio fundo. Um
    // `stack` empilha camadas umas sobre as outras, e `popover`, gaveta, menu &
    // cia. desenham numa camada por cima de outra coisa: ali o fundo de baixo
    // não é o do pai, e omitir um fundo "igual" deixaria o painel transparente.
    let filhos_sobre_o_fundo = matches!(
        node.kind,
        NodeType::Column | NodeType::Row | NodeType::Container | NodeType::Scrollable { .. }
    );
    let _fundo = GuardaFundo::entra(if filhos_sobre_o_fundo {
        fundo_solido(node).or(fundo_pai)
    } else {
        None
    });
    let mut element: Element<'a, EngineMessage> = match &node.kind {
        NodeType::Text {
            content,
            size,
            bold,
            color,
        } => {
            let mut t = text(content.as_str());
            if let Some(s) = size {
                // Tamanho zero (de um dado, ou de uma animação) derruba o `cosmic-text`.
                t = t.size(s.max(0.1));
            }
            // `bold` muda o peso da família do `font` (ou da padrão do app).
            if let Some(f) = fonte_de(node, *bold) {
                t = t.font(f);
            }
            if let Some(lh) = altura_linha(node.line_height()) {
                t = t.line_height(lh);
            }
            if let Some(c_str) = color
                && let Some(col) = parse_hex_color(c_str)
            {
                t = t.color(col);
            }
            if let Some(align) = parse_text_align(node.text_align()) {
                t = t.align_x(align);
            }
            // Recortado na própria caixa: um título mais largo que a coluna não
            // pinta por cima do botão vizinho. Ver `crate::overflow`.
            crate::overflow::clip(
                t.width(parse_length(&node.width))
                    .height(parse_length(&node.height)),
            )
            .into()
        }
        NodeType::Markdown { content, size } => crate::overflow::clip(
            container(crate::markdown::view(
                content.as_str(),
                size.unwrap_or(16.0),
                assets,
            ))
            .width(parse_length(&node.width))
            .height(parse_length(&node.height)),
        )
        .into(),
        NodeType::Prose {
            blocos,
            size,
            color,
            ..
        } => render_prose(node, blocos, *size, color.as_deref(), assets),
        NodeType::Button {
            text: btn_text,
            on_click,
            navigate_to,
            navigate_back,
            color,
            button_type,
        } => {
            // `button` filhos (Fase 1, item 1 do plano de convergência de
            // templates): quando o nó tem filhos visíveis, eles viram o
            // conteúdo do botão — `text="…"` continua funcionando como
            // atalho só quando não há nenhum. Um filho só usa o próprio
            // elemento direto (mesma ideia do `Container`, que também não
            // embrulha um filho único); mais de um vira um `Row` implícito
            // (o caso comum é ícone + rótulo lado a lado — era exatamente o
            // hack que forçava usar `row(on_press)` em vez de `button`
            // de verdade), respeitando `spacing`/`align-y` do próprio nó.
            let visible_children: Vec<&UiNode> = node
                .children
                .iter()
                .filter(|c| c.hidden != Some(true))
                .collect();
            let content: Element<'a, EngineMessage> = if visible_children.is_empty() {
                let mut t = text(btn_text.as_str());
                // `bold: true` no `.gss` muda só o peso da família escolhida.
                if let Some(f) = fonte_de(node, node.text_bold() == Some(true)) {
                    t = t.font(f);
                }
                if let Some(sz) = node.text_size() {
                    t = t.size(sz);
                }
                // `textAlign` aligns the label inside the button. For a full-width
                // button the label must fill the button's width to actually move,
                // so `center`/`end` get `width: fill` on the text.
                if let Some(align) = parse_text_align(node.text_align()) {
                    t = t.align_x(align);
                    if !matches!(align, iced::alignment::Horizontal::Left) {
                        t = t.width(Length::Fill);
                    }
                }
                t.into()
            } else if visible_children.len() == 1 {
                render_node(visible_children[0], context, editors, combos, assets, view)
            } else {
                let mut r = row![];
                if let Some(align_val) = parse_alignment(node.align_y()) {
                    r = r.align_y(align_val);
                }
                if let Some(sp) = node.spacing {
                    r = r.spacing(sp);
                }
                for child in visible_children {
                    r = r.push(render_node(child, context, editors, combos, assets, view));
                }
                r.into()
            };
            // `clip`: o rótulo que não cabe é cortado na borda do botão, não vaza.
            let mut btn = button(content).clip(true);
            // Um botão `disabled` não recebe handler algum: sem `on_press`, o
            // próprio iced já reporta `button::Status::Disabled` na closure de
            // estilo abaixo — não há necessidade de rastrear isso à parte.
            let is_disabled = node.disabled.unwrap_or(false);
            // A mesma mensagem que o `on_press` leva: o `FocusButton` a publica em Enter/Espaço.
            let mut msg_clique: Option<EngineMessage> = None;
            if !is_disabled {
                // `type="submit"`/`"reset"` inside a `Form` wins over the
                // generic on_click: the click fires the enclosing form instead
                // of a named action (the form scope is hydrated onto the button
                // in `eval.rs`). A `type=` button outside any form falls
                // through to on_click.
                let form_action = match button_type {
                    Some(crate::parser::ButtonType::Submit) => {
                        node.form_scope().map(|scope| EngineMessage::UiSubmit {
                            action: node.form_submit_action().unwrap_or_default().to_string(),
                            error_action: node.form_error_action().unwrap_or_default().to_string(),
                            error_prefix: form_error_prefix_of(node),
                            scope: scope.to_string(),
                            next_focus: None,
                        })
                    }
                    Some(crate::parser::ButtonType::Reset) => {
                        node.form_scope().map(|scope| EngineMessage::UiFormReset {
                            reset_action: on_click.clone().unwrap_or_default(),
                            error_prefix: form_error_prefix_of(node),
                            scope: scope.to_string(),
                        })
                    }
                    None => None,
                };
                if let Some(msg) = form_action {
                    msg_clique = Some(msg.clone());
                    btn = btn.on_press(msg);
                } else if *navigate_back {
                    // Navigation takes priority over the generic on_click.
                    msg_clique = Some(EngineMessage::NavigateBack);
                    btn = btn.on_press(EngineMessage::NavigateBack);
                } else if let Some(destination) = navigate_to {
                    msg_clique = Some(EngineMessage::Navigate(destination.clone()));
                    btn = btn.on_press(EngineMessage::Navigate(destination.clone()));
                } else if let Some(action) = on_click {
                    msg_clique = Some(EngineMessage::UiClick(action.clone()));
                    btn = btn.on_press(EngineMessage::UiClick(action.clone()));
                }
            }

            // `transition` no `.gss`: sem ela o botão é o de sempre; com ela, ganha o
            // embrulho que guarda a animação e pede quadros (ver `crate::transition`).
            let transicao = node.transition().and_then(crate::transition::parse);
            let slot = crate::transition::novo_slot();
            // `gradient` no botão: pinta o fundo no lugar da cor sólida. Sem
            // `color`, a base é transparente — só o gradiente aparece.
            let btn_gradient = node.gradient().and_then(parse_gradient);
            let btn_color = color
                .as_deref()
                .and_then(parse_hex_color)
                .or_else(|| btn_gradient.is_some().then_some(Color::TRANSPARENT));
            if let Some(col) = btn_color {
                let pintura = PinturaBotao::de(node, col, btn_gradient, None);
                // `transition` do `.gss`: o estilo calculado abaixo passa por uma
                // animação cujo estado mora na árvore (ver `crate::transition`).
                let transicao_estilo = transicao;
                let slot_estilo = slot.clone();
                btn = btn.style(move |_theme, status| {
                    let estilo = pintura.estilo(status);
                    match (transicao_estilo, slot_estilo.borrow().clone()) {
                        (Some(tr), Some(anim)) => {
                            anim.borrow_mut()
                                .estilo(estilo, &tr, iced::time::Instant::now())
                        }
                        _ => estilo,
                    }
                });
            } else if node.border_radius.is_some() {
                // Sem `color`, o botão é o primário do tema — e antes ignorava
                // o `border_radius`. Agora o raio (único ou por canto) vale
                // aqui também, com as cores do tema intactas: é o que deixa um
                // botão colado na borda de um `inputgroup` arredondar só por fora.
                let raio = raio_de(
                    node.border_radius.unwrap_or(0.0),
                    node.border_radius_corners(),
                );
                btn = btn.style(move |theme: &iced::Theme, status| {
                    let base = iced::widget::button::primary(theme, status);
                    iced::widget::button::Style {
                        border: Border {
                            radius: raio,
                            ..base.border
                        },
                        ..base
                    }
                });
            }

            let mut btn = btn
                .width(parse_length(&node.width))
                .height(parse_length(&node.height));
            // Mesma história do `TextInput` logo abaixo: o padding default do
            // `button` do iced é `DEFAULT_PADDING` (5px), não zero. Chamar
            // `.padding()` incondicionalmente colapsava para `Padding::ZERO`
            // todo botão que não declarasse um — o fundo colado nos glifos, que
            // lê como texto selecionado em vez de botão. Só sobrescreve quando
            // o markup pede.
            if node.padding.is_some() {
                btn = btn.padding(parse_padding(&node.padding));
            }
            // Botão de largura `Shrink` não encolhe abaixo do rótulo: sem isso,
            // numa linha apertada o iced entrega aos últimos botões só o que
            // sobrou e o texto vaza. Ver `crate::overflow`.
            let el: Element<'a, EngineMessage> =
                if matches!(parse_length(&node.width), Length::Shrink) {
                    crate::overflow::no_shrink(btn).into()
                } else {
                    btn.into()
                };
            let el = if transicao.is_some() {
                crate::transition::Transicionado::new(el, slot).into()
            } else {
                el
            };
            // Foco de teclado: Tab chega ao botão, Enter/Espaço o acionam (ver
            // `crate::focus_button`). Sem mensagem (desabilitado, ou sem ação) fica de fora.
            if msg_clique.is_some() {
                crate::focus_button::FocusButton::new(el, msg_clique).into()
            } else {
                el
            }
        }
        NodeType::TextInput {
            placeholder,
            value_var,
            on_change,
            secure,
            autofocus,
            menu_class,
            ..
        } => {
            // Por caminho: dentro de um `each`, `value_var` é o campo do item
            // (`lista.3.nome`), que não existe como chave plana.
            let lido = crate::ctx_path::get(context, value_var);
            let current_value: &str = lido.as_deref().unwrap_or("");
            // Sem `disabled`, sem handler: o próprio iced reporta o
            // `Status::Disabled` (não editável, cursor não pisca) sem o motor
            // precisar rastrear isso à parte — mesmo truque do botão.
            let is_disabled = node.disabled.unwrap_or(false);
            // O id estável do widget: o do `Form` quando ligado a um (para o
            // Tab/Enter-para-o-próximo continuarem chegando aqui), senão um
            // sintético derivado da chave. O menu de contexto o carrega de
            // volta na mensagem, para o "Selecionar tudo" de um campo `secure`
            // ter em que operar.
            let field_id: String = match (node.form_control(), node.form_scope()) {
                (Some(control), Some(scope)) => form_input_id(scope, control),
                _ => synthetic_input_id(value_var),
            };

            let inner: Element<'a, EngineMessage> =
                if *secure {
                    // ── Senha: fica no `text_input` do iced (é o único com render
                    //    mascarado). Menu de contexto reduzido — ver `InputFlavor`.
                    let mut input = text_input(placeholder.as_str(), current_value)
                        .secure(true)
                        .id(field_id.clone());
                    if !is_disabled {
                        let action_clone = on_change.clone();
                        let chave = value_var.clone();
                        input =
                            input.on_input(move |val| grava_ou_delega(&action_clone, &chave, val));
                    }
                    if !is_disabled
                        && let (Some(scope), Some(submit_action)) =
                            (node.form_scope(), node.form_submit_action())
                    {
                        let next_focus = node
                            .form_next_focus()
                            .map(|next| form_input_id(scope, next));
                        input = input.on_submit(EngineMessage::UiSubmit {
                            action: submit_action.to_string(),
                            error_action: node.form_error_action().unwrap_or_default().to_string(),
                            error_prefix: form_error_prefix_of(node),
                            scope: scope.to_string(),
                            next_focus,
                        });
                    }
                    if node.width.is_some() {
                        input = input.width(parse_length(&node.width));
                    }
                    if node.padding.is_some() {
                        input = input.padding(parse_padding(&node.padding));
                    }
                    let base = campo_base(node);
                    if base.is_some()
                        || node.hover_style().is_some()
                        || node.focus_style().is_some()
                        || node.disabled_style().is_some()
                        || node.form_invalid()
                    {
                        let hover_ov = node.hover_style().cloned();
                        let focus_ov = node.focus_style().cloned();
                        let disabled_ov = node.disabled_style().cloned();
                        let invalid_ov = node
                            .form_invalid()
                            .then(|| node.invalid_style().cloned())
                            .flatten();
                        input =
                            input.style(move |theme, status| {
                                use iced::widget::text_input::Status;
                                let mut style = iced::widget::text_input::default(theme, status);
                                let apply = |style: &mut iced::widget::text_input::Style,
                                     r: &crate::stylesheet::StyleRule| {
                            if let Some(bg) = r.background.as_deref().and_then(parse_hex_color) {
                                style.background = Background::Color(bg);
                            }
                            if let Some(bc) = r.border_color.as_deref().and_then(parse_hex_color) {
                                style.border.color = bc;
                            }
                            if let Some(bw) = r.border_width {
                                style.border.width = bw;
                            }
                            if let Some(br) = r.border_radius {
                                style.border.radius = raio_de(br, r.border_radius_corners);
                            }
                            if let Some(tc) = r.text_color.as_deref().and_then(parse_hex_color) {
                                style.value = tc;
                            }
                        };
                                if let Some(r) = base.as_ref() {
                                    apply(&mut style, r);
                                }
                                let overlay = match status {
                                    Status::Hovered => hover_ov.as_ref(),
                                    Status::Focused { .. } => focus_ov.as_ref(),
                                    Status::Disabled => disabled_ov.as_ref(),
                                    Status::Active => None,
                                };
                                if let Some(r) = overlay {
                                    apply(&mut style, r);
                                }
                                if !matches!(status, Status::Disabled)
                                    && let Some(r) = invalid_ov.as_ref()
                                {
                                    apply(&mut style, r);
                                }
                                style
                            });
                    }
                    input.into()
                } else {
                    // ── Linha única comum: apoiada num `text_editor` de uma linha,
                    //    igual ao `TextArea` mas com Enter/`\n` interceptados
                    //    (`single_line`). É isso que dá ao `TextInput` o mesmo
                    //    menu de contexto completo (o `text_input` do iced não
                    //    expõe seleção nem `perform`).
                    match editors.get(value_var) {
                        Some(content) => single_line_editor(
                            node,
                            content,
                            &field_id,
                            value_var,
                            on_change,
                            placeholder.as_str(),
                            is_disabled,
                            *autofocus,
                        ),
                        // Só no primeiro quadro, antes de `sync_editors` criar o
                        // `Content` — degrada para um campo não-editável em vez de
                        // sumir.
                        None => text_input(placeholder.as_str(), current_value).into(),
                    }
                };

            let flavor = if *secure {
                InputFlavor::Secure
            } else {
                InputFlavor::LineEditor
            };
            let mut elem: Element<'a, EngineMessage> = mouse_area(inner)
                .on_right_press(EngineMessage::OpenInputContextMenu {
                    binding: value_var.clone(),
                    on_change: on_change.clone(),
                    flavor,
                    menu_class: menu_class.clone(),
                    widget_id: field_id,
                })
                .into();

            if node.height.is_some() {
                elem = container(elem)
                    .height(parse_length(&node.height))
                    .align_y(Alignment::Center)
                    .into();
            }
            elem
        }
        NodeType::TextArea {
            placeholder,
            value_var,
            on_change,
            readonly,
            menu_class,
            on_submit,
            autofocus,
            fixo,
        } => {
            // The engine keeps the `Content` for this binding (created by
            // `sync_editors` before render). If it is somehow missing on a first
            // frame, fall back to a static placeholder rather than panicking.
            let inner: Element<'a, EngineMessage> = match editors.get(value_var) {
                Some(content) => {
                    let binding = value_var.clone();
                    let on_change = on_change.clone();
                    let readonly = *readonly;
                    let mut ed = crate::textarea::TextArea::new(content)
                        // Id estável — o menu de contexto embutido refoca o
                        // campo depois de "Selecionar tudo"/"Recortar"/… para o
                        // realce da seleção aparecer (o `text_editor` só o
                        // desenha com foco).
                        .id(synthetic_input_id(value_var))
                        .placeholder(placeholder.as_str())
                        .on_action(move |action| EngineMessage::UiEditorAction {
                            binding: binding.clone(),
                            on_change: on_change.clone(),
                            action,
                            readonly,
                            single_line: false,
                        })
                        .autofocus(*autofocus)
                        .padding(parse_padding(&node.padding));
                    if let Some(f) = font_for(node.font()) {
                        ed = ed.font(f);
                    }
                    if !on_submit.is_empty() {
                        let envia = EngineMessage::UiClick(on_submit.clone());
                        ed = ed.key_binding(move |tecla| {
                            crate::textarea::enter_envia(&tecla, &envia).or_else(|| {
                                iced::widget::text_editor::Binding::from_key_press(tecla)
                            })
                        });
                    }
                    // Texto estático selecionável: aparência de `text` — sem
                    // borda, sem fundo, sem barra de rolagem —, não de campo.
                    if let Some(f) = fixo {
                        if let Some(sz) = f.size {
                            ed = ed.size(sz);
                        }
                        if f.bold {
                            ed = ed.font(negrito(
                                font_for(node.font()).unwrap_or_else(crate::fonts::default_font),
                            ));
                        }
                        let cor = f.color.as_deref().and_then(parse_hex_color);
                        ed = ed.scrollbar(false).padding(0).style(move |theme, status| {
                            let mut style = iced::widget::text_editor::default(theme, status);
                            style.background = Background::Color(Color::TRANSPARENT);
                            style.border.width = 0.0;
                            if let Some(c) = cor {
                                style.value = c;
                            }
                            style
                        });
                    }
                    // Fundo/borda/cor da regra base e os estados, como no
                    // campo de uma linha (ver `campo_base`).
                    let base = campo_base(node);
                    let hover_ov = node.hover_style().cloned();
                    let focus_ov = node.focus_style().cloned();
                    let disabled_ov = node.disabled_style().cloned();
                    if fixo.is_none()
                        && (base.is_some()
                            || hover_ov.is_some()
                            || focus_ov.is_some()
                            || disabled_ov.is_some())
                    {
                        ed = ed.style(move |theme, status| {
                            use iced::widget::text_editor::Status;
                            let mut style = iced::widget::text_editor::default(theme, status);
                            let overlay = match status {
                                Status::Hovered => hover_ov.as_ref(),
                                Status::Focused { .. } => focus_ov.as_ref(),
                                Status::Disabled => disabled_ov.as_ref(),
                                Status::Active => None,
                            };
                            for r in base.iter().chain(overlay) {
                                if let Some(bg) = r.background.as_deref().and_then(parse_hex_color)
                                {
                                    style.background = Background::Color(bg);
                                }
                                if let Some(bc) =
                                    r.border_color.as_deref().and_then(parse_hex_color)
                                {
                                    style.border.color = bc;
                                }
                                if let Some(bw) = r.border_width {
                                    style.border.width = bw;
                                }
                                if let Some(br) = r.border_radius {
                                    style.border.radius = iced::border::Radius::new(br);
                                }
                                if let Some(tc) = r.text_color.as_deref().and_then(parse_hex_color)
                                {
                                    style.value = tc;
                                }
                            }
                            style
                        });
                    }
                    // Texto selecionável sem altura declarada encolhe ao conteúdo.
                    let altura = if fixo.is_some() && node.height.is_none() {
                        Length::Shrink
                    } else {
                        parse_length(&node.height)
                    };
                    ed.height(altura).into()
                }
                None => text(placeholder.as_str())
                    .width(parse_length(&node.width))
                    .height(parse_length(&node.height))
                    .into(),
            };
            mouse_area(inner)
                .on_right_press(EngineMessage::OpenInputContextMenu {
                    binding: value_var.clone(),
                    on_change: on_change.clone(),
                    flavor: InputFlavor::MultilineEditor,
                    menu_class: menu_class.clone(),
                    widget_id: synthetic_input_id(value_var),
                })
                .into()
        }
        NodeType::Image {
            source,
            clip_circle,
            zoom,
            on_zoom,
        } => {
            // Largura e altura em número, sem recorte nem zoom: o caso das listas.
            if !*clip_circle
                && zoom.trim().is_empty()
                && let (Length::Fixed(w), Length::Fixed(h)) =
                    (parse_length(&node.width), parse_length(&node.height))
            {
                return crate::imagem::Imagem::new(source, assets, iced::Size::new(w, h)).into();
            }
            // Handle memoizado por caminho (ver `cached_image_handle`): o
            // `render_node` roda a cada redraw, então sem cache isto releria o
            // arquivo do disco (dev) ou recopiaria os bytes embutidos (release)
            // a cada quadro. Falha de leitura degrada para uma imagem vazia.
            let handle = cached_image_handle(source, assets);
            if let Ok(fator) = zoom.trim().parse::<f32>()
                && let Some(natural) = image_size(source)
            {
                // Sem medida declarada, ocupa o que houver.
                let medida = |m: &Option<String>| match m {
                    Some(_) => parse_length(m),
                    None => Length::Fill,
                };
                return crate::zoom::Zoomable {
                    source: source.clone(),
                    handle,
                    natural,
                    fator,
                    on_zoom: on_zoom.clone(),
                    width: medida(&node.width),
                    height: medida(&node.height),
                }
                .into();
            }
            let img = image(handle);

            let w_len = parse_length(&node.width);
            let h_len = parse_length(&node.height);

            if *clip_circle {
                let w_val = node
                    .width
                    .as_ref()
                    .and_then(|s| s.parse::<f32>().ok())
                    .unwrap_or(80.0);
                let h_val = node
                    .height
                    .as_ref()
                    .and_then(|s| s.parse::<f32>().ok())
                    .unwrap_or(80.0);
                let radius = w_val.min(h_val) / 2.0;

                let clipped_img = img.width(Length::Fixed(w_val)).height(Length::Fixed(h_val));
                container(clipped_img)
                    .width(Length::Fixed(w_val))
                    .height(Length::Fixed(h_val))
                    .clip(true)
                    .style(move |_theme| container::Style {
                        border: Border {
                            radius: iced::border::Radius::new(radius),
                            width: 0.0,
                            color: Color::TRANSPARENT,
                        },
                        ..Default::default()
                    })
                    .into()
            } else {
                img.width(w_len).height(h_len).into()
            }
        }
        // `qrcode` — o último item barato da Fase A, de carona na Onda 11.
        NodeType::QrCode { content, color } => {
            if content.trim().is_empty() {
                return Space::new().into();
            }
            let data = qr_data_for(content);
            let mut q = iced::widget::QRCode::new(data);
            // `width`/`height` aqui não é a caixa ao redor — é o próprio
            // tamanho renderizado, a mesma convenção do `svg`/`image`
            // (medida com significado de widget, `PRIMITIVAS.md`/`CLAUDE.md`:
            // fica inline, não no `.gss`). Um QR code é sempre quadrado
            // (`data.width` é igual nos dois eixos), então o primeiro dos
            // dois que vier um número fixo decide o lado — sem nenhum, cai no
            // `cell_size` default do iced (4px por módulo).
            let lado_fixo = [node.width.as_deref(), node.height.as_deref()]
                .into_iter()
                .flatten()
                .find_map(|s| s.trim().parse::<f32>().ok());
            if let Some(lado) = lado_fixo {
                q = q.total_size(lado);
            }
            if let Some(cor) = color.as_ref().and_then(|c| parse_hex_color(c)) {
                q = q.style(move |theme: &iced::Theme| iced::widget::qr_code::Style {
                    cell: cor,
                    ..iced::widget::qr_code::default(theme)
                });
            }
            q.into()
        }
        NodeType::Svg { source, color } => {
            let mut s = svg(cached_svg_handle(source, assets))
                .width(parse_length(&node.width))
                .height(parse_length(&node.height));
            if let Some(col) = color.as_ref().and_then(|c| parse_hex_color(c)) {
                s = s.style(move |_theme, _status| svg::Style { color: Some(col) });
            }
            s.into()
        }
        NodeType::Scrollable {
            direction,
            on_end,
            end_margin,
            has_more,
            follow_end,
        } => {
            // A janela deste scrollable, para quem estiver abaixo virtualizar.
            // A altura é a da janela do app: quem sabe a altura real deste
            // widget é o layout do iced, e pedi-la aqui seria circular — então
            // erra-se por excesso, montando alguns itens a mais.
            let deslocamento = view.scroll.get(&node.node_id).copied().unwrap_or(0.0);
            let interno = RenderView {
                janela: Some((deslocamento, view.altura_janela)),
                ..view
            };
            let child: Element<'a, EngineMessage> = if let Some(first) = node.children.first() {
                render_node(first, context, editors, combos, assets, interno)
            } else {
                column![].into()
            };
            let dir = match direction.to_ascii_lowercase().as_str() {
                "horizontal" | "h" | "x" => {
                    scrollable::Direction::Horizontal(scrollable::Scrollbar::new())
                }
                "both" | "xy" => scrollable::Direction::Both {
                    vertical: scrollable::Scrollbar::new(),
                    horizontal: scrollable::Scrollbar::new(),
                },
                _ => scrollable::Direction::Vertical(scrollable::Scrollbar::new()),
            };
            let chave = node.node_id;
            let mut s = scrollable(child).direction(dir);
            // O aviso de rolagem só é pendurado quando há o que virtualizar
            // **logo abaixo**: cada evento vira uma mensagem, que passa pelo
            // `dispatch` e por qualquer gancho que o app tenha pendurado nele.
            // Cobrar isso de quem não virtualiza seria piorar o caso comum.
            if node
                .children
                .first()
                .and_then(|c| c.virtualize)
                .is_some_and(|h| h > 0.0)
            {
                s = s.on_scroll(move |vp| {
                    let o = vp.absolute_offset();
                    EngineMessage::Scrolled {
                        key: chave,
                        offset: o.y.max(o.x),
                    }
                });
            }
            let ha_mais = has_more
                .as_deref()
                .is_none_or(|v| !matches!(v.trim(), "" | "false" | "0"));
            let fim = (ha_mais && !on_end.is_empty()).then(|| crate::smooth_scroll::Fim {
                margem: *end_margin,
                horizontal: matches!(dir, scrollable::Direction::Horizontal(_)),
                mensagem: EngineMessage::UiClick(on_end.clone()),
            });
            // Roda do mouse suave (o scrollable do iced rola em degraus de 60 px).
            crate::smooth_scroll::smooth_scroll(
                s.width(parse_length(&node.width))
                    .height(parse_length(&node.height)),
            )
            .no_sentido(dir)
            .ao_fim(fim)
            .segue_o_fim(
                follow_end
                    .as_deref()
                    .is_some_and(|v| !matches!(v.trim(), "" | "false" | "0")),
            )
            .into()
        }
        NodeType::Checkbox {
            label,
            checked_var,
            on_toggle,
            tristate,
        } => {
            let raw = context.get(checked_var).map(String::as_str).unwrap_or("");
            // Estado parcial (`"mixed"`), só com `tristate`: desenha a caixa
            // marcada, mas com um traço no lugar do check (como o
            // `Qt::PartiallyChecked`).
            let mixed = *tristate && raw.trim().eq_ignore_ascii_case("mixed");
            let checked = mixed || crate::ctx_path::verdade(context, checked_var);
            let mut c = checkbox(checked).label(label.as_str());
            if mixed {
                c = c.icon(iced::widget::checkbox::Icon {
                    font: iced::Font::DEFAULT,
                    code_point: '\u{2212}', // − (sinal de menos, largo)
                    size: None,
                    line_height: iced::widget::text::LineHeight::default(),
                    shaping: iced::widget::text::Shaping::Advanced,
                });
            }
            // Sem `disabled`, sem `.on_toggle(...)`: o iced já reporta
            // `checkbox::Status::Disabled` sozinho (mesmo truque do botão).
            if !node.disabled.unwrap_or(false) {
                // Sem `on_toggle`, o widget grava na própria chave (`::checked = @x`):
                // é a ligação de duas vias, a mesma do `textinput`.
                let action = if on_toggle.is_empty() {
                    checked_var.clone()
                } else {
                    on_toggle.clone()
                };
                // Tri-state cicla `false → mixed → true → false` (a ordem do
                // Qt); o booleano do iced é ignorado nesse caso — o próximo
                // estado sai do valor atual da variável.
                let next = if *tristate {
                    Some(match (mixed, checked) {
                        (true, _) => "true",
                        (false, true) => "false",
                        (false, false) => "mixed",
                    })
                } else {
                    None
                };
                c = c.on_toggle(move |v| EngineMessage::UiInputTyped {
                    action: action.clone(),
                    value: next.map(str::to_string).unwrap_or_else(|| v.to_string()),
                    kind: InputKind::Bool,
                });
            }
            if let Some(s) = node.text_align().and(node.spacing) {
                c = c.spacing(s);
            }
            c.into()
        }
        NodeType::Toggle {
            label,
            checked_var,
            on_toggle,
        } => {
            let checked = crate::ctx_path::verdade(context, checked_var);
            // Toggler próprio, com o knob animado (o do iced teleporta) — mesmo
            // catálogo de estilo/paleta. Ver `crate::animated_toggler`.
            let mut t = crate::animated_toggler::animated_toggler(checked);
            if !node.disabled.unwrap_or(false) {
                let action = if on_toggle.is_empty() {
                    checked_var.clone()
                } else {
                    on_toggle.clone()
                };
                t = t.on_toggle(move |v| EngineMessage::UiInputTyped {
                    action: action.clone(),
                    value: v.to_string(),
                    kind: InputKind::Bool,
                });
            }
            if label.is_empty() {
                t.into()
            } else {
                // O rótulo é composto aqui (o widget não desenha texto): mesma
                // folga do toggler do iced (metade do tamanho do trilho).
                row![t, text(label.as_str())]
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .into()
            }
        }
        NodeType::Select {
            options,
            value_var,
            on_change,
            placeholder,
            label_field,
            value_field,
            color,
        } => {
            // Options come from a context JSON array (same shape as ForEach).
            let opts: Vec<SelectOption> = crate::ctx_path::lista(context, options)
                .iter()
                .map(|item| SelectOption::from_json(item, label_field, value_field))
                .collect();

            let current = context.get(value_var).map(|s| s.as_str()).unwrap_or("");
            let selected = opts.iter().find(|o| o.value == current).cloned();
            let action = on_change.clone();
            let chave = value_var.clone();

            // Style fields resolved from inline attrs / `.gss` class; anything
            // unset falls back to the active theme palette so it stays consistent.
            let bg = background_for(node);
            let br_radius = node.border_radius;
            let br_width = node.border_width;
            let br_color = node.border_color().and_then(parse_hex_color);
            let txt_color = color.as_ref().and_then(|c| parse_hex_color(c));

            // `Select`/`pick_list` não tem `Status::Disabled` no iced (o handler
            // é obrigatório), então só o overlay de `:hover` faz sentido aqui.
            let hover_ov = node.hover_style().cloned();
            let style_fn = move |theme: &iced::Theme, status: pick_list::Status| {
                let pal = theme.extended_palette();
                let mut text_color = txt_color.unwrap_or(pal.background.base.text);
                let mut background = bg.unwrap_or(Background::Color(pal.background.weak.color));
                let mut border = Border {
                    radius: iced::border::Radius::new(br_radius.unwrap_or(4.0)),
                    width: br_width.unwrap_or(1.0),
                    color: br_color.unwrap_or(pal.background.strong.color),
                };
                if matches!(
                    status,
                    pick_list::Status::Hovered | pick_list::Status::Opened { .. }
                ) {
                    border.color = txt_color.unwrap_or(pal.primary.base.color);
                    if let Some(r) = hover_ov.as_ref() {
                        if let Some(bg2) = r.background.as_deref().and_then(parse_hex_color) {
                            background = Background::Color(bg2);
                        }
                        if let Some(bc) = r.border_color.as_deref().and_then(parse_hex_color) {
                            border.color = bc;
                        }
                        if let Some(bw) = r.border_width {
                            border.width = bw;
                        }
                        if let Some(br2) = r.border_radius {
                            border.radius = iced::border::Radius::new(br2);
                        }
                        if let Some(tc) = r.text_color.as_deref().and_then(parse_hex_color) {
                            text_color = tc;
                        }
                    }
                }
                pick_list::Style {
                    text_color,
                    placeholder_color: pal.background.strong.color,
                    handle_color: text_color,
                    background,
                    border,
                }
            };

            let mut pl = pick_list(opts, selected, move |chosen: SelectOption| {
                grava_ou_delega(&action, &chave, chosen.value)
            })
            .style(style_fn)
            .width(parse_length(&node.width));

            // Idem: o `pick_list` do iced herda o `button::DEFAULT_PADDING`.
            if node.padding.is_some() {
                pl = pl.padding(parse_padding(&node.padding));
            }

            if !placeholder.is_empty() {
                pl = pl.placeholder(placeholder.clone());
            }
            if let Some(f) = font_for(node.font()) {
                pl = pl.font(f);
            }

            let mut elem: Element<'a, EngineMessage> = pl.into();
            if node.height.is_some() {
                elem = container(elem)
                    .height(parse_length(&node.height))
                    .align_y(Alignment::Center)
                    .into();
            }
            elem
        }
        NodeType::ComboEdit {
            value_var,
            on_change,
            on_select,
            placeholder,
            color,
            ..
        } => {
            // O motor mantém o `combo_box::State` deste binding (criado por
            // `sync_combos` antes do render). Se estiver faltando num primeiro
            // frame, cai pra um placeholder estático em vez de gerar um widget
            // sem estado nenhum — mesmo truque do `TextArea` acima.
            match combos.get(value_var) {
                Some(state) => {
                    let current = context.get(value_var).map(|s| s.as_str()).unwrap_or("");
                    // Quando `current` não bate com nenhuma opção salva (texto
                    // livre digitado, ex. uma URL nova ainda não salva), cai
                    // numa `SelectOption` sintética (label = value = current)
                    // em vez de `None`. Isso existe só por causa de um
                    // mismatch em `iced_widget::combo_box::ComboBox` entre
                    // `layout()` (usa `Some(&self.selection)` sempre que
                    // desfocado, ignorando se está vazia) e `draw()` (só usa
                    // `self.selection` se ela não estiver vazia, senão cai no
                    // buffer digitado): com `selected = None` e o campo
                    // desfocado, `self.selection` fica vazia, `layout()`
                    // ainda assim a aplica e sobrescreve o parágrafo em cache
                    // do `text_input` (usado por `draw()` pra desenhar) com
                    // texto vazio — o texto digitado ficava correto no
                    // contexto e no buffer interno, só não era o que ia pra
                    // tela. Uma `self.selection` nunca-vazia quando `current`
                    // não é vazio faz os dois caminhos concordarem.
                    let synthetic_selected = state
                        .options()
                        .iter()
                        .find(|o| o.value == current)
                        .cloned()
                        .or_else(|| {
                            (!current.is_empty()).then(|| SelectOption {
                                label: current.to_string(),
                                value: current.to_string(),
                            })
                        });
                    let selected = synthetic_selected.as_ref();

                    let binding_sel = value_var.clone();
                    let on_select_a = on_select.clone();
                    let binding_inp = value_var.clone();
                    let on_change_a = on_change.clone();

                    let mut cb = combo_box(
                        state,
                        placeholder.as_str(),
                        selected,
                        move |chosen: SelectOption| EngineMessage::UiComboSelected {
                            binding: binding_sel.clone(),
                            on_select: on_select_a.clone(),
                            value: chosen.value,
                        },
                    )
                    .on_input(move |typed: String| {
                        EngineMessage::UiComboInput {
                            binding: binding_inp.clone(),
                            on_change: on_change_a.clone(),
                            value: typed,
                        }
                    });

                    if node.width.is_some() {
                        cb = cb.width(parse_length(&node.width));
                    }
                    if node.padding.is_some() {
                        cb = cb.padding(parse_padding(&node.padding));
                    }
                    if let Some(f) = font_for(node.font()) {
                        cb = cb.font(f);
                    }

                    // Overlays por pseudo-estado, igual ao `TextInput` acima —
                    // parte do estilo padrão do tema (`text_input::default`,
                    // já que o campo de digitação do combo é um `text_input`
                    // por baixo) e sobrescreve só o que o `.gss` declarou.
                    let txt_color = color.as_ref().and_then(|c| parse_hex_color(c));
                    let hover_ov = node.hover_style().cloned();
                    let focus_ov = node.focus_style().cloned();
                    cb = cb.input_style(move |theme, status| {
                        use iced::widget::text_input::Status;
                        let mut style = iced::widget::text_input::default(theme, status);
                        if let Some(tc) = txt_color {
                            style.value = tc;
                        }
                        let overlay = match status {
                            Status::Hovered => hover_ov.as_ref(),
                            Status::Focused { .. } => focus_ov.as_ref(),
                            _ => None,
                        };
                        if let Some(r) = overlay {
                            if let Some(bg) = r.background.as_deref().and_then(parse_hex_color) {
                                style.background = Background::Color(bg);
                            }
                            if let Some(bc) = r.border_color.as_deref().and_then(parse_hex_color) {
                                style.border.color = bc;
                            }
                            if let Some(bw) = r.border_width {
                                style.border.width = bw;
                            }
                            if let Some(br) = r.border_radius {
                                style.border.radius = raio_de(br, r.border_radius_corners);
                            }
                            if let Some(tc) = r.text_color.as_deref().and_then(parse_hex_color) {
                                style.value = tc;
                            }
                        }
                        style
                    });

                    let mut elem: Element<'a, EngineMessage> = cb.into();
                    if node.height.is_some() {
                        elem = container(elem)
                            .height(parse_length(&node.height))
                            .align_y(Alignment::Center)
                            .into();
                    }
                    elem
                }
                None => text(placeholder.as_str())
                    .width(parse_length(&node.width))
                    .height(parse_length(&node.height))
                    .into(),
            }
        }
        NodeType::Rule { horizontal } => {
            // Thickness comes from the cross dimension; default 1px.
            if *horizontal {
                let h = node
                    .height
                    .as_ref()
                    .and_then(|s| s.parse::<f32>().ok())
                    .unwrap_or(1.0);
                rule::horizontal(h).into()
            } else {
                let w = node
                    .width
                    .as_ref()
                    .and_then(|s| s.parse::<f32>().ok())
                    .unwrap_or(1.0);
                rule::vertical(w).into()
            }
        }
        NodeType::ProgressBar {
            value_var,
            min,
            max,
            vertical,
            show_value,
            color,
        } => {
            let value = context
                .get(value_var)
                .and_then(|s| s.trim().parse::<f32>().ok())
                .unwrap_or(*min)
                .clamp(*min, *max);
            let bar_color = color.as_deref().and_then(parse_hex_color);
            let bg_opt = background_for(node);
            let br_opt = node.border_radius;
            let bw_opt = node.border_width;
            let bc_opt = node.border_color().and_then(parse_hex_color);

            let mut pb = progress_bar(*min..=*max, value);
            if *vertical {
                pb = pb.vertical();
                if node.height.is_some() {
                    pb = pb.length(parse_length(&node.height));
                }
                if node.width.is_some() {
                    pb = pb.girth(parse_length(&node.width));
                }
            } else {
                if node.width.is_some() {
                    pb = pb.length(parse_length(&node.width));
                }
                if node.height.is_some() {
                    pb = pb.girth(parse_length(&node.height));
                }
            }
            // Sem overlay algum, cai no `primary` do tema ativo — inclusive o de
            // um estilo builtin (`crate::style`), sem precisar de GSS nenhum.
            pb = pb.style(move |theme: &iced::Theme| {
                let default_style = progress_bar::primary(theme);
                progress_bar::Style {
                    background: bg_opt.unwrap_or(default_style.background),
                    bar: bar_color
                        .map(Background::Color)
                        .unwrap_or(default_style.bar),
                    border: Border {
                        radius: br_opt
                            .map(iced::border::Radius::new)
                            .unwrap_or(default_style.border.radius),
                        width: bw_opt.unwrap_or(default_style.border.width),
                        color: bc_opt.unwrap_or(default_style.border.color),
                    },
                }
            });

            let bar_elem: Element<'a, EngineMessage> = pb.into();
            if *show_value {
                // Percentual centralizado sobre a barra, como o
                // `QProgressBar::textVisible` (default do Qt) do Widget Gallery.
                let pct = if (*max - *min).abs() > f32::EPSILON {
                    (((value - *min) / (*max - *min)) * 100.0).round() as i32
                } else {
                    0
                };
                iced::widget::stack![
                    bar_elem,
                    container(text(format!("{pct}%"))).center(Length::Fill)
                ]
                .into()
            } else {
                bar_elem
            }
        }
        NodeType::DateTimeEdit {
            value_var,
            date,
            time,
            seconds,
            day_first,
            on_change,
            popup,
            today,
            min,
            max,
        } => {
            let atual = Instante::parse(context.get(value_var).map(String::as_str).unwrap_or(""));

            // Qual seção está selecionada — e se ela é DESTA instância. A chave
            // é global de propósito (só uma seção da tela pode estar em foco),
            // e carrega a identidade da instância junto: `inicio:h`.
            let foco = TimeEditSel::parse(context.get(TIMEEDIT_SEL_CONTEXT))
                .filter(|sel| sel.chave == *value_var)
                .map(|sel| sel.secao);

            // As seções na ordem de exibição, cada uma com o texto que mostra e
            // o separador que a segue. A ordem da data é a única coisa que
            // `day_first` muda — o valor gravado continua ISO.
            let (sep_data, ordem_data): (&str, [(&'static str, String); 3]) = if *day_first {
                (
                    "/",
                    [
                        ("d", format!("{:02}", atual.dia)),
                        ("M", format!("{:02}", atual.mes)),
                        ("y", format!("{:04}", atual.ano)),
                    ],
                )
            } else {
                (
                    "-",
                    [
                        ("y", format!("{:04}", atual.ano)),
                        ("M", format!("{:02}", atual.mes)),
                        ("d", format!("{:02}", atual.dia)),
                    ],
                )
            };

            let mut secoes: Vec<(&'static str, String, &'static str)> = Vec::new();
            if *date {
                for (i, (id, txt)) in ordem_data.into_iter().enumerate() {
                    secoes.push((id, txt, if i < 2 { sep_data } else { "" }));
                }
            }
            if *time {
                if *date {
                    // O espaço entre data e hora vira o separador da última
                    // seção da data.
                    if let Some(ultima) = secoes.last_mut() {
                        ultima.2 = " ";
                    }
                }
                secoes.push(("h", format!("{:02}", atual.hora), ":"));
                secoes.push((
                    "m",
                    format!("{:02}", atual.min),
                    if *seconds { ":" } else { "" },
                ));
                if *seconds {
                    secoes.push(("s", format!("{:02}", atual.seg), ""));
                }
            }
            // Sem foco, a primeira seção — como o Qt, que já abre com a
            // esquerda selecionada.
            let ativa =
                foco.unwrap_or_else(|| secoes.first().map(|s| s.0).unwrap_or("h").to_string());

            let chave = value_var.clone();
            let (com_data, com_hora, com_seg) = (*date, *time, *seconds);

            // Uma linha com as seções e os separadores. Clicar numa seção só
            // move o foco — quem muda o valor são as setas, como no Qt.
            let mut campo = row![].spacing(0).align_y(iced::Alignment::Center);
            for (id, txt, sep) in &secoes {
                let selecionada = ativa == *id;
                // O descritor carrega a CONFIGURAÇÃO da instância, não só o
                // nome da seção: quem trata as teclas é o `update` do motor,
                // que recebe a tecla e não tem o nó em mãos. `buf` nasce vazio
                // — clicar numa seção recomeça a digitação dela.
                let alvo = TimeEditSel {
                    chave: chave.clone(),
                    secao: (*id).to_string(),
                    data: com_data,
                    hora: com_hora,
                    segundos: com_seg,
                    dia_primeiro: *day_first,
                    buf: String::new(),
                    acao: on_change.clone(),
                }
                .serializa();
                campo = campo.push(
                    button(text(txt.clone()).size(15))
                        .padding(Padding {
                            top: 1.0,
                            right: 3.0,
                            bottom: 1.0,
                            left: 3.0,
                        })
                        .on_press(EngineMessage::ContextPatch(vec![(
                            TIMEEDIT_SEL_CONTEXT.to_string(),
                            alvo,
                        )]))
                        .style(move |theme: &iced::Theme, _status| {
                            let palette = theme.extended_palette();
                            // O realce da seção ativa é o da paleta primária —
                            // é assim que o Qt marca a seção selecionada.
                            button::Style {
                                background: selecionada
                                    .then_some(Background::Color(palette.primary.base.color)),
                                text_color: if selecionada {
                                    palette.primary.base.text
                                } else {
                                    palette.background.base.text
                                },
                                border: Border::default().rounded(2),
                                ..button::Style::default()
                            }
                        }),
                );
                if !sep.is_empty() {
                    campo = campo.push(text((*sep).to_string()).size(15));
                }
            }

            // Dois modos, e é o mesmo contrato do `TextInput`: **sem**
            // `onChange` o widget grava a chave sozinho (nenhuma linha do lado
            // do app); **com** `onChange`, ele só avisa, e quem grava é o
            // handler — que é o que deixa o app validar um intervalo ou recusar
            // o valor antes de aceitá-lo.
            let acao = on_change.clone();
            let passo = |delta: i64| -> EngineMessage {
                let novo = atual
                    .passo(&ativa, delta)
                    .serializa(com_data, com_hora, com_seg);
                if acao.is_empty() {
                    EngineMessage::ContextPatch(vec![(chave.clone(), novo)])
                } else {
                    EngineMessage::UiInputChanged {
                        action: acao.clone(),
                        value: novo,
                    }
                }
            };
            let seta = |glifo: &'static str, msg: EngineMessage| {
                button(text(glifo).size(9))
                    .padding(Padding {
                        top: 0.0,
                        right: 4.0,
                        bottom: 0.0,
                        left: 4.0,
                    })
                    .on_press(msg)
                    .style(|theme: &iced::Theme, status| {
                        let palette = theme.extended_palette();
                        button::Style {
                            background: match status {
                                button::Status::Hovered | button::Status::Pressed => {
                                    Some(Background::Color(palette.background.weak.color))
                                }
                                _ => None,
                            },
                            text_color: palette.background.strong.text,
                            border: Border::default().rounded(2),
                            ..button::Style::default()
                        }
                    })
            };

            // `calendarPopup`: o botão que abre a grade, e a chave do motor
            // que guarda o aberto/fechado desta instância.
            let chave_pop = format!("{DTPOP_PREFIX}{value_var}");
            let aberto = context.is_truthy(&chave_pop);
            let botao_grade = popup.then(|| {
                let alvo = if aberto { "" } else { "true" };
                button(text("📅").size(13))
                    .padding(Padding {
                        top: 1.0,
                        right: 4.0,
                        bottom: 1.0,
                        left: 4.0,
                    })
                    .on_press(EngineMessage::ContextPatch(vec![(
                        chave_pop.clone(),
                        alvo.to_string(),
                    )]))
                    .style(|theme: &iced::Theme, status| {
                        let palette = theme.extended_palette();
                        button::Style {
                            background: match status {
                                button::Status::Hovered | button::Status::Pressed => {
                                    Some(Background::Color(palette.background.weak.color))
                                }
                                _ => None,
                            },
                            text_color: palette.background.strong.text,
                            border: Border::default().rounded(2),
                            ..button::Style::default()
                        }
                    })
            });

            let mut corpo = row![campo, Space::new().width(Length::Fill)]
                .align_y(iced::Alignment::Center)
                .spacing(6);
            corpo = corpo.push(column![seta("▴", passo(1)), seta("▾", passo(-1))].spacing(0));
            if let Some(b) = botao_grade {
                corpo = corpo.push(b);
            }

            // Uma caixa só em volta de tudo — seções e setas dentro da mesma
            // borda, como o `QDateTimeEdit`.
            let largura_natural = 46.0
                + if com_data { 92.0 } else { 0.0 }
                + if com_hora { 52.0 } else { 0.0 }
                + if com_seg { 26.0 } else { 0.0 };
            let caixa = container(corpo)
                .padding(Padding {
                    top: 3.0,
                    right: 4.0,
                    bottom: 3.0,
                    left: 6.0,
                })
                .width(if node.width.is_some() {
                    parse_length(&node.width)
                } else {
                    Length::Fixed(largura_natural)
                })
                .style(|theme: &iced::Theme| {
                    let palette = theme.extended_palette();
                    container::Style {
                        background: Some(Background::Color(palette.background.base.color)),
                        border: Border {
                            color: palette.background.strong.color,
                            width: 1.0,
                            radius: 4.0.into(),
                        },
                        ..container::Style::default()
                    }
                });

            // A solda. A grade é a MESMA primitiva do `calendar` — mesmo
            // `render_calendar`, mesma chave `__cal_<chave>` de mês visível,
            // mesmo contrato de `onChange`. O que o popup acrescenta é onde
            // ela aparece.
            //
            // Escolher um dia **fecha** o painel, e é por isso que o modo que
            // grava sozinho passa a escrever duas chaves em vez de uma: o dia
            // e o `__dtpop_`. O `render_calendar` já sabe fazer isso — é o
            // mesmo caminho pelo qual ele grava o mês visível junto.
            let grade = render_calendar(
                Length::Shrink,
                context,
                value_var,
                "",
                "",
                today,
                min,
                max,
                'd',
                false,
                1,
                false,
                "",
                "",
                on_change,
                vec![(chave_pop.clone(), String::new())],
            );
            crate::anchored::anchored(caixa, grade, aberto)
                .placement(crate::anchored::Placement::Bottom)
                .align(crate::anchored::Align::Start)
                .offset(4.0)
                .on_dismiss(Some(EngineMessage::ContextPatch(vec![(
                    chave_pop,
                    String::new(),
                )])))
                .into()
        }
        NodeType::Calendar {
            value_var,
            end_var,
            month_var,
            today,
            min,
            max,
            mode,
            monday_first,
            months,
            range,
            month_names,
            day_names,
            on_change,
        } => render_calendar(
            parse_length(&node.width),
            context,
            value_var,
            end_var,
            month_var,
            today,
            min,
            max,
            *mode,
            *monday_first,
            *months,
            *range,
            month_names,
            day_names,
            on_change,
            Vec::new(),
        ),
        NodeType::Pagination {
            value_var,
            total,
            window,
            ends,
            on_change,
            dots,
        } => render_pagination(context, value_var, total, *window, *ends, on_change, *dots),
        NodeType::WizardNav {
            value_var,
            steps,
            titles,
            valid,
            on_finish,
            on_cancel,
            back_label,
            next_label,
            finish_label,
            cancel_label,
            show_header,
        } => crate::wizard::render_wizard_nav(
            context,
            value_var,
            steps,
            titles,
            valid,
            on_finish,
            on_cancel,
            back_label,
            next_label,
            finish_label,
            cancel_label,
            *show_header,
        ),
        NodeType::ColorWheel {
            value_var,
            size,
            on_change,
            readonly,
        } => {
            crate::color_picker::render_color_wheel(context, value_var, *size, on_change, *readonly)
        }
        NodeType::Rating {
            value_var,
            max,
            filled,
            empty,
            size,
            color,
            readonly,
            on_change,
        } => render_rating(
            context, value_var, max, filled, empty, *size, color, *readonly, on_change,
        ),
        NodeType::MaskedInput {
            value_var,
            mask,
            placeholder,
            on_change,
        } => render_masked_input(node, context, value_var, mask, placeholder, on_change),
        // ── Onda 7 — os sete que desenham ───────────────────────────────────
        NodeType::Dial {
            value_var,
            min,
            max,
            step,
            size,
            notches,
            color,
            show_value,
            decimals,
            readonly,
            on_change,
            on_release,
        } => crate::gauges::render_dial(
            context,
            value_var,
            *min,
            *max,
            *step,
            *size,
            *notches,
            color,
            *show_value,
            *decimals,
            *readonly,
            on_change,
            on_release,
        ),
        NodeType::Gauge {
            value_var,
            min,
            max,
            size,
            thickness,
            start,
            sweep,
            color,
            bands,
            needle,
            show_value,
            decimals,
            unit,
            label,
        } => crate::gauges::render_gauge(
            context,
            value_var,
            *min,
            *max,
            *size,
            *thickness,
            *start,
            *sweep,
            color,
            bands,
            *needle,
            *show_value,
            *decimals,
            unit,
            label,
        ),
        NodeType::LcdNumber {
            value_var,
            digits,
            size,
            color,
            decimals,
            pad_zeros,
            ghost,
        } => crate::gauges::render_lcd_number(
            context, value_var, *digits, *size, color, *decimals, *pad_zeros, *ghost,
        ),
        NodeType::LineChart {
            items_var,
            series_var,
            min,
            max,
            color,
            area,
            points,
            axes,
            grid,
            thickness,
        } => crate::charts::render_line_chart(
            node, context, items_var, series_var, min, max, color, *area, *points, *axes, *grid,
            *thickness,
        ),
        NodeType::BarChart {
            items_var,
            min,
            max,
            color,
            colorful,
            axes,
            grid,
        } => crate::charts::render_bar_chart(
            node, context, items_var, min, max, color, *colorful, *axes, *grid,
        ),
        NodeType::PieChart {
            items_var,
            size,
            donut,
            percentages,
            colors,
        } => crate::charts::render_pie_chart(
            node,
            context,
            items_var,
            *size,
            *donut,
            *percentages,
            colors,
        ),
        // Onda 13: o `canvas` desenha os filhos-forma na ordem do markup.
        NodeType::Canvas => render_canvas(node),
        // Uma forma fora de um `canvas` não tem onde ser desenhada — o
        // `render_canvas` lê os filhos-forma direto, sem passar por aqui.
        NodeType::Shape { .. } => iced::widget::Space::new().width(0).height(0).into(),
        NodeType::Popover {
            value_var,
            placement,
            align,
            offset,
            largura,
            dismiss,
            trigger,
            on_close,
        } => render_popover(
            node, context, editors, combos, assets, view, value_var, *placement, *align, *offset,
            *largura, *dismiss, *trigger, on_close,
        ),
        NodeType::Autocomplete {
            value_var,
            items_var,
            placeholder,
            min_chars,
            max_items,
            filter,
            on_change,
            on_select,
        } => render_autocomplete(
            node,
            context,
            value_var,
            items_var,
            placeholder,
            *min_chars,
            *max_items,
            *filter,
            on_change,
            on_select,
        ),
        // ── Onda 6 ──────────────────────────────────────────────────────
        NodeType::Grid {
            columns,
            row_spacing,
        } => {
            let vao = node.spacing.unwrap_or(0.0);
            let filhos: Vec<Element<'a, EngineMessage>> = node
                .children
                .iter()
                .filter(|c| c.hidden != Some(true))
                .map(|c| render_node(c, context, editors, combos, assets, view))
                .collect();
            crate::grid::grid(filhos, crate::grid::Trilha::parse_lista(columns))
                .spacing(vao, row_spacing.unwrap_or(vao))
                .padding(parse_padding(&node.padding))
                .width(parse_length(&node.width))
                .height(parse_length(&node.height))
                .align_y(parse_alignment(node.align_y()).unwrap_or(iced::Alignment::Start))
                .into()
        }
        // ── Onda 9 — o ponteiro preso ───────────────────────────────────────
        // `mdiarea` — ver `NodeType::MdiArea`. Cada filho é um
        // `mdisubwindow`; a posição vem da chave que ELE nomeia (com um
        // cascade quando ainda não tem valor, para N janelas novas não
        // nascerem empilhadas na mesma coordenada), e quem desenha a moldura
        // + arrasto é `crate::panes`.
        NodeType::MdiArea => {
            const CASCATA_PASSO: f32 = 24.0;
            const CASCATA_BASE: f32 = 20.0;
            let posicionados: Vec<(f32, f32, Element<'a, EngineMessage>)> = node
                .children
                .iter()
                .filter(|c| c.hidden != Some(true))
                .enumerate()
                .map(|(i, child)| {
                    let (x_var, y_var) = match &child.kind {
                        NodeType::MdiSubWindow { x_var, y_var, .. } => {
                            (x_var.as_str(), y_var.as_str())
                        }
                        _ => ("", ""),
                    };
                    let cascata = CASCATA_BASE + i as f32 * CASCATA_PASSO;
                    let x = context
                        .get(x_var)
                        .and_then(|s| s.trim().parse::<f32>().ok())
                        .unwrap_or(cascata);
                    let y = context
                        .get(y_var)
                        .and_then(|s| s.trim().parse::<f32>().ok())
                        .unwrap_or(cascata);
                    let el = render_node(child, context, editors, combos, assets, view);
                    (x, y, el)
                })
                .collect();
            let area = crate::panes::render_mdi_area(posicionados);

            // Diferente do `stack` genérico (que fica em `Shrink` sem
            // `width`/`height`, como `Container`), um `mdiarea` sem tamanho
            // declarado enche o espaço disponível por padrão — é a área de
            // trabalho de um MDI de verdade, não uma caixa que abraça o
            // conteúdo. A mesma exceção que `ProgressBar`/`Slider` têm no
            // `PRIMITIVAS.md`, só que decidida no `.gv`, não herdada do iced.
            let width = node
                .width
                .as_deref()
                .map(|_| parse_length(&node.width))
                .unwrap_or(Length::Fill);
            let height = node
                .height
                .as_deref()
                .map(|_| parse_length(&node.height))
                .unwrap_or(Length::Fill);

            let mut c = container(area).width(width).height(height);
            let bg_opt = background_for(node);
            let br_opt = node.border_radius;
            let bw_opt = node.border_width.unwrap_or(0.0);
            let bc_opt = node.border_color().and_then(parse_hex_color);
            if bg_opt.is_some() || br_opt.is_some() || bw_opt > 0.0 {
                c = c.style(move |_theme| container::Style {
                    background: bg_opt,
                    border: Border {
                        radius: iced::border::Radius::new(br_opt.unwrap_or(0.0)),
                        width: bw_opt,
                        color: bc_opt.unwrap_or(Color::TRANSPARENT),
                    },
                    ..Default::default()
                });
            }
            c.into()
        }
        NodeType::MdiSubWindow {
            title,
            x_var,
            y_var,
            w_var,
            h_var,
            default_w,
            default_h,
        } => {
            let visible_children: Vec<&UiNode> = node
                .children
                .iter()
                .filter(|c| c.hidden != Some(true))
                .collect();
            let corpo: Element<'a, EngineMessage> = if visible_children.is_empty() {
                column![].into()
            } else if visible_children.len() == 1 {
                render_node(visible_children[0], context, editors, combos, assets, view)
            } else {
                let mut col = column![];
                if let Some(sp) = node.spacing {
                    col = col.spacing(sp);
                }
                for c in visible_children {
                    col = col.push(render_node(c, context, editors, combos, assets, view));
                }
                col.into()
            };
            crate::panes::render_mdi_subwindow(
                context, title, x_var, y_var, w_var, h_var, *default_w, *default_h, corpo,
            )
        }
        NodeType::Splitter {
            sizes_var,
            vertical,
            handle,
            min,
            max,
        } => {
            let filhos: Vec<Element<'a, EngineMessage>> = node
                .children
                .iter()
                .filter(|c| c.hidden != Some(true))
                .map(|c| render_node(c, context, editors, combos, assets, view))
                .collect();
            crate::panes::render_splitter(
                node, context, sizes_var, *vertical, *handle, *min, max, filhos,
            )
        }
        NodeType::Dock {
            mode_var,
            edge,
            on_change,
            size_var,
            float_x_var,
            float_y_var,
            title,
            min,
            handle,
            float_w,
            float_h,
        } => {
            // Dois filhos visíveis: painel (0) e centro (1). Faltando um,
            // degrada para um `Space` no lugar dele em vez de entrar em pânico.
            let mut visiveis = node.children.iter().filter(|c| c.hidden != Some(true));
            let painel = visiveis
                .next()
                .map(|c| render_node(c, context, editors, combos, assets, view))
                .unwrap_or_else(|| iced::widget::Space::new().into());
            let centro = visiveis
                .next()
                .map(|c| render_node(c, context, editors, combos, assets, view))
                .unwrap_or_else(|| iced::widget::Space::new().into());
            crate::panes::render_dock(
                node,
                context,
                mode_var,
                edge,
                on_change,
                size_var,
                float_x_var,
                float_y_var,
                title,
                *min,
                *handle,
                *float_w,
                *float_h,
                painel,
                centro,
            )
        }
        NodeType::SwipeView {
            value_var,
            threshold,
            on_change: _,
        } => {
            let filhos: Vec<Element<'a, EngineMessage>> = node
                .children
                .iter()
                .filter(|c| c.hidden != Some(true))
                .map(|c| render_node(c, context, editors, combos, assets, view))
                .collect();
            crate::panes::render_swipeview(context, value_var, *threshold, filhos)
        }
        NodeType::RangeSlider {
            start_var,
            end_var,
            min,
            max,
            step,
            size,
            color,
            on_change,
            on_release,
            readonly,
        } => crate::pointer::render_range_slider(
            context, start_var, end_var, *min, *max, *step, *size, color, on_change, on_release,
            *readonly,
        ),
        NodeType::Tumbler {
            value_var,
            items,
            visible,
            row,
            size,
            on_change,
        } => crate::pointer::render_tumbler(
            context, value_var, items, *visible, *row, *size, on_change,
        ),
        NodeType::DelayButton {
            text,
            action,
            delay,
            size,
            color,
        } => crate::pointer::render_delay_button(context, text, action, *delay, *size, color),
        NodeType::RubberBand {
            items,
            selection_var,
            on_select,
            color,
        } => crate::pointer::render_rubber_band(
            node,
            context,
            items,
            selection_var,
            on_select,
            color,
        ),
        NodeType::Surface {
            items,
            columns,
            cell_width,
            cell_height,
            on_move,
            on_select,
            color,
        } => {
            let filhos = node
                .children
                .iter()
                .filter(|c| c.hidden != Some(true))
                .map(|c| render_node(c, context, editors, combos, assets, view))
                .collect();
            let itens = context.get(items.as_str()).map_or(items.as_str(), |s| s);
            let px = |s: &str| s.trim().parse::<f32>().ok().filter(|n| *n >= 0.0);
            crate::surface::Surface::new(
                filhos,
                crate::surface::itens_de(itens),
                crate::surface::Opcoes {
                    colunas: columns.trim().parse().ok().filter(|n| *n > 0),
                    celula_largura: px(cell_width).unwrap_or(96.0),
                    celula_altura: px(cell_height).filter(|n| *n > 0.0).unwrap_or(96.0),
                    vao: node.spacing.unwrap_or(0.0),
                    padding: parse_padding(&node.padding),
                    altura: parse_length(&node.height),
                    cor: parse_hex_color(color).unwrap_or(COR_DO_GESTO),
                    on_move: on_move.clone(),
                    on_select: on_select.clone(),
                },
            )
            .into()
        }
        NodeType::Draggable { kind, data, label } => crate::arrasto::Draggable {
            filho: um_filho(node, context, editors, combos, assets, view),
            tipo: kind.clone(),
            dado: data.clone(),
            rotulo: label.clone(),
        }
        .into(),
        NodeType::Dropzone {
            accepts,
            on_drop,
            color,
        } => crate::arrasto::Dropzone {
            filho: um_filho(node, context, editors, combos, assets, view),
            tipos: accepts.clone(),
            on_drop: on_drop.clone(),
            cor: parse_hex_color(color).unwrap_or(COR_DO_GESTO),
        }
        .into(),
        NodeType::ShortcutInput {
            value_var,
            placeholder,
            on_change,
        } => render_shortcut_input(context, value_var, placeholder, on_change),
        NodeType::OtpInput {
            value_var,
            length,
            mode,
            secure,
            size,
            on_change,
            on_complete,
        } => {
            let atual = context
                .get(value_var.as_str())
                .map(String::as_str)
                .unwrap_or("");
            let chave = value_var.clone();
            let acao = on_change.clone();
            // O contrato do `textinput`: sem `on_change`, o widget grava a
            // chave sozinho; com ele, delega (e quem trata grava).
            let mudar = move |v: String| {
                if acao.is_empty() {
                    EngineMessage::ContextPatch(vec![(chave.clone(), v)])
                } else {
                    EngineMessage::UiInputChanged {
                        action: acao.clone(),
                        value: v,
                    }
                }
            };
            let mut w = crate::otp::OtpInput::new(
                atual,
                length.trim().parse().unwrap_or(6),
                crate::otp::Modo::parse(mode),
                mudar,
            )
            .secreto(*secure);
            if let Ok(l) = size.trim().parse::<f32>() {
                w = w.lado(l);
            }
            if let Some(e) = node.spacing {
                w = w.espaco(e);
            }
            if !on_complete.is_empty() {
                let acao = on_complete.clone();
                w = w.ao_completar(move |v| EngineMessage::UiInputChanged {
                    action: acao.clone(),
                    value: v,
                });
            }
            w.into()
        }
        // Um `shortcut` não desenha: ele é uma **declaração** que o motor
        // colhe da árvore avaliada (`collect_tree_bindings`) e casa contra o
        // teclado. Sai do layout inteiro, como um `hidden`.
        NodeType::Shortcut { .. } => Space::new().width(0).height(0).into(),
        // `virtualize` + `item_width`: só os itens visíveis (ver `crate::fluxo`).
        NodeType::Flow {
            row_spacing,
            item_width: Some(largura),
        } if *largura > 0.0 && node.virtualize.is_some_and(|h| h > 0.0) => {
            let vao = node.spacing.unwrap_or(0.0);
            let visiveis: Vec<&'a UiNode> = node
                .children
                .iter()
                .filter(|c| c.hidden != Some(true))
                .collect();
            let chaves = visiveis
                .iter()
                .enumerate()
                .map(|(i, c)| chave_de_item(c, i))
                .collect();
            crate::fluxo::Fluxo::new(
                crate::fluxo::Medidas {
                    item: iced::Size::new(*largura, node.virtualize.unwrap_or(0.0)),
                    vao,
                    vao_linha: row_spacing.unwrap_or(vao),
                    padding: parse_padding(&node.padding),
                },
                // Quem não declara largura enche o pai: é dela que saem as colunas.
                match node.width {
                    Some(_) => parse_length(&node.width),
                    None => Length::Fill,
                },
                chaves,
                view.altura_janela,
                move |i| render_node(visiveis[i], context, editors, combos, assets, view),
            )
            .into()
        }
        NodeType::Flow { row_spacing, .. } => {
            // O `Row::wrap()` do próprio iced. A Onda 6 catalogava este item
            // como "a mesma medição num eixo só", saindo do `grid`; ele já
            // existia pronto, e escrever de novo o que a biblioteca de baixo
            // tem seria o oposto do que este projeto vem fazendo.
            let vao = node.spacing.unwrap_or(0.0);
            let mut linha = row![].spacing(vao);
            linha = linha.padding(parse_padding(&node.padding));
            for filho in node.children.iter().filter(|c| c.hidden != Some(true)) {
                linha = linha.push(render_node(filho, context, editors, combos, assets, view));
            }
            if let Some(ay) = parse_alignment(node.align_y()) {
                linha = linha.align_y(ay);
            }
            linha
                .width(parse_length(&node.width))
                .wrap()
                .vertical_spacing(row_spacing.unwrap_or(vao))
                .into()
        }
        NodeType::TableView {
            items_var,
            columns_var,
            value_var,
            multi,
            sort_var,
            widths_var,
            header_only,
            row_height,
            on_select,
            on_sort,
            row_key,
            look,
            ..
        } if look.is_some()
            || node
                .children
                .first()
                .is_some_and(|c| matches!(c.kind, NodeType::TableColumn { .. })) =>
        {
            render_tabela_decorada(
                node,
                context,
                editors,
                combos,
                assets,
                view,
                TabelaChaves {
                    items_var,
                    columns_var,
                    value_var,
                    multi: *multi,
                    sort_var,
                    widths_var,
                    header_only: *header_only,
                    on_select,
                    on_sort,
                    row_key,
                    row_height: *row_height,
                },
                look.as_deref(),
            )
        }
        NodeType::TableView {
            items_var,
            columns_var,
            value_var,
            multi,
            sort_var,
            widths_var,
            header_only,
            row_height,
            on_select,
            on_sort,
            ..
        } => render_tableview(
            node,
            context,
            items_var,
            columns_var,
            value_var,
            *multi,
            sort_var,
            widths_var,
            *header_only,
            *row_height,
            on_select,
            on_sort,
            view,
        ),
        // Só tem sentido dentro de um `tableview`, que o consome sem
        // renderizá-lo (ver `render_tabela_decorada`). Solto, não desenha nada.
        NodeType::TableColumn { .. } => Space::new().into(),
        NodeType::TreeView {
            items_var,
            value_var,
            open_var,
            indent,
            on_select,
        } => render_treeview(
            node, context, items_var, value_var, open_var, *indent, on_select,
        ),
        NodeType::ColumnView {
            items_var,
            value_var,
            column_width,
            on_select,
        } => render_columnview(
            node,
            context,
            items_var,
            value_var,
            *column_width,
            on_select,
        ),
        NodeType::Radio {
            label,
            value,
            group_var,
            on_change,
        } => {
            // O grupo é a chave, não um nó pai: marcado quando o valor guardado
            // em `group_var` é este `value`. O `V: Eq + Copy` do `radio` do iced
            // pede um valor comparável — comparamos as strings aqui e passamos
            // o resultado como um `bool`, que é o `V` mais barato possível.
            let marcado = context.get(group_var).map(String::as_str) == Some(value.as_str());
            let acao = on_change.clone();
            let escolhido = value.clone();
            let grupo = group_var.clone();
            let mut r = radio(label.as_str(), true, Some(marcado), move |_| {
                // O valor desta opção vai junto: é o que é gravado na chave do
                // grupo, pelo handler ou pelo próprio widget.
                grava_ou_delega(&acao, &grupo, escolhido.clone())
            });
            // `spacing` é o vão entre a bolinha e o rótulo. Não há atributo de
            // corpo do texto: o `size` do motor mora dentro do `NodeType::Text`,
            // não no nó genérico — o rótulo do radio herda o do tema.
            if let Some(sp) = node.spacing {
                r = r.spacing(sp);
            }
            r.into()
        }
        NodeType::Slider {
            value_var,
            on_change,
            on_release,
            min,
            max,
            step,
            step_raw,
            shift_step,
            default,
            vertical,
            color,
        } => {
            // Widget CONTROLADO: a posição do cursor é sempre o que a chave de
            // contexto diz, nunca um estado interno do widget. É isso que faz
            // `disabled` funcionar sem o iced ter um `Status::Disabled` — sem
            // ninguém escrever na chave, o cursor não sai do lugar por mais que
            // se arraste.
            // Pelo caminho, e não só pela chave: `@tocando.volume` é um campo do estado de um
            // `video`, e quem o escreve é a ação.
            let atual = crate::ctx_path::get(context, value_var)
                .and_then(|s| s.trim().parse::<f32>().ok())
                .unwrap_or(*min)
                .clamp(*min, *max);

            let casas = casas_decimais_do_step(step_raw);
            // Sem `on_change`, a ação é a própria chave (como no `checkbox`).
            let acao = if on_change.is_empty() {
                value_var.clone()
            } else {
                on_change.clone()
            };
            let inerte = node.disabled.unwrap_or(false);
            let ao_mudar = move |v: f32| EngineMessage::UiInputTyped {
                // Desabilitado: a ação some, e uma ação vazia não casa com
                // handler nenhum. O cursor fica parado porque a chave não muda.
                action: if inerte { String::new() } else { acao.clone() },
                value: format!("{v:.casas$}"),
                kind: InputKind::Number,
            };

            let cor = color.as_deref().and_then(parse_hex_color);
            // O `.style()` lê os MESMOS campos genéricos que o wrap de
            // background/borda leria — e é por isso que o `Slider` fica de fora
            // daquele wrap (ver o comentário dele, e `PRIMITIVAS.md`): o
            // `slider` do iced é `Length::Fill` no eixo principal, então um
            // `Container` `Shrink` em volta o colapsaria.
            let trilho = background_for(node);
            let estilo = move |theme: &iced::Theme, status: slider::Status| {
                let mut base = slider::default(theme, status);
                if let Some(c) = cor {
                    base.rail.backgrounds.0 = Background::Color(c);
                    base.handle.background = Background::Color(c);
                }
                if let Some(bg) = trilho {
                    base.rail.backgrounds.1 = bg;
                }
                base
            };

            if *vertical {
                let mut sl = vertical_slider(*min..=*max, atual, ao_mudar).step(*step);
                if let Some(ss) = shift_step {
                    sl = sl.shift_step(*ss);
                }
                if let Some(d) = default {
                    sl = sl.default(*d);
                }
                if let Some(a) = on_release
                    && !inerte
                {
                    sl = sl.on_release(EngineMessage::UiClick(a.clone()));
                }
                if node.height.is_some() {
                    sl = sl.height(parse_length(&node.height));
                }
                sl.style(estilo).into()
            } else {
                let mut sl = slider(*min..=*max, atual, ao_mudar).step(*step);
                if let Some(ss) = shift_step {
                    sl = sl.shift_step(*ss);
                }
                if let Some(d) = default {
                    sl = sl.default(*d);
                }
                if let Some(a) = on_release
                    && !inerte
                {
                    sl = sl.on_release(EngineMessage::UiClick(a.clone()));
                }
                if node.width.is_some() {
                    sl = sl.width(parse_length(&node.width));
                }
                sl.style(estilo).into()
            }
        }
        NodeType::Space => {
            // Sem `width`/`height` no markup, `Length::Fill` nos dois eixos: um
            // `Space` pelado é o espaçador FLEXÍVEL (o que empurra o resto
            // para a borda), não um vão de zero pixel — que é o que o
            // `parse_length(&None) == Shrink` genérico daria, e que não serve
            // para nada. Com `width="24"` vira o vão fixo.
            Space::new()
                .width(
                    node.width
                        .as_ref()
                        .map(|_| parse_length(&node.width))
                        .unwrap_or(Length::Fill),
                )
                .height(
                    node.height
                        .as_ref()
                        .map(|_| parse_length(&node.height))
                        .unwrap_or(Length::Fill),
                )
                .into()
        }
        NodeType::Spinner { color } => {
            // Indicador indeterminado (busy) — ver `crate::spinner`. Não precisa
            // de `value_var`/estado no contexto: a fase da rotação vive no
            // `tree::State` do próprio widget do iced, então N instâncias na tela
            // não colidem (o bloqueio de "estado por instância" do
            // `PLANO_WIDGETS.md` não se aplica aqui).
            let size = node
                .width
                .as_ref()
                .and_then(|s| s.parse::<f32>().ok())
                .or_else(|| node.height.as_ref().and_then(|s| s.parse::<f32>().ok()))
                .unwrap_or(crate::spinner::Spinner::DEFAULT_SIZE);
            let mut sp = crate::spinner::spinner().size(size);
            if let Some(c) = color.as_deref().and_then(parse_hex_color) {
                sp = sp.color(c);
            }
            sp.into()
        }
        NodeType::Audio {
            name,
            controls,
            src,
            ..
        } => {
            if !*controls {
                return iced::widget::Space::new().width(0).height(0).into();
            }
            // O estado de reprodução vem do serviço (`crate::audio`), lido a cada
            // quadro: um tick de 100 ms (ver `DaemonMessage`/`AudioTick`) é o que pede o
            // próximo desenho enquanto algo toca.
            let st = crate::audio::status(name);
            let dur = st.duracao.unwrap_or(0.0);
            let pos = st.posicao.min(if dur > 0.0 { dur } else { f64::MAX });
            let rotulo = if st.tocando { "⏸" } else { "▶" };
            let alternar = EngineMessage::UiClick(format!("audio:toggle:{name}"));
            let nome = name.clone();
            let ao_buscar = move |v: f32| EngineMessage::UiInputTyped {
                action: format!("audio:seek:{nome}"),
                value: format!("{v:.2}"),
                kind: InputKind::Number,
            };
            let barra: Element<'a, EngineMessage> = if dur > 0.0 {
                slider(0.0..=dur as f32, pos as f32, ao_buscar)
                    .step(0.1f32)
                    .width(Length::Fill)
                    .into()
            } else {
                // Duração desconhecida (um formato sem cabeçalho): barra parada.
                slider(0.0..=1.0f32, 0.0, |_| EngineMessage::UiClick(String::new()))
                    .width(Length::Fill)
                    .into()
            };
            let texto = match &st.erro {
                Some(e) => format!("erro: {e}"),
                None if dur > 0.0 => {
                    format!(
                        "{} / {}",
                        crate::audio::formata_tempo(pos),
                        crate::audio::formata_tempo(dur)
                    )
                }
                None if st.carregado => crate::audio::formata_tempo(pos),
                None if src.trim().is_empty() => "sem arquivo".to_string(),
                None => "carregando…".to_string(),
            };
            let largura = if node.width.is_some() {
                parse_length(&node.width)
            } else {
                Length::Fixed(360.0)
            };
            row![
                button(text(rotulo)).on_press(alternar),
                barra,
                text(texto).size(13)
            ]
            .spacing(node.spacing.unwrap_or(10.0))
            .align_y(iced::Alignment::Center)
            .width(largura)
            .into()
        }
        NodeType::Video(v) => {
            // Enche o espaço que tem: um filme não tem tamanho próprio antes de abrir.
            let medida = |m: &Option<String>| match m {
                Some(_) => parse_length(m),
                None => Length::Fill,
            };
            let teto = v.max_render_height.trim().parse().unwrap_or(1080);
            crate::video::widget::Video {
                montagem: std::sync::Arc::new(crate::video::Montagem::from(&**v)),
                poster: (!v.poster.trim().is_empty())
                    .then(|| cached_image_handle(v.poster.trim(), assets)),
                teto,
                largura: medida(&node.width),
                altura: medida(&node.height),
                gestos: crate::video::Gestos::ler(&v.gestures),
                palco: v.fullscreen_target.trim().to_string(),
            }
            .into()
        }
        NodeType::Seekbar(s) => {
            use crate::blocos::{numero, seekbar, trechos};
            let partes = node
                .children
                .iter()
                .filter(|c| c.hidden != Some(true))
                .map(|c| {
                    let filho = render_node(c, context, editors, combos, assets, view);
                    (seekbar::Parte::ler(c.slot_name()), filho)
                })
                .collect();
            seekbar::Seekbar {
                posicao: numero(&s.position),
                duracao: numero(&s.duration),
                baixado: trechos(&s.buffered),
                sob_o_ponteiro: s.hover.clone(),
                ao_pular: s.on_seek.clone(),
                ao_vivo: s.live == "true",
                largura: match &node.width {
                    Some(_) => parse_length(&node.width),
                    None => Length::Fill,
                },
                altura: node.height.as_ref().map(|_| parse_length(&node.height)),
                cor: s.color.as_deref().and_then(parse_hex_color),
                fundo: background_for(node),
                partes,
            }
            .into()
        }
        NodeType::IdleArea(i) => crate::blocos::idle::IdleArea {
            conteudo: um_filho(node, context, editors, combos, assets, view),
            parado: context.get(&i.idle).is_some_and(|v| v == "true"),
            chave: i.idle.clone(),
            espera: std::time::Duration::from_millis(match i.after.trim() {
                "" => 2500,
                ms => crate::blocos::numero(ms) as u64,
            }),
            segura: i.hold == "true",
            esconde_o_cursor: i.hide_cursor == "true",
            ao_parar: i.on_idle.clone(),
            ao_voltar: i.on_active.clone(),
        }
        .into(),
        NodeType::FileDrop(f) => crate::blocos::solta::FileDrop {
            conteudo: um_filho(node, context, editors, combos, assets, view),
            aceita: crate::video::lista(&f.accepts)
                .iter()
                .map(|e| e.trim_start_matches('.').to_lowercase())
                .collect(),
            chave: f.over.clone(),
            ao_soltar: f.on_drop.clone(),
        }
        .into(),
        NodeType::SubtitleSample {
            text,
            subtitle_style,
        } => {
            let estilo = crate::video::EstiloDaLegenda::ler(subtitle_style);
            crate::video::amostra::Amostra {
                frase: text.clone(),
                fonte: fonte_completa(Some(&estilo.fonte), estilo.negrito, None, false)
                    .unwrap_or_else(crate::fonts::default_font),
                estilo,
                fundo: node
                    .background
                    .as_deref()
                    .and_then(parse_hex_color)
                    .unwrap_or(Color::from_rgb8(0x3A, 0x3D, 0x46)),
                largura: match &node.width {
                    Some(_) => parse_length(&node.width),
                    None => Length::Fill,
                },
                altura: match &node.height {
                    Some(_) => parse_length(&node.height),
                    None => Length::Fixed(110.0),
                },
            }
            .into()
        }
        NodeType::Flash { value, duration } => crate::blocos::flash::Flash {
            conteudo: um_filho(node, context, editors, combos, assets, view),
            valor: value.clone(),
            duracao: std::time::Duration::from_millis(match duration.trim() {
                "" => 1200,
                ms => crate::blocos::numero(ms) as u64,
            }),
        }
        .into(),
        NodeType::Reveal {
            open,
            duration,
            horizontal,
        } => {
            // Abre/fecha animando a altura — ver `crate::reveal`. O filho vive
            // na árvore mesmo com a seção FECHADA (é de onde a altura encolhe
            // ao fechar); o widget é que decide quanto dele mostrar.
            let mut corpo = column![];
            if let Some(sp) = node.spacing {
                corpo = corpo.spacing(sp);
            }
            corpo = corpo.padding(parse_padding(&node.padding));
            for child in node.children.iter().filter(|c| c.hidden != Some(true)) {
                corpo = corpo.push(render_node(child, context, editors, combos, assets, view));
            }
            let corpo = corpo
                .width(parse_length(&node.width))
                .height(parse_length(&node.height));

            let mut rv = crate::reveal::reveal(corpo, crate::ctx_types::literal_verdadeiro(open))
                .horizontal(*horizontal);
            // `duration="0"` desliga a animação (abre de estalo, como era antes
            // da 0.90) — é o escape para quem não a quer.
            if let Some(ms) = duration
                .as_deref()
                .and_then(|d| d.trim().parse::<f32>().ok())
            {
                rv = rv.duration(std::time::Duration::from_millis(ms.max(0.0) as u64));
            }
            rv.into()
        }
        NodeType::Column if node.children.iter().any(|c| c.item_key().is_some()) => {
            // Frente 5: um `each` com `key` dentro. O `keyed_column` casa o estado
            // dos widgets pela chave, não pela posição — inserir ou remover um item
            // no meio não leva o foco/texto/rolagem de um item para o vizinho. Um
            // filho sem chave (o cabeçalho escrito ao lado do `each`) usa o nó do
            // AST, que é estável entre avaliações.
            let mut col = iced::widget::keyed::Column::<u64, EngineMessage>::new();
            if let Some(align_val) = parse_alignment(node.align_x()) {
                col = col.align_items(align_val);
            }
            if let Some(sp) = node.spacing {
                col = col.spacing(sp);
            }
            col = col.padding(parse_padding(&node.padding));
            let visiveis: Vec<&UiNode> = node
                .children
                .iter()
                .filter(|c| c.hidden != Some(true))
                .collect();
            // Virtualizada, só a fatia da janela é montada, entre dois vãos que
            // mantêm a altura do conteúdo (ver a coluna sem chave, abaixo).
            let passo = node
                .virtualize
                .filter(|h| *h > 0.0)
                .map(|h| h + node.spacing.unwrap_or(0.0));
            let fatia = passo.and_then(|p| view.fatia(visiveis.len(), p).map(|f| (p, f)));
            let (pular, quantos) = fatia.map_or((0, visiveis.len()), |(_, f)| f);
            let s = node.spacing.unwrap_or(0.0);
            let vao = |p: f32, n: usize| Space::new().height((n as f32 * p - s).max(0.0));
            if let Some((p, _)) = fatia
                && pular > 0
            {
                col = col.push(u64::MAX, vao(p, pular));
            }
            let mut vistas = std::collections::HashSet::new();
            for (i, child) in visiveis.iter().enumerate().skip(pular).take(quantos) {
                let mut k = chave_de_item(child, 0);
                // Chave repetida (o mesmo nó estático duas vezes): desempata
                // pela posição.
                if !vistas.insert(k) {
                    k = chave_de_item(child, i + 1);
                    vistas.insert(k);
                }
                col = col.push(
                    k,
                    crate::chaveado::chaveado(
                        k,
                        render_node(child, context, editors, combos, assets, view),
                    ),
                );
            }
            if let Some((p, _)) = fatia {
                let sobra = visiveis.len() - pular - quantos;
                if sobra > 0 {
                    col = col.push(u64::MAX - 1, vao(p, sobra));
                }
            }
            if node.width.is_some() {
                col = col.width(parse_length(&node.width));
            }
            if node.height.is_some() {
                col = col.height(parse_length(&node.height));
            }
            col.into()
        }
        NodeType::Column => {
            let mut col = column![];

            if let Some(align_val) = parse_alignment(node.align_x()) {
                col = col.align_x(align_val);
            }

            if let Some(sp) = node.spacing {
                col = col.spacing(sp);
            }

            col = col.padding(parse_padding(&node.padding));

            let visiveis: Vec<&UiNode> = node
                .children
                .iter()
                .filter(|c| c.hidden != Some(true))
                .collect();
            // O passo de um item é a altura declarada mais o `spacing` que o
            // `Column` põe entre um e outro.
            let passo = node
                .virtualize
                .filter(|h| *h > 0.0)
                .map(|h| h + node.spacing.unwrap_or(0.0));
            match passo.and_then(|p| view.fatia(visiveis.len(), p).map(|f| (p, f))) {
                Some((passo, (pular, quantos))) => {
                    // Os vãos de cima e de baixo mantêm a barra de rolagem
                    // proporcional e a rolagem contínua: o conteúdo continua com
                    // a altura total, só que quase todo ele é vazio.
                    //
                    // A altura de um vão é `n * passo - spacing`: o `Column` já
                    // põe um `spacing` entre o vão e o primeiro item montado, e
                    // sem descontá-lo a lista cresceria um `spacing` de cada
                    // lado — a barra de rolagem mentiria por 2×spacing.
                    let s = node.spacing.unwrap_or(0.0);
                    let vao = |n: usize| Space::new().height((n as f32 * passo - s).max(0.0));
                    if pular > 0 {
                        col = col.push(vao(pular));
                    }
                    for child in visiveis.iter().skip(pular).take(quantos) {
                        col = col.push(render_node(child, context, editors, combos, assets, view));
                    }
                    let sobra = visiveis.len() - pular - quantos;
                    if sobra > 0 {
                        col = col.push(vao(sobra));
                    }
                }
                None => {
                    for child in visiveis {
                        col = col.push(filho_do_pai(
                            child, false, context, editors, combos, assets, view,
                        ));
                    }
                }
            }

            // Só o que o nó DECLARA: sem `width`, fica o que o `Column::push`
            // calculou — `Fill` se algum filho é `Fill`. Forçar `Shrink` aqui era
            // a armadilha do `Fill`: o filho que enche ficava com largura zero e
            // o bloco sumia sem erro (ver `PRIMITIVAS.md`).
            if node.width.is_some() {
                col = col.width(parse_length(&node.width));
            }
            if node.height.is_some() {
                col = col.height(parse_length(&node.height));
            }
            col.into()
        }
        NodeType::Row => {
            let mut r = row![];

            if let Some(align_val) = parse_alignment(node.align_y()) {
                r = r.align_y(align_val);
            }

            if let Some(sp) = node.spacing {
                r = r.spacing(sp);
            }

            r = r.padding(parse_padding(&node.padding));

            for child in node.children.iter().filter(|c| c.hidden != Some(true)) {
                let el = filho_do_pai(child, true, context, editors, combos, assets, view);
                r = r.push(if child.item_key().is_some() {
                    crate::chaveado::chaveado(chave_de_item(child, 0), el)
                } else {
                    el
                });
            }

            // A mesma regra do `Column` acima: sem `width`, vale o que os filhos
            // pediram (`Row::push` também faz `enclose`).
            if node.width.is_some() {
                r = r.width(parse_length(&node.width));
            }
            if node.height.is_some() {
                r = r.height(parse_length(&node.height));
            }
            r.into()
        }
        // `stack` — a Onda 11 do `PLANO_WIDGETS.md`: empilha os filhos no
        // mesmo espaço, o primeiro embaixo. Ver `NodeType::Stack` para o que
        // `x`/`y`/`anchor` fazem num filho.
        NodeType::Stack => {
            let width = parse_length(&node.width);
            let height = parse_length(&node.height);

            let mut st = Stack::new();

            // `iced::widget::Stack` não tem `.style()` — ao contrário de
            // `Container`, ele não pinta nada por si. Um `background`/`border`
            // no `stack` vira uma camada SINTÉTICA, a primeira (a "base",
            // que também é a que dita o tamanho do stack quando `width`/
            // `height` ficam de fora — ver a nota abaixo). É o mesmo papel que
            // o retângulo de fundo de um `progressbar` cumpre dentro do seu
            // próprio `.style()`, só que aqui precisa ser um NÓ, porque o
            // widget que o contém não sabe desenhar.
            let bg_opt = background_for(node);
            let br_opt = node.border_radius;
            let bw_opt = node.border_width.unwrap_or(0.0);
            let bc_opt = node.border_color().and_then(parse_hex_color);
            if bg_opt.is_some() || br_opt.is_some() || bw_opt > 0.0 {
                let mut fundo = container(Space::new()).width(width).height(height);
                fundo = fundo.style(move |_theme| container::Style {
                    background: bg_opt,
                    border: Border {
                        radius: iced::border::Radius::new(br_opt.unwrap_or(0.0)),
                        width: bw_opt,
                        color: bc_opt.unwrap_or(Color::TRANSPARENT),
                    },
                    ..Default::default()
                });
                st = st.push(fundo);
            }

            for child in node.children.iter().filter(|c| c.hidden != Some(true)) {
                let el = render_node(child, context, editors, combos, assets, view);
                let x = child.pin_x().and_then(|s| s.trim().parse::<f32>().ok());
                let y = child.pin_y().and_then(|s| s.trim().parse::<f32>().ok());
                let el: Element<'a, EngineMessage> = if x.is_some() || y.is_some() {
                    // Posição livre em pixels: o `x`/`y` que faltou vira 0, o
                    // canto que a maioria dos usos de `pin` quer mesmo.
                    pin(el).x(x.unwrap_or(0.0)).y(y.unwrap_or(0.0)).into()
                } else if let Some(anchor) = child.anchor() {
                    let (ax, ay) = anchor_align(anchor);
                    container(el)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .align_x(ax)
                        .align_y(ay)
                        .into()
                } else {
                    el
                };
                st = st.push(el);
            }
            // Igual ao `Container` (`PRIMITIVAS.md`, "a armadilha do
            // `Length::Fill`"): sem `width`/`height` explícitos o stack cai em
            // `Shrink`, medido pela camada BASE — que é o fundo sintético
            // acima quando ele existe. Um `background` sem `width`/`height`
            // junto herda esse mesmo limite: pinte um fundo, ou dê um
            // tamanho, ou os dois — não espere `fill` de graça, porque nenhum
            // nó deste motor dá.
            st.width(width).height(height).into()
        }
        NodeType::Form { .. } => {
            // A `Form` is a layout container like `Column` — its
            // `onSubmit`/`formControl` wiring lives entirely in the hydrated
            // `form_*` fields of its descendants (see `eval.rs`), nothing to
            // render here beyond stacking its children.
            let mut col = column![];

            if let Some(align_val) = parse_alignment(node.align_x()) {
                col = col.align_x(align_val);
            }
            if let Some(sp) = node.spacing {
                col = col.spacing(sp);
            }
            col = col.padding(parse_padding(&node.padding));

            for child in node.children.iter().filter(|c| c.hidden != Some(true)) {
                col = col.push(render_node(child, context, editors, combos, assets, view));
            }

            col.width(parse_length(&node.width))
                .height(parse_length(&node.height))
                .into()
        }
        NodeType::Container => {
            let child: Element<'a, EngineMessage> = if let Some(first_child) = node.children.first()
            {
                render_node(first_child, context, editors, combos, assets, view)
            } else {
                column![].into()
            };

            // `container(child)` já nasce do tamanho do filho (`Fill` se ele
            // enche); só o que o nó declara sobrescreve.
            let mut c = container(child).padding(parse_padding(&node.padding));
            if node.width.is_some() {
                c = c.width(parse_length(&node.width));
            }
            if node.height.is_some() {
                c = c.height(parse_length(&node.height));
            }

            if let Some(ax) = parse_alignment(node.align_x()) {
                c = c.align_x(ax);
            }
            if let Some(ay) = parse_alignment(node.align_y()) {
                c = c.align_y(ay);
            }

            let bg_opt = background_for(node);
            let br_opt = node.border_radius;
            let bg_opt = if fundo_redundante(
                bg_opt,
                fundo_pai,
                br_opt,
                node.border_width,
                node.box_shadow(),
            ) {
                None
            } else {
                bg_opt
            };
            let bw_opt = node.border_width.unwrap_or(0.0);
            let bc_opt = node.border_color().and_then(parse_hex_color);
            let sombra_opt = sombra(node.box_shadow());

            if bg_opt.is_some() || br_opt.is_some() || bw_opt > 0.0 || sombra_opt.is_some() {
                c = c.style(move |_theme| container::Style {
                    background: bg_opt,
                    border: Border {
                        radius: iced::border::Radius::new(br_opt.unwrap_or(0.0)),
                        width: bw_opt,
                        color: bc_opt.unwrap_or(Color::TRANSPARENT),
                    },
                    shadow: sombra_opt.unwrap_or_default(),
                    ..Default::default()
                });
            }

            c.into()
        }
        NodeType::Include { .. } => {
            container(text("Unresolved Include").color(Color::from_rgb(1.0, 0.0, 0.0))).into()
        }
        NodeType::Component { name, .. } => container(
            text(format!("Unresolved component <{}>", name)).color(Color::from_rgb(1.0, 0.0, 0.0)),
        )
        .into(),
        NodeType::Render { component, .. } => container(
            text(format!("Unresolved render(component = \"{}\")", component))
                .color(Color::from_rgb(1.0, 0.0, 0.0)),
        )
        .into(),
        NodeType::ForEach { .. } => {
            // TODO(diretivas): forma legada por tag; preferir atributos if/else/for-each. Remover quando templates forem migrados.
            // ForEach is expanded during evaluation; nothing to render directly.
            column![].into()
        }
        NodeType::Import { .. } => {
            // Import declarations are stripped during evaluation; render nothing.
            column![].into()
        }
        // `app`/`tray` são lidos pelo daemon antes do boot e descartados na
        // avaliação; chegar aqui não desenha nada.
        NodeType::App(_) | NodeType::Tray(_) => column![].into(),
        NodeType::Link { .. } => {
            // link declarations are stripped during evaluation; render nothing.
            column![].into()
        }
        NodeType::Style { .. } => {
            // Inline style blocks are stripped during evaluation; render nothing.
            column![].into()
        }
        NodeType::Screen(_)
        | NodeType::ComponentRoot
        | NodeType::Define { .. }
        | NodeType::DialogDef(_)
        | NodeType::Resources
        | NodeType::Props(_)
        | NodeType::ViewModel { .. }
        | NodeType::Computed { .. }
        | NodeType::Prop => {
            // O cabeçalho (`screen`/`resources`) é declaração: o daemon lê os
            // metadados, a avaliação strip a; aqui não há o que desenhar. O
            // `component(name = "…")` entra aqui pela mesma razão — quem o lê é
            // o `load_defines` do registro, e o corpo dele só desenha através
            // da tag que ele publica. O `viewmodel(src = …)` também: quem o lê
            // é o registro, para saber qual módulo carregar na VM da tela.
            column![].into()
        }
        NodeType::If { .. } | NodeType::Else | NodeType::ElseIf { .. } => {
            // TODO(diretivas): forma legada por tag; preferir atributos if/else/for-each. Remover quando templates forem migrados.
            // if/else are expanded during evaluation; nothing to render directly.
            column![].into()
        }
        NodeType::MenuBar => {
            // Cada filho é um `NodeType::Menu` — renderizado normalmente
            // (recursão comum), o que já produz o botão-gatilho estilizado
            // via o próprio arm de `NodeType::Menu` abaixo.
            let mut r = row![].spacing(2);
            for child in &node.children {
                r = r.push(render_node(child, context, editors, combos, assets, view));
            }
            r.into()
        }
        NodeType::Menu {
            label,
            disabled,
            items,
            variant,
            on_click,
            color,
            ..
        } => {
            // Gatilho de dropdown: tanto o topo de uma `MenuBar` quanto um
            // `Menu` avulso (fora de qualquer `MenuBar`) caem aqui e
            // renderizam igual — um botão que abre `tree` ancorado no cursor.
            // A árvore em si (`crate::menu::build_tree`) consome
            // `node.children`/`items` diretamente; `render_node` nunca
            // recursa neles (ver o arm de `MenuItem`/`MenuSeparator` abaixo).
            let tree = std::sync::Arc::new(crate::menu::build_tree(
                &node.children,
                items.as_deref(),
                context,
            ));
            // `disabled = @ocupado`: o genérico do nó vem interpolado; o próprio
            // do `menu` é literal (lido no parse).
            let disabled = &(*disabled || node.disabled == Some(true));
            let abrir = (!*disabled).then(|| EngineMessage::OpenMenuBarDropdown { tree });
            let variante = variant.clone();
            // Com `color` (a classe do app, `btn btn--primary`), o gatilho é
            // pintado como um `button` do app: gradiente, rótulo, hover e
            // disabled da classe, e o padding e o tamanho de texto dela.
            // Sem, o botão do tema (`variant`) com as medidas de sempre.
            let pintado = color.as_deref().and_then(parse_hex_color).map(|col| {
                let gradiente = node.gradient().and_then(parse_gradient);
                (node, col, gradiente)
            });
            let tamanho = node.text_size().unwrap_or(13.0);
            let padding_classe = node.padding.is_some().then(|| parse_padding(&node.padding));
            let fonte = fonte_de(node, node.text_bold() == Some(true));
            let gatilho = |rotulo: &str, raio: iced::border::Radius, padding: [f32; 2]| {
                let variante = variante.clone();
                let mut t = text(rotulo.to_string()).size(tamanho);
                if let Some(f) = fonte {
                    t = t.font(f);
                }
                let b = button(t).padding(Padding::from(padding));
                match pintado {
                    Some((n, col, gradiente)) => {
                        let pintura = PinturaBotao::de(n, col, gradiente, Some(raio));
                        b.style(move |_theme: &iced::Theme, status: button::Status| {
                            pintura.estilo(status)
                        })
                    }
                    None => b.style(move |theme: &iced::Theme, status: button::Status| {
                        estilo_gatilho_menu(variante.as_deref(), raio, theme, status)
                    }),
                }
            };
            // O padding da classe vale nas duas metades na vertical (alturas
            // iguais); na horizontal, a seta fica com pouco mais da metade.
            let (pad_principal, pad_seta) = match padding_classe {
                Some(p) => ([p.top, p.right], [p.top, (p.right * 0.6).round().max(6.0)]),
                None => ([6.0, 12.0], [6.0, 8.0]),
            };
            // O raio da classe (ou 4) nos cantos de fora.
            let r = node.border_radius.unwrap_or(4.0);
            match on_click {
                // Split button: as duas metades com o mesmo texto e padding
                // (alturas iguais), e só os cantos DE FORA arredondados — o
                // que diz "isto é um grupo".
                Some(acao) => {
                    let principal = gatilho(label, iced::border::left(r), pad_principal)
                        .on_press_maybe((!*disabled).then(|| EngineMessage::UiClick(acao.clone())));
                    let seta = gatilho("▾", iced::border::right(r), pad_seta).on_press_maybe(abrir);
                    // O traço entre as metades é DESENHADO (preto translúcido,
                    // da altura da linha), não uma fresta: a fresta mostrava o
                    // fundo da janela e sumia ou aparecia conforme a cor e o
                    // gradiente do botão. O traço escurece qualquer cor igual.
                    // Altura por aritmética, não `Length::Fill`: numa linha que
                    // encolhe, o `fill` estica até a janela inteira. O corpo do
                    // texto do iced é `size × 1.3` (o `LineHeight` padrão) mais
                    // o padding de cima e de baixo — a altura das metades.
                    let altura = tamanho * 1.3 + pad_principal[0] * 2.0;
                    let traco = container(Space::new())
                        .width(Length::Fixed(1.0))
                        .height(Length::Fixed(altura))
                        .style(|_| container::Style {
                            background: Some(Background::Color(Color::from_rgba(
                                0.0, 0.0, 0.0, 0.3,
                            ))),
                            ..container::Style::default()
                        });
                    crate::overflow::no_shrink(
                        row![principal, traco, seta].align_y(iced::alignment::Vertical::Center),
                    )
                    .into()
                }
                None => gatilho(label, iced::border::radius(r), pad_principal)
                    .on_press_maybe(abrir)
                    .into(),
            }
        }
        NodeType::ContextMenu { items } => {
            // `children[0]` é o elemento envolvido (renderizado normalmente);
            // `children[1..]` é o conteúdo do menu (`Menu`/`MenuItem`/
            // `MenuSeparator`), consumido por `build_tree` — nunca por
            // recursão comum de `render_node`.
            let child_elem: Element<'a, EngineMessage> = node
                .children
                .first()
                .map(|c| render_node(c, context, editors, combos, assets, view))
                .unwrap_or_else(|| Space::new().into());
            let menu_children = node.children.get(1..).unwrap_or(&[]);
            let tree = std::sync::Arc::new(crate::menu::build_tree(
                menu_children,
                items.as_deref(),
                context,
            ));
            mouse_area(child_elem)
                .on_right_press(EngineMessage::OpenContextMenu { tree })
                .into()
        }
        NodeType::MenuItem { .. } | NodeType::MenuSeparator => {
            // Só alcançados como filho de `MenuBar`/`Menu`/`ContextMenu`,
            // consumidos diretamente por `crate::menu::build_tree` — nunca
            // pela recursão comum de `render_node` acima. Chegar aqui de
            // verdade seria um bug (um `MenuItem` fora de um `Menu`);
            // não ocupa espaço.
            Space::new()
                .width(Length::Shrink)
                .height(Length::Shrink)
                .into()
        }
        // Um `slot` some na avaliação (vira `Fragment`, ver `eval`), então
        // aqui ele é tratado igual — se algum dia chegar, empilha o que embrulha.
        NodeType::Slot { .. } | NodeType::Fragment => {
            // A `Fragment`'s children are normally spliced into the parent
            // during evaluation (`expand_children`), so it seldom reaches
            // rendering; when it does (e.g. a multi-root screen root), stack
            // its children in a plain `Column`.
            let mut col = column![];
            if let Some(sp) = node.spacing {
                col = col.spacing(sp);
            }
            for child in node.children.iter().filter(|c| c.hidden != Some(true)) {
                col = col.push(render_node(child, context, editors, combos, assets, view));
            }
            col.width(parse_length(&node.width))
                .height(parse_length(&node.height))
                .into()
        }
    };

    // Wrap elements other than Container in a Container if a background/gradient
    // or borders are specified.
    //
    // `ProgressBar` fica de fora: ele já pinta o próprio trilho/borda no
    // `.style()` do match acima (a partir dos MESMOS campos genéricos
    // `background`/`border_*`), então este wrap seria redundante — e, pior,
    // ativo (o que acontece sempre que um estilo builtin declara `ProgressBar
    // { background: … }`) ele embrulharia a barra num `Container` sem
    // `width` explícito, isto é, `Length::Shrink`. Como o `progress_bar` do
    // iced é `Length::Fill` por padrão, um `Shrink` ao redor de um `Fill`
    // colapsa a barra a quase-zero — ficando (visualmente) só o `Spinner` ao
    // lado, se houver um. Button/Select não sofrem disso porque seu tamanho
    // natural já é `Shrink` (não têm o que "colapsar"). Ao acrescentar uma
    // primitiva nova cujo default no iced seja `Length::Fill`, aplique a mesma
    // exclusão — ver `PRIMITIVAS.md`. O `Slider` (0.66) é o segundo caso: o
    // `slider`/`vertical_slider` do iced também é `Fill` no eixo principal. O
    // `Reveal` (0.90) é o terceiro, por um motivo mais forte: a altura dele é
    // a animação, e um `Container` por fora com `Length::Shrink` mediria o
    // filho por conta própria — desfazendo o recorte. Fundo/borda de um
    // `reveal` vão no filho, que é onde precisam ser recortados junto.
    if node.kind != NodeType::Container
        && !matches!(
            &node.kind,
            NodeType::ProgressBar { .. }
                | NodeType::Slider { .. }
                | NodeType::Reveal { .. }
                | NodeType::Video(_)
                | NodeType::Seekbar(_)
                | NodeType::Flash { .. }
                | NodeType::FileDrop(_)
                | NodeType::SubtitleSample { .. }
        )
    {
        // Um campo de texto pinta fundo e borda no próprio widget (ver
        // `campo_base`): embrulhado aqui, o fundo ficaria atrás do editor.
        let campo = matches!(
            &node.kind,
            NodeType::TextInput { .. } | NodeType::TextArea { .. }
        );
        // Um `button` com `gradient` pinta o fundo no próprio estilo (com
        // hover/disabled); um fundo por trás apareceria cheio no `disabled`.
        let botao_gradiente =
            matches!(&node.kind, NodeType::Button { .. }) && node.gradient().is_some();
        let bg_opt = if campo || botao_gradiente {
            None
        } else {
            background_for(node)
        };
        let br_opt = if campo { None } else { node.border_radius };
        // Fase 11 do plano da linguagem: o mesmo fundo opaco do ancestral, num nó
        // sem borda, raio nem sombra, não muda um pixel — e custa uma caixa
        // pintada por quadro (`PRIMITIVAS.md`, "O que custa num quadro").
        let bg_opt = if fundo_redundante(
            bg_opt,
            fundo_pai,
            br_opt,
            node.border_width,
            node.box_shadow(),
        ) {
            None
        } else {
            bg_opt
        };
        let br_cantos = if campo {
            None
        } else {
            node.border_radius_corners()
        };
        let bw_opt = if campo {
            0.0
        } else {
            node.border_width.unwrap_or(0.0)
        };
        let bc_opt = node.border_color().and_then(parse_hex_color);
        let sombra_opt = if campo {
            None
        } else {
            sombra(node.box_shadow())
        };

        // `GLACIER_NO_PAINT` pula o embrulho inteiro: sem fundo, sem borda,
        // sem raio. É o interruptor que separa "lento por nó" de "lento por
        // área pintada" — ver `crate::perf::sem_pintura`.
        if (bg_opt.is_some() || br_opt.is_some() || bw_opt > 0.0 || sombra_opt.is_some())
            && !crate::perf::sem_pintura()
        {
            // O embrulho herda o tamanho do elemento embrulhado (o `container`
            // do iced nasce dele); só um `width`/`height` declarado manda. Antes
            // ele forçava `Shrink`, e um `column` com fundo cujos filhos enchiam
            // colapsava (a armadilha do `Fill`, `PRIMITIVAS.md`).
            let mut c = container(element);
            if node.width.is_some() {
                c = c.width(parse_length(&node.width));
            }
            if node.height.is_some() {
                c = c.height(parse_length(&node.height));
            }

            if let Some(ax) = parse_alignment(node.align_x()) {
                c = c.align_x(ax);
            }
            if let Some(ay) = parse_alignment(node.align_y()) {
                c = c.align_y(ay);
            }

            c = c.style(move |_theme| container::Style {
                background: bg_opt,
                border: Border {
                    radius: raio_de(br_opt.unwrap_or(0.0), br_cantos),
                    width: bw_opt,
                    color: bc_opt.unwrap_or(Color::TRANSPARENT),
                },
                shadow: sombra_opt.unwrap_or_default(),
                ..Default::default()
            });
            element = c.into();
        }
    }

    // `maxWidth`/`maxHeight`: `Row`/`Column` do iced não capam o próprio
    // tamanho, então qualquer nó que declare um teto é envolto num `container`
    // que limita (inerte fora isso). Antes do `mouse_area`, para a superfície
    // interativa cobrir o elemento já restrito.
    if node.max_width.is_some() || node.max_height.is_some() {
        let mut c = container(element);
        if let Some(mw) = node.max_width {
            c = c.max_width(mw);
        }
        if let Some(mh) = node.max_height {
            c = c.max_height(mh);
        }
        element = c.into();
    }

    // A node with `on_press`, `on_double_click` and/or `cursor` is wrapped in a
    // `mouse_area`: `on_press` fires on mouse-button-down (not release like a
    // `Button`; a finger is the exception, see `crate::toque`) — needed for window drag/resize (`onPress="window:drag"`);
    // `on_double_click` covers e.g. titlebar double-click to maximize; and
    // `cursor` sets the hover pointer (resize arrows on edge handles). Applied
    // last so the whole styled element is the interactive surface.
    if node.on_press().is_some()
        || node.on_double_click().is_some()
        || node.cursor().is_some()
        || node.drag_item_key().is_some()
        || node.hover_key().is_some()
        || node.active_key().is_some()
    {
        // Quem age com o dedo ainda na tela fica no `mouse_area`: mover a janela e a alça de
        // arrasto. O resto dos `on_press` é do `Toque`, que com o dedo espera o soltar.
        let ao_tocar = node
            .on_press()
            .filter(|a| !a.starts_with("window:") && !node.drag_handle);
        if let Some(action) = ao_tocar {
            element = crate::toque::Toque {
                content: element,
                ao_apertar: EngineMessage::UiClick(action.to_string()),
                ao_apertar_duas_vezes: node
                    .on_double_click()
                    .map(|a| EngineMessage::UiClick(a.to_string())),
            }
            .into();
        }
        let mut ma = mouse_area(element);
        // `:hover` num ancestral (Frente 5): entrar e sair gravam o estado, e a
        // reavaliação recolore os descendentes pelo `.gss`.
        if let Some(chave) = node.hover_key() {
            ma = ma.on_enter(EngineMessage::ContextPatch(vec![(
                chave.to_string(),
                "true".to_string(),
            )]));
        }
        // `:active` num ancestral: apertar grava `true`; soltar ou sair, `false`
        // (soltar fora da área não chega ao `mouse_area`, mas sair dela chega
        // antes). O `on_press` do próprio nó, se houver, é posto abaixo e vence —
        // um nó que já é ação de apertar não precisa do estado para recolorir.
        // Um widget interativo DENTRO do nó (um `button`) captura o aperto: o
        // `:active` do ancestral vale para a área que não é de outro widget.
        let mut saida: Vec<(String, String)> = Vec::new();
        if let Some(chave) = node.hover_key() {
            saida.push((chave.to_string(), "false".to_string()));
        }
        if let Some(chave) = node.active_key() {
            ma = ma
                .on_press(EngineMessage::ContextPatch(vec![(
                    chave.to_string(),
                    "true".to_string(),
                )]))
                .on_release(EngineMessage::ContextPatch(vec![(
                    chave.to_string(),
                    "false".to_string(),
                )]));
            saida.push((chave.to_string(), "false".to_string()));
        }
        if !saida.is_empty() {
            ma = ma.on_exit(EngineMessage::ContextPatch(saida));
        }
        if let Some(action) = node.on_press().filter(|_| ao_tocar.is_none()) {
            ma = ma.on_press(EngineMessage::UiClick(action.to_string()));
        }
        if let Some(action) = node.on_double_click().filter(|_| ao_tocar.is_none()) {
            ma = ma.on_double_click(EngineMessage::UiClick(action.to_string()));
        }
        if let Some(interaction) = node.cursor().and_then(cursor_interaction) {
            ma = ma.interaction(interaction);
        } else if node.on_press().is_some() {
            // Quem prende o clique também tem opinião sobre o cursor: `Idle`, não
            // `None`. Com `None`, o `Stack` entrega o cursor às camadas de baixo
            // e o botão direito sobre um diálogo feito no template abria o menu
            // de contexto da tela embaixo dele. O cursor de um filho (o `Pointer`
            // de um botão) continua valendo: o `mouse_area` só usa este quando
            // o conteúdo não tem nenhum.
            ma = ma.interaction(iced::mouse::Interaction::Idle);
        }
        // Drag-and-drop reordering (see `UiNode::drag_*`, hydrated by the
        // for-each expansion of a reorderable list in `eval.rs`): every item of
        // such a list is a valid drop/hover target; only its `dragHandle`
        // descendant also starts the drag on press.
        if let (Some(list), Some(key)) = (node.drag_list(), node.drag_item_key()) {
            ma = ma.on_enter(EngineMessage::DragHover {
                list: list.to_string(),
                key: key.to_string(),
            });
        }
        if node.drag_handle
            && let (Some(list), Some(key), Some(order), Some(on_reorder), Some(reorder_key)) = (
                node.drag_list(),
                node.drag_item_key(),
                node.drag_order(),
                node.drag_on_reorder(),
                node.drag_reorder_key(),
            )
        {
            ma = ma.on_press(EngineMessage::DragStart {
                list: list.to_string(),
                reorder_key: reorder_key.to_string(),
                on_reorder: on_reorder.to_string(),
                order: order.to_vec(),
                key: key.to_string(),
            });
        }
        element = ma.into();
    }

    // `tooltip="..."` — envolve por último, DEPOIS do mouse_area acima, para o
    // balão reagir ao hover sobre a superfície interativa inteira (não só o
    // conteúdo visual). Sem `.style()` explícito: `container::dark` é um
    // helper embutido do iced, independente do tema ativo (fundo quase preto +
    // texto branco) — não precisa de fiação nova com o `theme.json` do app
    // pra ficar legível em qualquer paleta.
    // `QWhatsThis` (Onda 13): com o modo pegajoso ligado (`__whatsthis`), um nó
    // com `whats_this=` mostra ESSA ajuda em vez do `tooltip=` transiente. Sem
    // o modo, ou sem `whats_this`, é o balão de sempre.
    let modo_whats = context.is_truthy("__whatsthis");
    let tip_efetiva: Option<String> = if modo_whats {
        node.whats_this()
            .map(|s| format!("?  {s}"))
            .or_else(|| node.tooltip().map(str::to_string))
    } else {
        node.tooltip().map(str::to_string)
    };
    if let Some(tip) = tip_efetiva.filter(|s| !s.trim().is_empty()) {
        let position = match node.tooltip_position() {
            Some("bottom") => TooltipPosition::Bottom,
            Some("left") => TooltipPosition::Left,
            Some("follow") | Some("follow_cursor") | Some("cursor") => {
                TooltipPosition::FollowCursor
            }
            Some("top") => TooltipPosition::Top,
            _ => TooltipPosition::Right,
        };
        let label = container(text(tip).size(12))
            .padding([4, 8])
            .style(container::dark);
        let mut balao = Tooltip::new(element, label, position).gap(6);
        if let Some(atraso) = node.tooltip_delay().and_then(parse_duracao) {
            balao = balao.delay(atraso);
        }
        element = balao.into();
    }

    // Um `container: true` diz ao motor quando o tamanho dele muda um `@container`.
    if let Some(marca) = node.container() {
        element = crate::container::Sensor::new(element, marca, context).into();
    }

    // `glacier test --layout`: embrulha cada nó num medidor que anota o tamanho
    // que o layout lhe deu (só com a medição ligada; fora dela, um `bool`).
    #[cfg(not(target_arch = "wasm32"))]
    if crate::medida::ativo() {
        element = crate::medida::Medidor::new(element, node.node_id).into();
    }

    if node.invisivel {
        return crate::escondido::Escondido::new(element).into();
    }
    element
}

/// O raio de uma borda: os quatro cantos do `border_radius = "0 6 6 0"` quando
/// existem, senão o raio único nos quatro.
/// A pintura de um botão com cor própria (`color`/`gradient` do `.gss`):
/// fundo, rótulo, borda e os overlays de `:hover`/`:active`/`:disabled`. É
/// do `button` e também do gatilho de um `menu` com `class` (o split button
/// do `dropdownbutton`), que assim fica igual a um botão do app. `raio`
/// substitui o do nó — as metades do split button arredondam só por fora.
#[derive(Clone)]
struct PinturaBotao {
    col: Color,
    gradiente: Option<Gradient>,
    hover: Option<crate::stylesheet::StyleRule>,
    active: Option<crate::stylesheet::StyleRule>,
    disabled: Option<crate::stylesheet::StyleRule>,
    rotulo: Color,
    raio: iced::border::Radius,
    raio_fixo: bool,
    borda: f32,
    cor_borda: Color,
}

impl PinturaBotao {
    fn de(
        node: &UiNode,
        col: Color,
        gradiente: Option<Gradient>,
        raio: Option<iced::border::Radius>,
    ) -> Self {
        Self {
            col,
            gradiente,
            hover: node.hover_style().cloned(),
            active: node.active_style().cloned(),
            disabled: node.disabled_style().cloned(),
            // Cor do rótulo: `text_color` da classe, senão branco (default
            // histórico). O `color` do botão é o fundo.
            rotulo: node
                .text_color()
                .and_then(parse_hex_color)
                .unwrap_or(Color::WHITE),
            raio_fixo: raio.is_some(),
            raio: raio.unwrap_or_else(|| {
                raio_de(
                    node.border_radius.unwrap_or(0.0),
                    node.border_radius_corners(),
                )
            }),
            borda: node.border_width.unwrap_or(0.0),
            cor_borda: node
                .border_color()
                .and_then(parse_hex_color)
                .unwrap_or(Color::TRANSPARENT),
        }
    }

    fn estilo(&self, status: button::Status) -> button::Style {
        use iced::widget::button::Status;
        let col = self.col;
        // Overlays por pseudo-estado, já resolvidos em `eval.rs`; `None`
        // quando o `.gss` não declara aquele estado — cai no auto-derive
        // (±10% de luminância) ou, para `disabled`, 50% de alfa.
        let overlay = match status {
            Status::Hovered => self.hover.as_ref(),
            Status::Pressed => self.active.as_ref(),
            Status::Disabled => self.disabled.as_ref(),
            Status::Active => None,
        };
        let overlay_bg = overlay
            .and_then(|r| r.gradient.as_deref())
            .and_then(parse_gradient)
            .or_else(|| {
                overlay
                    .and_then(|r| r.background.as_deref())
                    .and_then(parse_hex_color)
                    .map(|c| {
                        Gradient::Linear(
                            Linear::new(Radians(0.0)).add_stop(0.0, c).add_stop(1.0, c),
                        )
                    })
            });
        let background = if let Some(g) = overlay_bg {
            Background::Gradient(g)
        } else if let Some(g) = self.gradiente {
            Background::Gradient(match status {
                Status::Hovered => map_gradient(g, |c| Color {
                    r: (c.r * 1.1).min(1.0),
                    g: (c.g * 1.1).min(1.0),
                    b: (c.b * 1.1).min(1.0),
                    a: c.a,
                }),
                Status::Pressed => map_gradient(g, |c| Color {
                    r: c.r * 0.9,
                    g: c.g * 0.9,
                    b: c.b * 0.9,
                    a: c.a,
                }),
                Status::Disabled => map_gradient(g, |c| Color { a: c.a * 0.5, ..c }),
                Status::Active => g,
            })
        } else {
            Background::Color(match status {
                Status::Hovered => Color {
                    r: (col.r * 1.1).min(1.0),
                    g: (col.g * 1.1).min(1.0),
                    b: (col.b * 1.1).min(1.0),
                    a: col.a,
                },
                Status::Pressed => Color {
                    r: (col.r * 0.9).min(1.0),
                    g: (col.g * 0.9).min(1.0),
                    b: (col.b * 0.9).min(1.0),
                    a: col.a,
                },
                Status::Disabled => Color {
                    a: col.a * 0.5,
                    ..col
                },
                Status::Active => col,
            })
        };
        let text_color = overlay
            .and_then(|r| r.text_color.as_deref())
            .and_then(parse_hex_color)
            .unwrap_or(self.rotulo);
        let radius = match overlay.and_then(|r| r.border_radius) {
            Some(r) if !self.raio_fixo => iced::border::Radius::new(r),
            _ => self.raio,
        };
        let width = overlay.and_then(|r| r.border_width).unwrap_or(self.borda);
        let border_color = overlay
            .and_then(|r| r.border_color.as_deref())
            .and_then(parse_hex_color)
            .unwrap_or(self.cor_borda);
        button::Style {
            background: Some(background),
            text_color,
            border: Border {
                radius,
                width,
                color: border_color,
            },
            shadow: iced::Shadow::default(),
            snap: false,
        }
    }
}

pub(crate) fn raio_de(uniforme: f32, cantos: Option<[f32; 4]>) -> iced::border::Radius {
    match cantos {
        Some([top_left, top_right, bottom_right, bottom_left]) => iced::border::Radius {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        },
        None => iced::border::Radius::new(uniforme),
    }
}

/// O estilo do gatilho de um `menu`: `primary`/`secondary` são os botões do
/// tema; sem variante, o chapado da `menubar` (transparente, cinza no hover).
/// `raio` é por canto — é o que deixa as duas metades de um split button
/// arredondarem só por fora.
fn estilo_gatilho_menu(
    variante: Option<&str>,
    raio: iced::border::Radius,
    theme: &iced::Theme,
    status: button::Status,
) -> button::Style {
    let base = match variante {
        Some("primary") => button::primary(theme, status),
        Some("secondary") => button::secondary(theme, status),
        _ => {
            let pal = theme.extended_palette();
            let bg = match status {
                button::Status::Hovered | button::Status::Pressed => pal.background.weak.color,
                _ => Color::TRANSPARENT,
            };
            button::Style {
                background: Some(Background::Color(bg)),
                text_color: pal.background.base.text,
                ..button::Style::default()
            }
        }
    };
    button::Style {
        border: Border {
            radius: raio,
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..base
    }
}

/// Uma duração escrita no markup: `"600ms"`, `"1.5s"`, ou um número puro, que
/// vale **milissegundos** — a convenção dos atributos de tempo do motor
/// (`delay` do `delaybutton`, `duration` do `reveal`). Espaço entre o número e
/// a unidade é aceito (`"3 s"`). Qualquer outra coisa (negativo, unidade
/// desconhecida, vazio) é `None`, e quem chama mantém o seu default.
pub fn parse_duracao(s: &str) -> Option<std::time::Duration> {
    let s = s.trim().to_ascii_lowercase();
    let (numero, fator_ms) = if let Some(n) = s.strip_suffix("ms") {
        (n, 1.0)
    } else if let Some(n) = s.strip_suffix('s') {
        (n, 1000.0)
    } else {
        (s.as_str(), 1.0)
    };
    let valor: f64 = numero.trim().parse().ok()?;
    (valor.is_finite() && valor >= 0.0)
        .then(|| std::time::Duration::from_secs_f64(valor * fator_ms / 1000.0))
}

/// Maps a `cursor="…"` value to an [`iced::mouse::Interaction`]. Covers the
/// common pointers plus the window-resize arrows used by borderless titlebars.
/// Returns `None` for unknown names (the default cursor is kept).
fn cursor_interaction(name: &str) -> Option<iced::mouse::Interaction> {
    // Not glob-importing the variants: `Interaction::None` would shadow
    // `Option::None` below.
    use iced::mouse::Interaction::{
        Crosshair, Grab, Grabbing, Help, Hidden, Idle, Move, NotAllowed, Pointer, Progress,
        ResizingDiagonallyDown, ResizingDiagonallyUp, ResizingHorizontally, ResizingVertically,
        Text, Wait,
    };
    Some(match name.trim().to_ascii_lowercase().as_str() {
        "pointer" | "hand" => Pointer,
        "default" | "arrow" => Idle,
        "text" => Text,
        "grab" => Grab,
        "grabbing" => Grabbing,
        "move" | "all-scroll" => Move,
        "crosshair" => Crosshair,
        "wait" => Wait,
        "progress" => Progress,
        "help" => Help,
        "not-allowed" | "no-drop" => NotAllowed,
        "none" | "hidden" => Hidden,
        // Window-resize handles (compass + axis aliases).
        "resize-h" | "ew" | "ew-resize" | "e" | "w" | "col-resize" => ResizingHorizontally,
        "resize-v" | "ns" | "ns-resize" | "n" | "s" | "row-resize" => ResizingVertically,
        "resize-ne" | "ne" | "sw" | "nesw" | "nesw-resize" => ResizingDiagonallyUp,
        "nw" | "nwse" => ResizingDiagonallyDown,
        _ => return None,
    })
}

#[cfg(test)]
mod length_tests {
    use super::{
        CalView, Instante, aplica_mascara, cursor_remascarado, days_from_civil, dia_da_semana,
        dias_no_mes, extrai_cru, iso_ymd, janela_paginas, parse_length,
    };
    use iced::Length;

    use super::janela_visivel;

    // --- virtualização: a janela visível (0.77) --------------------------
    //
    // A aritmética é curta e cheia de canto: rolagem no topo, no fim, além do
    // fim (a lista encolheu e o deslocamento guardado não acompanhou) e lista
    // que já cabe inteira. É a única parte da virtualização que erra em
    // silêncio — ou estoura um `usize` —, então é a que tem teste.

    /// No topo: não pula nada, e mostra o que cabe mais a margem.
    #[test]
    fn janela_no_topo() {
        // 100 itens de 50px, área de 500px → 10 na tela, +1 de borda, +margem.
        let (pular, quantos) = janela_visivel(100, 50.0, 0.0, 500.0, 3).unwrap();
        assert_eq!(pular, 0);
        assert_eq!(quantos, 17, "10 na tela + 1 de borda + 2x3 de margem");
    }

    /// Rolado até o meio: pula o que passou, menos a margem de cima.
    #[test]
    fn janela_no_meio() {
        let (pular, quantos) = janela_visivel(100, 50.0, 1000.0, 500.0, 3).unwrap();
        assert_eq!(pular, 17, "item 20 no topo da tela, menos 3 de margem");
        assert_eq!(quantos, 17);
    }

    /// No fim da lista, `quantos` encolhe em vez de passar do total.
    #[test]
    fn janela_no_fim_nao_passa_do_total() {
        let (pular, quantos) = janela_visivel(100, 50.0, 4750.0, 500.0, 3).unwrap();
        assert!(pular + quantos <= 100, "{pular}+{quantos} passou de 100");
        assert_eq!(pular + quantos, 100, "chega até a última linha");
    }

    /// **Regressão**: deslocamento maior que a lista inteira — ela encolheu (um
    /// filtro, um item removido) e a rolagem guardada ficou para trás. Sem o
    /// `min` antes da subtração isto estourava o `usize`, e o app caía ao
    /// filtrar uma lista rolada até o fim.
    #[test]
    fn janela_com_deslocamento_alem_do_fim() {
        // A lista toda cabe: nenhum item fica de fora.
        assert_eq!(janela_visivel(10, 50.0, 99_999.0, 500.0, 3), None);
        // Não cabe: a última janela inteira, e não só os últimos itens.
        let fim = janela_visivel(30, 50.0, 99_999.0, 500.0, 3);
        assert_eq!(fim, Some((13, 17)));
    }

    /// Uma lista que já cabe inteira na tela não vira janela: ali a
    /// virtualização só acrescentaria dois vãos e nenhum ganho.
    #[test]
    fn lista_que_cabe_inteira_nao_virtualiza() {
        assert_eq!(janela_visivel(5, 50.0, 0.0, 500.0, 3), None);
    }

    /// Entradas degeneradas saem pelo lado seguro: renderiza tudo.
    #[test]
    fn entradas_degeneradas_nao_virtualizam() {
        assert_eq!(janela_visivel(0, 50.0, 0.0, 500.0, 3), None, "lista vazia");
        assert_eq!(janela_visivel(100, 0.0, 0.0, 500.0, 3), None, "passo zero");
        assert_eq!(
            janela_visivel(100, -5.0, 0.0, 500.0, 3),
            None,
            "passo negativo"
        );
        assert_eq!(janela_visivel(100, 50.0, 0.0, 0.0, 3), None, "sem altura");
        assert_eq!(janela_visivel(100, f32::NAN, 0.0, 500.0, 3), None, "NaN");
    }

    /// Deslocamento negativo (o iced dá isso no efeito elástico de borda) conta
    /// como topo, não como pular "menos um".
    #[test]
    fn deslocamento_negativo_conta_como_topo() {
        assert_eq!(janela_visivel(100, 50.0, -80.0, 500.0, 3).unwrap().0, 0);
    }

    fn len(s: &str) -> Length {
        parse_length(&Some(s.to_string()))
    }

    #[test]
    fn keywords_and_case() {
        assert_eq!(len("fill"), Length::Fill);
        assert_eq!(len("FILL"), Length::Fill);
        assert_eq!(len("Shrink"), Length::Shrink);
        assert_eq!(parse_length(&None), Length::Shrink);
    }

    #[test]
    fn fixed_px() {
        assert_eq!(len("640"), Length::Fixed(640.0));
        assert_eq!(len("  34 "), Length::Fixed(34.0));
    }

    #[test]
    fn fill_portion_weights() {
        assert_eq!(len("fill 2"), Length::FillPortion(2));
        assert_eq!(len("fill-3"), Length::FillPortion(3));
        assert_eq!(len("FILL 4"), Length::FillPortion(4));
        // `fill 0` não faz sentido; normaliza para 1 (== Fill).
        assert_eq!(len("fill 0"), Length::FillPortion(1));
    }

    #[test]
    fn garbage_falls_back_to_shrink() {
        assert_eq!(len("wibble"), Length::Shrink);
    }

    // --- Paginação e máscara: a aritmética da Onda 4 -------------------------

    /// A janela anda com a página, mas **gruda nas pontas**: perto do começo
    /// não sai de 1, perto do fim não passa do total. Sem isso, estar na
    /// página 1 mostraria `3 4 5 6 7`, com o atual fora do quadro.
    #[test]
    fn janela_de_paginas_anda_e_gruda_nas_pontas() {
        let v = |p, t, w| janela_paginas(p, t, w).collect::<Vec<_>>();
        assert_eq!(v(1, 20, 5), vec![1, 2, 3, 4, 5]);
        assert_eq!(v(2, 20, 5), vec![1, 2, 3, 4, 5]);
        assert_eq!(v(10, 20, 5), vec![8, 9, 10, 11, 12]);
        assert_eq!(v(19, 20, 5), vec![16, 17, 18, 19, 20]);
        assert_eq!(v(20, 20, 5), vec![16, 17, 18, 19, 20]);
        // Lista menor que a janela: aparece inteira, sem vãos.
        assert_eq!(v(2, 3, 5), vec![1, 2, 3]);
        assert_eq!(v(1, 1, 5), vec![1]);
    }

    /// A máscara é função pura da string, nos dois sentidos — é isso que fez o
    /// `MaskedInput` ser primitiva em vez de builtin.
    #[test]
    fn mascara_vai_e_volta() {
        let cpf = "###.###.###-##";
        assert_eq!(aplica_mascara("12345678901", cpf), "123.456.789-01");
        // O separador entra ANTES do dado seguinte, nunca pendurado no fim:
        // um "123." faria o cursor parecer estar no lugar errado.
        assert_eq!(aplica_mascara("123", cpf), "123");
        assert_eq!(aplica_mascara("1234", cpf), "123.4");
        assert_eq!(aplica_mascara("", cpf), "");
        // Sobra de dado não estoura a máscara.
        assert_eq!(aplica_mascara("123456789012345", cpf), "123.456.789-01");

        // A volta: o que chega do `on_input` vem com os separadores dentro.
        assert_eq!(extrai_cru("123.456.789-01", cpf), "12345678901");
        assert_eq!(extrai_cru("abc123", cpf), "123");
        // Máscara mista (placa Mercosul): letra onde é letra, dígito onde é
        // dígito — filtrar só por "não é dígito" erraria aqui.
        assert_eq!(extrai_cru("brA1b23", "AAA#*##"), "BRA1B23");
        assert_eq!(aplica_mascara("BRA1B23", "AAA#*##"), "BRA1B23");
    }

    /// A digitação normal e o apagar no **fim** — que é onde se digita — não
    /// precisam de nenhum caso especial, porque a máscara nunca deixa um
    /// separador pendurado. Ver a nota acima de `extrai_cru`.
    #[test]
    fn digitar_e_apagar_no_fim_nao_precisam_de_caso_especial() {
        let cpf = "###.###.###-##";
        // Digitar: o dígito entra e o separador aparece junto com o próximo.
        assert_eq!(aplica_mascara(&extrai_cru("1234", cpf), cpf), "123.4");
        // Apagar no fim: o texto exibido nunca termina em separador, então
        // cada backspace remove mesmo um caractere do cru.
        assert_eq!(extrai_cru("123.4", cpf), "1234");
        assert_eq!(extrai_cru("123.", cpf), "123");
        assert_eq!(extrai_cru("12", cpf), "12");
        assert_eq!(aplica_mascara("123", cpf), "123");
    }

    /// O `iced` de mentira: aplica uma tecla ao texto exibido do jeito que ele
    /// aplica (edita a string que mostra e anda um caractere), e devolve o que
    /// o campo mostra e onde o cursor fica **depois** da remascaração. É o laço
    /// inteiro do `MaskedInput` em quatro linhas.
    fn tecla(estado: (String, usize), c: char, mascara: &str) -> (String, usize) {
        let (exibido, cursor) = estado;
        let chars: Vec<char> = exibido.chars().collect();
        let digitado: String = chars[..cursor]
            .iter()
            .chain(std::iter::once(&c))
            .chain(chars[cursor..].iter())
            .collect();
        let novo = aplica_mascara(&extrai_cru(&digitado, mascara), mascara);
        (novo, cursor_remascarado(&exibido, &digitado, mascara))
    }

    /// Digitar do começo ao fim, sem olhar para a tela: o cursor tem de ficar
    /// **depois** do último caractere a cada tecla, inclusive nas teclas que
    /// fazem a máscara crescer dois caracteres de uma vez (o dígito mais o
    /// separador que entra na frente dele).
    ///
    /// Sem recolocar o cursor, o `iced` o deixa uma casa atrás em cada troca de
    /// subdivisão — e daí em diante cada dígito entra antes do anterior, o que
    /// embaralha o valor de quem digita sem conferir a tela.
    #[test]
    fn cursor_fica_no_fim_ao_atravessar_um_separador() {
        let cpf = "###.###.###-##";
        let mut estado = (String::new(), 0);
        for c in "12345678901".chars() {
            estado = tecla(estado, c, cpf);
            assert_eq!(
                estado.1,
                estado.0.chars().count(),
                "cursor fora do fim em {:?}",
                estado.0
            );
        }
        assert_eq!(estado.0, "123.456.789-01");

        // A prova do embaralhamento: é exatamente a tecla que atravessa o
        // separador que o `iced` erraria (ele diria 4, o texto tem 5).
        assert_eq!(cursor_remascarado("123", "1234", cpf), 5);
        assert_eq!(cursor_remascarado("123.456", "123.4567", cpf), 9);
        // Máscara com dois literais seguidos: o cursor pula os dois.
        assert_eq!(cursor_remascarado("12", "123", "## - ##"), 6);
    }

    /// O mesmo laço nas outras máscaras que os exemplos usam — a mista da placa
    /// (onde o separador é a mudança de tipo, não um símbolo) e a do telefone,
    /// que começa com literais.
    #[test]
    fn cursor_no_fim_tambem_nas_mascaras_com_literal_na_frente() {
        for (mascara, digitos, esperado) in [
            ("(##) #####-####", "11987654321", "(11) 98765-4321"),
            ("AAA#*##", "BRA1B23", "BRA1B23"),
            ("##/##/####", "01022026", "01/02/2026"),
        ] {
            let mut estado = (String::new(), 0);
            for c in digitos.chars() {
                estado = tecla(estado, c, mascara);
                assert_eq!(
                    estado.1,
                    estado.0.chars().count(),
                    "cursor fora do fim em {:?} ({mascara})",
                    estado.0
                );
            }
            assert_eq!(estado.0, esperado);
        }
    }

    /// Apagar e corrigir no meio: o cursor fica onde a edição aconteceu, não
    /// salta para o fim — quem clicou no meio para trocar um dígito continua
    /// no meio.
    #[test]
    fn cursor_acompanha_a_edicao_no_meio() {
        let cpf = "###.###.###-##";
        // Backspace no fim: o cursor volta um, no fim do que sobrou.
        assert_eq!(cursor_remascarado("123.45", "123.4", cpf), 5);
        // Backspace sobre o SEPARADOR: o cru não muda (a nota acima de
        // `render_pagination` explica por quê), e o cursor fica antes dele — a
        // tecla seguinte apaga o dígito de verdade.
        assert_eq!(cursor_remascarado("123.4", "1234", cpf), 3);
        // Trocar um dígito no meio: o cursor para logo depois do que entrou.
        assert_eq!(cursor_remascarado("123.456", "1293.456", cpf), 3);
        // Colar o CPF inteiro de uma vez: o cursor vai para o fim.
        assert_eq!(
            cursor_remascarado("", "123.456.789-01", cpf),
            "123.456.789-01".chars().count()
        );
    }

    // --- O calendário: dia da semana, mês visível e a leitura de uma data ----

    /// `days_from_civil` contra âncoras conhecidas — a época, o bug do ano 2000
    /// (que é bissexto) e 1900 (que não é). Errar isto desloca a grade inteira
    /// de um mês em silêncio, que é o pior modo de falha possível para um
    /// calendário.
    #[test]
    fn days_from_civil_bate_com_as_ancoras() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(1969, 12, 31), -1);
        assert_eq!(days_from_civil(2000, 3, 1), 11017);
        // 2000 é bissexto (múltiplo de 400) e 1900 não é (século sem 400):
        // a diferença entre 28/02 e 01/03 prova as duas regras.
        assert_eq!(
            days_from_civil(2000, 3, 1) - days_from_civil(2000, 2, 28),
            2
        );
        assert_eq!(
            days_from_civil(1900, 3, 1) - days_from_civil(1900, 2, 28),
            1
        );
    }

    /// 0 = domingo. 1970-01-01 foi quinta (4); 2026-09-01 é terça (2).
    #[test]
    fn dia_da_semana_conta_do_domingo() {
        assert_eq!(dia_da_semana(1970, 1, 1), 4);
        assert_eq!(dia_da_semana(2026, 9, 1), 2);
        assert_eq!(dia_da_semana(2026, 9, 6), 0);
        assert_eq!(dia_da_semana(2024, 2, 29), 4);
    }

    /// `iso_ymd` distingue "sem data" de "data inválida" de uma data de
    /// verdade — a diferença que o `Instante` apaga de propósito (lá o vazio
    /// vira 2000-01-01) e que aqui decide se alguma célula acende.
    #[test]
    fn iso_ymd_devolve_none_para_o_que_nao_e_data() {
        assert_eq!(iso_ymd("2026-09-01"), Some((2026, 9, 1)));
        assert_eq!(iso_ymd("  2026-09-01  "), Some((2026, 9, 1)));
        // A hora de um `datetimeedit` gravando a mesma chave não pode
        // apagar o realce do dia.
        assert_eq!(iso_ymd("2026-09-01 13:45"), Some((2026, 9, 1)));
        // `YYYY-MM` e `YYYY` completam com 1 — é o que o modo mês/ano grava.
        assert_eq!(iso_ymd("2026-09"), Some((2026, 9, 1)));
        assert_eq!(iso_ymd("2026"), Some((2026, 1, 1)));
        assert_eq!(iso_ymd(""), None);
        assert_eq!(iso_ymd("   "), None);
        assert_eq!(iso_ymd("ontem"), None);
    }

    /// O mês visível vai e volta pela chave `__cal_<chave>`, e o parse é
    /// tolerante: o que faltar cai no default recebido, para uma chave semeada
    /// à mão nunca desenhar quebrado.
    #[test]
    fn calview_serializa_e_tolera_lixo() {
        let v = CalView {
            ano: 2026,
            mes: 9,
            nivel: 'M',
        };
        assert_eq!(v.serializa(), "2026-09|M");

        let lido = CalView::parse(Some(&"2026-09|M".to_string()), 2000, 1, 'd');
        assert_eq!((lido.ano, lido.mes, lido.nivel), (2026, 9, 'M'));

        // Sem nível: fica o default do chamador (o `mode` da tag).
        let sem_nivel = CalView::parse(Some(&"2030-12".to_string()), 2000, 1, 'y');
        assert_eq!(
            (sem_nivel.ano, sem_nivel.mes, sem_nivel.nivel),
            (2030, 12, 'y')
        );

        // Nada, lixo e um nível que não existe caem todos no default.
        for bruto in ["", "   ", "|x"] {
            let d = CalView::parse(Some(&bruto.to_string()), 2026, 9, 'd');
            assert_eq!((d.ano, d.mes, d.nivel), (2026, 9, 'd'), "bruto={bruto:?}");
        }
        let nenhum = CalView::parse(None, 2026, 9, 'd');
        assert_eq!((nenhum.ano, nenhum.mes, nenhum.nivel), (2026, 9, 'd'));

        // Mês fora da faixa é preso, não propagado: um `13` não pode virar
        // índice de um vetor de doze nomes.
        let preso = CalView::parse(Some(&"2026-13|d".to_string()), 2000, 1, 'd');
        assert_eq!(preso.mes, 12);
    }

    // --- Instante: a aritmética de seção do `datetimeedit` -----------------

    #[test]
    fn instante_le_as_tres_formas() {
        let so_data = Instante::parse("2026-09-01");
        assert_eq!((so_data.ano, so_data.mes, so_data.dia), (2026, 9, 1));

        let so_hora = Instante::parse("13:45:02");
        assert_eq!((so_hora.hora, so_hora.min, so_hora.seg), (13, 45, 2));

        let ambos = Instante::parse("2026-09-01 09:30");
        assert_eq!((ambos.ano, ambos.mes, ambos.dia), (2026, 9, 1));
        assert_eq!((ambos.hora, ambos.min), (9, 30));

        // E o `T` do ISO 8601 separa igual ao espaço.
        assert_eq!(Instante::parse("2026-09-01T07:05").hora, 7);
    }

    #[test]
    fn instante_tolera_lixo_em_vez_de_quebrar() {
        // Um campo que ainda não foi semeado não pode renderizar quebrado.
        let vazio = Instante::parse("");
        assert_eq!(vazio.serializa(true, true, false), "2000-01-01 00:00");
        // Fora de faixa satura em vez de propagar.
        let absurdo = Instante::parse("2026-99-99 77:88:99");
        assert_eq!(absurdo.serializa(true, true, true), "2026-12-31 23:59:59");
    }

    #[test]
    fn instante_vira_dentro_da_secao_sem_carregar() {
        // O ponto do "editar por seção": mexer no minuto NÃO empurra a hora.
        let meia = Instante::parse("09:59");
        assert_eq!(meia.passo("m", 1).serializa(false, true, false), "09:00");
        assert_eq!(meia.passo("h", 1).serializa(false, true, false), "10:59");

        // E vira nos dois sentidos.
        let zero = Instante::parse("00:00");
        assert_eq!(zero.passo("h", -1).serializa(false, true, false), "23:00");
        assert_eq!(zero.passo("m", -1).serializa(false, true, false), "00:59");
    }

    #[test]
    fn instante_respeita_o_calendario() {
        // Dia vira dentro do mês: 30 de abril + 1 volta para o dia 1.
        let abril = Instante::parse("2026-04-30");
        assert_eq!(
            abril.passo("d", 1).serializa(true, false, false),
            "2026-04-01"
        );

        // Trocar de mês satura o dia — 31 de janeiro vira 28 em fevereiro…
        let jan31 = Instante::parse("2026-01-31");
        assert_eq!(
            jan31.passo("M", 1).serializa(true, false, false),
            "2026-02-28"
        );
        // …e 29 num ano bissexto.
        let jan31_bis = Instante::parse("2024-01-31");
        assert_eq!(
            jan31_bis.passo("M", 1).serializa(true, false, false),
            "2024-02-29"
        );

        // A regra do século: 1900 não é bissexto, 2000 é.
        assert_eq!(dias_no_mes(1900, 2), 28);
        assert_eq!(dias_no_mes(2000, 2), 29);

        // Mês vira 12 -> 1 sem mexer no ano (seção é seção).
        let dez = Instante::parse("2026-12-05");
        assert_eq!(
            dez.passo("M", 1).serializa(true, false, false),
            "2026-01-05"
        );
        // O ano é a exceção: satura, porque virar 9999 -> 1 nunca é o desejado.
        let fim = Instante::parse("9999-06-01");
        assert_eq!(
            fim.passo("y", 1).serializa(true, false, false),
            "9999-06-01"
        );
    }

    #[test]
    fn instante_serializa_sempre_em_iso() {
        // A ordem de exibição (`format="br"`) não toca no que é gravado.
        let i = Instante::parse("2026-09-01 13:45:02");
        assert_eq!(i.serializa(true, false, false), "2026-09-01");
        assert_eq!(i.serializa(false, true, false), "13:45");
        assert_eq!(i.serializa(false, true, true), "13:45:02");
        assert_eq!(i.serializa(true, true, true), "2026-09-01 13:45:02");
    }
}

#[cfg(test)]
mod testes_onda6 {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_ordem_cabe_numa_chave_so() {
        let o = Ordem::parse(Some(&"uso desc".to_string()));
        assert_eq!((o.campo.as_str(), o.desc), ("uso", true));
        assert!(!Ordem::parse(Some(&"nome".to_string())).desc);
        assert_eq!(Ordem::parse(None).campo, "");
    }

    #[test]
    fn clicar_alterna_a_direcao_e_recomeca_noutra_coluna() {
        let o = Ordem::parse(Some(&"nome asc".to_string()));
        // Mesma coluna: inverte.
        assert!(o.ao_clicar("nome").desc);
        // Outra coluna: sempre crescente — uma coluna nova nascer invertida é
        // a surpresa que esta regra evita.
        assert!(!o.ao_clicar("uso").desc);
        assert!(!o.ao_clicar("nome").ao_clicar("nome").desc);
    }

    #[test]
    fn ordenar_numero_e_numerico_nao_lexicografico() {
        // O bug de tabela mais clássico que existe: `"10"` antes de `"9"`.
        let mut linhas = vec![json!({"n": "9"}), json!({"n": "10"}), json!({"n": "2"})];
        ordena(&mut linhas, "n", false);
        let vistos: Vec<String> = linhas.iter().map(|l| celula_texto(l, "n")).collect();
        assert_eq!(vistos, vec!["2", "9", "10"]);
    }

    #[test]
    fn ordenar_texto_ignora_caixa_e_acento() {
        let mut linhas = vec![
            json!({"c": "Ávila"}),
            json!({"c": "abel"}),
            json!({"c": "Zeta"}),
        ];
        ordena(&mut linhas, "c", false);
        let vistos: Vec<String> = linhas.iter().map(|l| celula_texto(l, "c")).collect();
        assert_eq!(vistos, vec!["abel", "Ávila", "Zeta"]);
    }

    #[test]
    fn a_identidade_da_linha_cai_em_cascata() {
        let colunas = vec![Coluna {
            campo: "nome".into(),
            rotulo: "Nome".into(),
            trilha: crate::grid::Trilha::Auto,
            align: iced::alignment::Horizontal::Left,
        }];
        assert_eq!(
            identidade_linha(&json!({"id": "api", "nome": "API"}), &colunas, 3),
            "api"
        );
        // Sem `id`, a primeira coluna — uma tabela montada de um CSV não tem id.
        assert_eq!(
            identidade_linha(&json!({"nome": "API"}), &colunas, 3),
            "API"
        );
        // Sem nem isso, o índice.
        assert_eq!(identidade_linha(&json!({}), &colunas, 3), "3");
    }

    #[test]
    fn a_coluna_le_largura_e_alinhamento_do_json() {
        let c = Coluna::from_json(&json!({"key":"uso","label":"Uso","width":"80","align":"right"}));
        assert_eq!((c.campo.as_str(), c.rotulo.as_str()), ("uso", "Uso"));
        assert_eq!(c.trilha, crate::grid::Trilha::Fixa(80.0));
        assert_eq!(c.align, iced::alignment::Horizontal::Right);

        // Uma string solta é chave e rótulo ao mesmo tempo.
        let c = Coluna::from_json(&json!("nome"));
        assert_eq!((c.campo.as_str(), c.rotulo.as_str()), ("nome", "nome"));
        assert_eq!(c.trilha, crate::grid::Trilha::Auto);
    }

    /// A árvore desce só nos nós abertos, e a identidade de um nó é o CAMINHO —
    /// o que faz um `id` repetido em ramos diferentes não colidir.
    #[test]
    fn a_arvore_achata_so_o_que_esta_aberto() {
        let arvore = vec![json!({
            "id": "raiz", "label": "raiz",
            "items": [
                { "id": "src", "label": "src", "items": [ { "id": "main.rs", "label": "main.rs" } ] },
                { "id": "README.md", "label": "README.md" }
            ]
        })];

        // Nada aberto: só a raiz.
        let mut planos = Vec::new();
        achata_arvore(&arvore, "", 0, "", &mut planos);
        assert_eq!(planos.len(), 1);
        assert_eq!(planos[0].caminho, "raiz");
        assert!(planos[0].tem_filhos && !planos[0].aberto);

        // Raiz aberta: dois filhos, um nível abaixo.
        let mut planos = Vec::new();
        achata_arvore(&arvore, "", 0, "raiz", &mut planos);
        let caminhos: Vec<&str> = planos.iter().map(|p| p.caminho.as_str()).collect();
        assert_eq!(caminhos, vec!["raiz", "raiz/src", "raiz/README.md"]);
        assert_eq!(planos[1].nivel, 1);

        // Duas seções abertas ao mesmo tempo — o conjunto nomeado que o
        // `contains` (0.84) destrancou, e a razão de o TreeView nunca ter
        // estado preso ao "estado por instância".
        let mut planos = Vec::new();
        achata_arvore(&arvore, "", 0, "raiz,raiz/src", &mut planos);
        let caminhos: Vec<&str> = planos.iter().map(|p| p.caminho.as_str()).collect();
        assert_eq!(
            caminhos,
            vec!["raiz", "raiz/src", "raiz/src/main.rs", "raiz/README.md"]
        );
    }
}

#[cfg(test)]
mod fonte_tests {
    use super::*;

    /// `bold` muda só o peso: a família do `font` da regra sobrevive (antes o
    /// negrito montava `Font { weight: Bold, ..Default }` e caía na sans).
    #[test]
    fn negrito_mantem_a_familia_do_font() {
        let familia = crate::fonts::register_family("Fonte Teste Negrito");
        let f = fonte_completa(Some("Fonte Teste Negrito"), true, None, false).unwrap();
        assert_eq!(f.family, familia.family);
        assert_eq!(f.weight, iced::font::Weight::Bold);
    }

    /// Sem `font` na regra, o negrito parte da fonte padrão do app.
    #[test]
    fn negrito_sem_font_parte_da_padrao() {
        let f = fonte_completa(None, true, None, false).unwrap();
        assert_eq!(f.family, crate::fonts::default_font().family);
        assert_eq!(f.weight, iced::font::Weight::Bold);
        assert_eq!(fonte_completa(None, false, None, false), None);
    }

    /// `font_weight` vence o `bold` e `font_style: italic` muda só o estilo, os
    /// dois sobre a família da regra.
    #[test]
    fn peso_e_italico_sobre_a_familia() {
        let familia = crate::fonts::register_family("Fonte Teste Peso");
        let f = fonte_completa(Some("Fonte Teste Peso"), true, Some(600), true).unwrap();
        assert_eq!(f.family, familia.family);
        assert_eq!(f.weight, iced::font::Weight::Semibold);
        assert_eq!(f.style, iced::font::Style::Italic);
        assert_eq!(peso_iced(100), iced::font::Weight::Thin);
        assert_eq!(peso_iced(900), iced::font::Weight::Black);
    }

    #[test]
    fn fundo_igual_ao_do_ancestral_e_redundante() {
        let c = Color::from_rgb(0.1, 0.2, 0.3);
        let bg = Some(Background::Color(c));
        assert!(fundo_redundante(bg, Some(c), None, None, None));
        // Raio, borda ou sombra mudam a forma: pinta.
        assert!(!fundo_redundante(bg, Some(c), Some(4.0), None, None));
        assert!(!fundo_redundante(bg, Some(c), None, Some(1.0), None));
        assert!(!fundo_redundante(
            bg,
            Some(c),
            None,
            None,
            Some("0 2 8 #000")
        ));
        // Outra cor, ou sem fundo por baixo: pinta.
        assert!(!fundo_redundante(bg, Some(Color::BLACK), None, None, None));
        assert!(!fundo_redundante(bg, None, None, None, None));
        // Translúcido nunca é redundante (somaria).
        let t = Color { a: 0.5, ..c };
        assert!(!fundo_redundante(
            Some(Background::Color(t)),
            Some(t),
            None,
            None,
            None
        ));
    }

    #[test]
    fn altura_de_linha_e_sombra() {
        use iced::widget::text::LineHeight;
        assert_eq!(altura_linha(Some("1.4")), Some(LineHeight::Relative(1.4)));
        assert_eq!(
            altura_linha(Some("20px")),
            Some(LineHeight::Absolute(iced::Pixels(20.0)))
        );
        let s = sombra(Some("0 2 8 #00000066")).unwrap();
        assert_eq!(s.offset, iced::Vector::new(0.0, 2.0));
        assert_eq!(s.blur_radius, 8.0);
        assert!(sombra(Some("0 2")).is_none());
    }

    /// `font: mono` resolve a mono do app quando ela foi declarada, e mono +
    /// negrito continua mono.
    #[test]
    fn mono_e_a_mono_do_app() {
        let mono = crate::fonts::register_family("Mono Teste App");
        crate::fonts::set_mono(mono);
        let f = fonte_completa(Some("mono"), true, None, false).unwrap();
        assert_eq!(f.family, mono.family);
        assert_eq!(f.weight, iced::font::Weight::Bold);
    }
}

#[cfg(test)]
mod espacador_tests {
    use super::*;

    #[test]
    fn em_linha_so_a_largura_enche() {
        let (l, a) = comprimentos_do_espacador(&None, &None, true);
        assert_eq!((l, a), (Length::Fill, Length::Shrink));
    }

    #[test]
    fn em_coluna_so_a_altura_enche() {
        let (l, a) = comprimentos_do_espacador(&None, &None, false);
        assert_eq!((l, a), (Length::Shrink, Length::Fill));
    }

    #[test]
    fn o_declarado_vence_nos_dois_eixos() {
        let dez = Some("10".to_string());
        assert_eq!(
            comprimentos_do_espacador(&dez, &Some("fill".into()), true),
            (Length::Fixed(10.0), Length::Fill)
        );
        assert_eq!(
            comprimentos_do_espacador(&Some("fill".into()), &dez, false),
            (Length::Fill, Length::Fixed(10.0))
        );
    }
}
