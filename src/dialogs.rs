//! Diálogos modais estilo `QMessageBox`: informação, aviso, erro, confirmação
//! e pergunta, além de uma variante totalmente customizável.
//!
//! Ao contrário do resto do glacier-ui (declarado em XML e cacheado como
//! árvore de template), um diálogo é transiente e disparado por código — um
//! [`Component::update`](crate::Component::update) pede
//! [`Context::show_dialog`](crate::Context::show_dialog) com um
//! [`DialogSpec`], o motor o sobrepõe (overlay) à tela atual em
//! [`crate::GlacierUI::render_current`], e o clique num botão chega de volta
//! ao `update()` do mesmo componente como uma ação comum — a mesma rota de
//! um `Button(on_click = "...")`.
//!
//! ```ignore
//! ctx.show_dialog(DialogSpec::question("Excluir?", "Essa ação não pode ser desfeita.")
//!     .with_button(DialogButton::no("cancelar"))
//!     .with_button(DialogButton::yes("confirmar_exclusao")));
//! ```

use iced::widget::{Space, button, column, container, mouse_area, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Shadow};

use crate::widget::EngineMessage;

/// O ícone mostrado ao lado do título, escolhendo também a cor de destaque —
/// o mesmo papel do `QMessageBox::Icon`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogIcon {
    Information,
    Warning,
    Error,
    Question,
    /// Sem ícone (diálogos totalmente customizados).
    None,
}

impl DialogIcon {
    fn glyph(self) -> &'static str {
        match self {
            DialogIcon::Information => "ℹ",
            DialogIcon::Warning => "⚠",
            DialogIcon::Error => "✕",
            DialogIcon::Question => "?",
            DialogIcon::None => "",
        }
    }

    /// Cor de destaque do ícone/título, lida da paleta estendida do tema ativo.
    fn color(self, palette: &iced::theme::palette::Extended) -> Color {
        match self {
            DialogIcon::Information => palette.primary.base.color,
            DialogIcon::Warning => palette.warning.base.color,
            DialogIcon::Error => palette.danger.base.color,
            DialogIcon::Question => palette.primary.base.color,
            DialogIcon::None => palette.background.base.text,
        }
    }
}

/// Ação sentinela do botão **confirmar** de um `confirm()` suspensivo da camada
/// Lua (ver [`crate::luau`] e [`crate::component::DialogAction::ShowResumable`]):
/// o motor a reconhece e retoma a corrotina suspensa com `true` em vez de
/// despachá-la como ação normal. O botão **cancelar** usa [`CONFIRM_NO`] (→
/// `false`). Prefixadas com NUL para jamais colidir com um nome de ação real.
pub(crate) const CONFIRM_YES: &str = "\0glacier:confirm:yes";
/// Par de [`CONFIRM_YES`] para o botão cancelar (retoma a corrotina com `false`).
pub(crate) const CONFIRM_NO: &str = "\0glacier:confirm:no";

/// Prefixo da ação sentinela de um `choice(…, value = v)` de um `dialog`: a ação
/// do botão é `CHOICE_PREFIX` + `v`. Se o diálogo foi aberto por um
/// `open_dialog` suspensivo, o motor retoma a corrotina com `v`; senão o botão
/// só fecha.
pub(crate) const CHOICE_PREFIX: &str = "\0glacier:choice:";

/// Ação sentinela do botão que **só fecha** — o `Fechar` que um
/// `dialog(name = "…")` sem `buttons` ganha, e o que um `Cancelar::` sem ação
/// escrita vira. O motor a reconhece, fecha o diálogo e **não roteia nada**:
/// sem ela, um botão de cancelar despacharia uma ação fantasma que nenhum
/// componente trata, e um dia alguém escreveria um `update` chamado "cancelar"
/// que passaria a disparar sozinho.
///
/// Prefixada com NUL pelo mesmo motivo dos dois acima: nunca colidir com um
/// nome de ação de verdade.
pub const DIALOG_CLOSE: &str = "\0glacier:dialog:close";

/// O prefixo das chaves de contexto que um diálogo usa como rascunho — o
/// `__dialog.value` de um `prompt{}`, o `__dialog.progresso` de um
/// `ProgressDialog`.
///
/// # Por que um prefixo, e por que ele é limpo no fechamento
///
/// O corpo de um diálogo é avaliado no contexto do **app**, então as chaves que
/// ele escreve são chaves do app. Isso é o que faz um diálogo com campo
/// dispensar estado por instância — o valor mora no contexto como o de qualquer
/// `textinput` — e é também a única armadilha real da forma: dois diálogos
/// que usem `nome` colidem, mesmo sendo os dois singletons.
///
/// O prefixo separa esse rascunho do resto, e o motor apaga tudo que começa com
/// ele quando o diálogo fecha ([`crate::GlacierUI::limpa_rascunho_de_dialogo`]).
/// Sem a limpeza, a segunda abertura do mesmo diálogo já viria preenchida com a
/// resposta anterior — o bug que ninguém reporta e todo mundo estranha.
pub const DIALOG_KEY_PREFIX: &str = "__dialog.";

/// A chave onde um `prompt{}` guarda o que o usuário está digitando, e de onde
/// o aceite lê a resposta. Ver [`DIALOG_KEY_PREFIX`].
pub const DIALOG_VALUE_KEY: &str = "__dialog.value";

/// O papel de um botão, usado só para escolher seu estilo visual (destaque
/// para a ação principal, tom neutro para cancelar, tom de perigo para ações
/// destrutivas) — não afeta o roteamento, que é sempre por `action`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonRole {
    /// Ação principal/afirmativa (OK, Yes, Save) — estilo em destaque (cor primária).
    Accept,
    /// Ação neutra ou de cancelamento (Cancel, No, Close) — estilo discreto.
    Neutral,
    /// Ação destrutiva (Discard, Abort) — estilo de perigo.
    Destructive,
}

/// Um botão do diálogo: rótulo mostrado, ação despachada ao `update()` do
/// componente dono da tela quando clicado (a mesma convenção de
/// `on_click="..."` num `Button`), e papel visual.
#[derive(Debug, Clone)]
pub struct DialogButton {
    pub label: String,
    pub action: String,
    pub role: ButtonRole,
}

impl DialogButton {
    /// Um botão com rótulo, ação e papel explícitos.
    pub fn new(label: impl Into<String>, action: impl Into<String>, role: ButtonRole) -> Self {
        Self {
            label: label.into(),
            action: action.into(),
            role,
        }
    }

    /// Atalhos para os botões padrão de um `QMessageBox`. O rótulo é fixo em
    /// inglês (como os `StandardButton` do Qt); use [`DialogButton::new`]
    /// para rótulos localizados.
    pub fn ok(action: impl Into<String>) -> Self {
        Self::new("OK", action, ButtonRole::Accept)
    }
    pub fn yes(action: impl Into<String>) -> Self {
        Self::new("Yes", action, ButtonRole::Accept)
    }
    pub fn no(action: impl Into<String>) -> Self {
        Self::new("No", action, ButtonRole::Neutral)
    }
    pub fn cancel(action: impl Into<String>) -> Self {
        Self::new("Cancel", action, ButtonRole::Neutral)
    }
    pub fn save(action: impl Into<String>) -> Self {
        Self::new("Save", action, ButtonRole::Accept)
    }
    pub fn discard(action: impl Into<String>) -> Self {
        Self::new("Discard", action, ButtonRole::Destructive)
    }
    pub fn retry(action: impl Into<String>) -> Self {
        Self::new("Retry", action, ButtonRole::Accept)
    }
    pub fn close(action: impl Into<String>) -> Self {
        Self::new("Close", action, ButtonRole::Neutral)
    }
}

/// A especificação de um diálogo modal: ícone, título, mensagem, um texto de
/// detalhe opcional (colapsável no Qt; aqui sempre visível, num bloco
/// destacado — ver [`DialogSpec::with_detail`]) e os botões disponíveis.
///
/// Construída com um dos construtores de conveniência
/// ([`DialogSpec::information`], [`DialogSpec::warning`],
/// [`DialogSpec::error`], [`DialogSpec::question`], [`DialogSpec::confirm`])
/// ou do zero com [`DialogSpec::new`], e ajustada com os métodos builder
/// (`with_*`/`dismissible`).
#[derive(Debug, Clone)]
pub struct DialogSpec {
    pub icon: DialogIcon,
    pub title: String,
    pub message: String,
    pub detail: Option<String>,
    pub buttons: Vec<DialogButton>,
    /// Se `true`, clicar no fundo escurecido fecha o diálogo sem despachar
    /// nenhuma ação (`EngineMessage::DialogDismiss`). Diálogos de erro e de
    /// pergunta/confirmação nascem com isso desligado — o usuário precisa
    /// escolher um botão explicitamente, como no Qt (`exec()` só retorna com
    /// um `StandardButton`).
    pub dismissible: bool,
    /// O **corpo em markup** do diálogo: o nome de um template já avaliado
    /// (componente, tela ou um `dialog(name = "…")` do `resources`), montado
    /// entre a mensagem e os botões por [`crate::GlacierUI::render_current`].
    ///
    /// É o que separa um `QMessageBox` de um `QDialog`. Sem ele o diálogo é o
    /// que sempre foi — ícone, título, mensagem, botões, tudo em Rust. Com ele
    /// o cartão vira uma **moldura em volta de uma tela**: o conteúdo passa
    /// pelo mesmo `render_node` de qualquer outro nó, é estilizável pelo
    /// `.gss`, e o que o usuário digita mora numa chave de contexto como em
    /// qualquer `textinput` — que é por que um diálogo com campo **não**
    /// exige estado por instância (o diálogo é singleton; nunca há uma segunda
    /// instância com que colidir).
    pub body: Option<String>,
}

impl DialogSpec {
    /// Um diálogo em branco, sem botões (adicione com [`DialogSpec::with_button`]).
    pub fn new(icon: DialogIcon, title: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            icon,
            title: title.into(),
            message: message.into(),
            detail: None,
            buttons: Vec::new(),
            dismissible: true,
            body: None,
        }
    }

    /// `QMessageBox::information` — um único botão OK.
    pub fn information(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(DialogIcon::Information, title, message).with_button(DialogButton::ok("ok"))
    }

    /// `QMessageBox::warning` — um único botão OK.
    pub fn warning(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(DialogIcon::Warning, title, message).with_button(DialogButton::ok("ok"))
    }

    /// `QMessageBox::critical` — um único botão OK; não dispensável clicando
    /// fora, o usuário precisa reconhecer o erro explicitamente.
    pub fn error(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(DialogIcon::Error, title, message)
            .with_button(DialogButton::ok("ok"))
            .dismissible(false)
    }

    /// `QMessageBox::question` — botões Yes/No.
    pub fn question(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(DialogIcon::Question, title, message)
            .with_button(DialogButton::no("no"))
            .with_button(DialogButton::yes("yes"))
            .dismissible(false)
    }

    /// Confirmação genérica de uma ação — botões Cancel/OK.
    pub fn confirm(title: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(DialogIcon::Question, title, message)
            .with_button(DialogButton::cancel("cancel"))
            .with_button(DialogButton::ok("ok"))
            .dismissible(false)
    }

    /// Adiciona um botão, na ordem em que aparecem da esquerda pra direita.
    pub fn with_button(mut self, button: DialogButton) -> Self {
        self.buttons.push(button);
        self
    }

    /// Anexa um texto de detalhe (`QMessageBox::setDetailedText`), mostrado
    /// num bloco destacado abaixo da mensagem principal.
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Define se clicar fora do cartão do diálogo o fecha sem despachar ação.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Anexa um **corpo em markup** — ver [`DialogSpec::body`]. O argumento é o
    /// *nome* de um template já registrado, não o markup em si: o motor já sabe
    /// montar um template por nome ([`crate::GlacierUI::render`]), e passar o
    /// nome mantém o `DialogSpec` `Clone` e barato de guardar.
    pub fn with_body(mut self, template: impl Into<String>) -> Self {
        self.body = Some(template.into());
        self
    }

    /// Monta a especificação a partir de um `dialog(name = "…")` declarado no
    /// markup (ver [`crate::parser::DialogMeta`]).
    ///
    /// O corpo já sai apontado para o próprio nome da declaração, porque são a
    /// mesma coisa: o `dialog(name = editar)` registra o conteúdo dele como o
    /// template `editar`, e o `DialogSpec` só precisa dizer "monte `editar`
    /// aqui dentro".
    pub fn from_meta(meta: &crate::parser::DialogMeta) -> Self {
        let mut spec = Self::new(
            icone_de(meta.icon.as_deref()),
            meta.title.clone().unwrap_or_default(),
            meta.message.clone().unwrap_or_default(),
        )
        .with_body(meta.name.clone());

        // O bloco `actions { button(…) }` manda sobre a lista compacta: é a forma
        // nova, e quem a escreveu não quis a outra.
        if let Some(acoes) = &meta.actions {
            for a in acoes {
                if let Some(botao) = botao_de_acao(a) {
                    spec = spec.with_button(botao);
                }
            }
            if let Some(d) = meta.dismissible {
                spec = spec.dismissible(d);
            }
            return spec;
        }

        match meta.buttons.as_deref().map(str::trim) {
            // Escrito e não-vazio: a lista manda, inclusive quando ela pede
            // botão nenhum (`buttons=""` é um diálogo que só o fundo fecha —
            // útil para um progresso que não dá para cancelar).
            Some(lista) if !lista.is_empty() => {
                for b in lista.split('|') {
                    if let Some(botao) = botao_de(b) {
                        spec = spec.with_button(botao);
                    }
                }
            }
            Some(_) => {}
            // Sem `buttons`: um `Fechar` que só fecha. O par OK/Cancelar do Qt
            // não cabe aqui — lá o `accept()` tem significado próprio, aqui um
            // "OK" sem ação escrita faria exatamente o que o "Cancelar" faz, e
            // dois botões idênticos com rótulos diferentes é pior do que um.
            None => {
                spec = spec.with_button(DialogButton::new(
                    "Fechar",
                    DIALOG_CLOSE,
                    ButtonRole::Neutral,
                ));
            }
        }

        // Um diálogo com corpo é dispensável por padrão, como qualquer
        // `DialogSpec::new` — mas quem escreve o markup pode fechar a saída
        // (`dismissible="false"`) quando a escolha tem de ser explícita.
        if let Some(d) = meta.dismissible {
            spec = spec.dismissible(d);
        }
        spec
    }
}

/// Lê o `icon=` de um `dialog`. Desconhecido vira [`DialogIcon::None`] em vez
/// de erro: um ícone errado não é motivo para o diálogo não abrir.
fn icone_de(nome: Option<&str>) -> DialogIcon {
    match nome
        .map(str::trim)
        .unwrap_or_default()
        .to_lowercase()
        .as_str()
    {
        "information" | "info" | "informacao" | "informação" => DialogIcon::Information,
        "warning" | "warn" => DialogIcon::Warning,
        "error" | "critical" => DialogIcon::Error,
        "question" => DialogIcon::Question,
        _ => DialogIcon::None,
    }
}

/// Lê um botão da lista compacta do `dialog(buttons = "…")`, na forma
/// `Rótulo:ação:papel` — ação e papel opcionais.
///
/// O rótulo é separado do resto pelo **primeiro** `:`; o papel, quando é uma
/// palavra-chave conhecida (`accept`/`neutral`/`destructive` e sinônimos), é
/// descolado pelo **último** `:`. O que sobra no meio é a ação inteira,
/// **inclusive com `:`** — é o que deixa `Voltar:dialog:editar:neutral` chegar
/// à ação `dialog:editar` (o encadeamento de diálogo) em vez de despachar só
/// `"dialog"`, que era o efeito de fatiar tudo por `:` posicionalmente.
///
/// Ação vazia (`Cancelar::`, `Cancelar:` ou `Cancelar`) vira [`DIALOG_CLOSE`]:
/// o botão fecha e não despacha nada. Papel ausente é `neutral`, com a exceção
/// de sempre — ação escrita ⇒ papel default `accept`, porque um botão que *faz*
/// alguma coisa é a ação principal em quase todo diálogo, e `:accept` em cada
/// um seria ruído.
fn botao_de(bruto: &str) -> Option<DialogButton> {
    let (label, resto) = bruto.trim().split_once(':').unwrap_or((bruto.trim(), ""));
    let label = label.trim();
    if label.is_empty() {
        return None;
    }
    // Separadores vazios ao fim (`Cancelar::`) não são campos: `Cancelar::`,
    // `Cancelar:` e `Cancelar` são o mesmo botão "só fecha".
    let resto = resto.trim_end_matches(|c: char| c == ':' || c.is_whitespace());
    let (acao, role) = match resto.rsplit_once(':') {
        // Último campo é uma palavra-chave de papel: descola-o, o resto é a ação.
        Some((cabeca, cauda)) if papel_de(cauda).is_some() => {
            (cabeca.trim(), papel_de(cauda).unwrap())
        }
        // Sem papel escrito: a ação é tudo o que veio depois do rótulo. Papel
        // default pelo de sempre — `neutral` se não há ação, `accept` se há.
        _ if resto.trim().is_empty() => ("", ButtonRole::Neutral),
        _ => (resto.trim(), ButtonRole::Accept),
    };
    let acao = if acao.is_empty() { DIALOG_CLOSE } else { acao };
    Some(DialogButton::new(label, acao, role))
}

/// Lê um botão do bloco `actions` — as mesmas regras de [`botao_de`]: sem ação
/// o botão só fecha ([`DIALOG_CLOSE`]) e é `neutral`; com ação o papel default é
/// `accept`; `role = …` manda. O rótulo segue cru (`{t('…')}` é resolvido ao abrir).
fn botao_de_acao(a: &crate::parser::DialogActionMeta) -> Option<DialogButton> {
    let label = a.label.trim();
    if label.is_empty() {
        return None;
    }
    // `choice`: devolve um valor (a ação é a sentinela com o valor dentro).
    if let Some(valor) = a.value.as_deref().map(str::trim) {
        let role = a
            .role
            .as_deref()
            .and_then(papel_de)
            .unwrap_or(ButtonRole::Neutral);
        return Some(DialogButton::new(
            label,
            format!("{CHOICE_PREFIX}{valor}"),
            role,
        ));
    }
    let acao = a.action.as_deref().map(str::trim).unwrap_or_default();
    let role = a
        .role
        .as_deref()
        .and_then(papel_de)
        .unwrap_or(if acao.is_empty() {
            ButtonRole::Neutral
        } else {
            ButtonRole::Accept
        });
    let acao = if acao.is_empty() { DIALOG_CLOSE } else { acao };
    Some(DialogButton::new(label, acao, role))
}

/// Uma palavra-chave de papel de botão de diálogo, ou `None`.
fn papel_de(s: &str) -> Option<ButtonRole> {
    match s.trim().to_lowercase().as_str() {
        "accept" => Some(ButtonRole::Accept),
        "neutral" | "cancel" => Some(ButtonRole::Neutral),
        "destructive" | "danger" => Some(ButtonRole::Destructive),
        _ => None,
    }
}

/// As classes reservadas que [`DialogStyle`] lê do `.gss`. O `glacier check`
/// as conta como usadas: quem as declara está pintando os diálogos do motor.
pub const DIALOG_CLASSES: &[&str] = &[
    "dialog",
    "dialog__backdrop",
    "dialog__icon",
    "dialog__title",
    "dialog__message",
    "dialog__detail",
    "dialog__button",
    "dialog__button--accept",
    "dialog__button--neutral",
    "dialog__button--destructive",
];

/// A pintura de um botão do diálogo, por papel ([`ButtonRole`]).
#[derive(Debug, Clone)]
pub struct ButtonPaint {
    pub background: Background,
    /// O fundo com o ponteiro em cima; `None` clareia o `background`.
    pub hover: Option<Background>,
    pub text: Color,
    pub radius: f32,
    pub padding: iced::Padding,
    pub size: Option<f32>,
    pub font: Option<iced::Font>,
    pub border_color: Color,
    pub border_width: f32,
}

/// O visual dos diálogos do motor (`confirm`, `prompt`, `open_dialog`…).
/// [`DialogStyle::from_palette`] é o de sempre; o app troca o que quiser pelo
/// `.gss`, com classes reservadas (ver `GlacierUI::resolve_dialog_style`):
/// `.dialog` (o cartão), `.dialog__backdrop` (o fundo e onde o cartão fica),
/// `.dialog__icon` (`hidden: true` tira o glifo), `.dialog__title`,
/// `.dialog__message`, `.dialog__detail` e `.dialog__button` com
/// `--accept`/`--neutral`/`--destructive` e `:hover`. Assim um `confirm` tem a
/// cara dos diálogos que o app desenha no template, em vez de uma própria.
#[derive(Debug, Clone)]
pub struct DialogStyle {
    pub backdrop: Color,
    pub backdrop_padding: iced::Padding,
    pub align_y: Alignment,
    pub card_bg: Background,
    pub card_border_color: Color,
    pub card_border_width: f32,
    pub card_radius: f32,
    pub card_padding: iced::Padding,
    /// Largura fixa do cartão; `None` = a conta de sempre (380/480, alargando
    /// para os botões caberem).
    pub card_width: Option<f32>,
    pub spacing: f32,
    pub show_icon: bool,
    pub title_size: f32,
    pub title_color: Option<Color>,
    pub title_font: Option<iced::Font>,
    pub message_size: f32,
    pub message_color: Option<Color>,
    pub message_font: Option<iced::Font>,
    pub detail_bg: Color,
    pub detail_text: Color,
    pub accept: ButtonPaint,
    pub neutral: ButtonPaint,
    pub destructive: ButtonPaint,
}

impl DialogStyle {
    /// O visual histórico, das cores do tema.
    pub fn from_palette(palette: &iced::theme::palette::Extended) -> Self {
        let paint = |base: Color, text: Color| ButtonPaint {
            background: Background::Color(base),
            hover: None,
            text,
            radius: 6.0,
            padding: iced::Padding::from([8, 16]),
            size: None,
            font: None,
            border_color: Color::TRANSPARENT,
            border_width: 0.0,
        };
        Self {
            backdrop: Color::from_rgba(0.0, 0.0, 0.0, 0.55),
            backdrop_padding: iced::Padding::ZERO,
            align_y: Alignment::Center,
            card_bg: Background::Color(palette.background.weak.color),
            card_border_color: palette.background.strong.color,
            card_border_width: 1.0,
            card_radius: 8.0,
            card_padding: iced::Padding::from(20),
            card_width: None,
            spacing: 14.0,
            show_icon: true,
            title_size: 18.0,
            title_color: None,
            title_font: None,
            message_size: 14.0,
            message_color: None,
            message_font: None,
            detail_bg: palette.background.weak.color,
            detail_text: palette.background.weak.text,
            accept: paint(palette.primary.base.color, Color::WHITE),
            neutral: paint(
                palette.background.strong.color,
                palette.background.base.text,
            ),
            destructive: paint(palette.danger.base.color, Color::WHITE),
        }
    }

    fn paint(&self, role: ButtonRole) -> &ButtonPaint {
        match role {
            ButtonRole::Accept => &self.accept,
            ButtonRole::Neutral => &self.neutral,
            ButtonRole::Destructive => &self.destructive,
        }
    }
}

/// Renderiza o diálogo como um overlay completo: um fundo semitransparente
/// cobrindo toda a área disponível (clicável para dispensar, se
/// `spec.dismissible`) com o cartão do diálogo centralizado por cima. Chame
/// [`crate::GlacierUI::render_current`] normalmente — ele já empilha isto por
/// cima da tela ativa quando há um diálogo em exibição.
///
/// O `body` é o corpo em markup já montado (ver [`DialogSpec::body`]), que
/// entra entre a mensagem e a fileira de botões. `None` dá o diálogo clássico,
/// só com texto — e é o caminho dos cinco construtores de `QMessageBox`.
///
/// **Cuidado ao mexer aqui:** o `body` fica na camada de cima do `stack!`,
/// acima do fundo escurecido. O fundo captura hover *e* clique de propósito
/// (ver o comentário do `backdrop_area` e o `DIALOGS.md`), e inverter a ordem
/// das camadas faz o corpo parar de receber input — o sintoma é um campo que
/// simplesmente não pega foco, sem erro nenhum.
pub fn overlay<'a>(
    spec: &'a DialogSpec,
    theme: &iced::Theme,
    style: &DialogStyle,
    body: Option<Element<'a, EngineMessage>>,
) -> Element<'a, EngineMessage> {
    let palette = theme.extended_palette();

    let mut header = row![].spacing(10).align_y(Alignment::Center);
    if spec.icon != DialogIcon::None && style.show_icon {
        header = header.push(
            text(spec.icon.glyph())
                .size(22)
                .color(spec.icon.color(palette)),
        );
    }
    let mut title = text(spec.title.as_str()).size(style.title_size);
    if let Some(c) = style.title_color {
        title = title.color(c);
    }
    if let Some(f) = style.title_font {
        title = title.font(f);
    }
    header = header.push(title);

    // Um diálogo com corpo costuma não ter mensagem — o conteúdo já diz o que
    // ele pede. Um `text("")` não é invisível: ele ocupa a altura de uma linha
    // mais o `spacing`, e o buraco entre o título e o formulário denuncia.
    let mut card = column![header].spacing(style.spacing);
    if !spec.message.is_empty() {
        let mut message = text(spec.message.as_str()).size(style.message_size);
        if let Some(c) = style.message_color {
            message = message.color(c);
        }
        if let Some(f) = style.message_font {
            message = message.font(f);
        }
        card = card.push(message);
    }

    if let Some(detail) = &spec.detail {
        let detail_bg = style.detail_bg;
        let detail_text = style.detail_text;
        card = card.push(
            container(text(detail.as_str()).size(12).color(detail_text))
                .padding(8)
                .width(Length::Fill)
                .style(move |_theme: &iced::Theme| container::Style {
                    background: Some(Background::Color(detail_bg)),
                    border: Border {
                        radius: iced::border::Radius::new(4.0),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    ..Default::default()
                }),
        );
    }

    // O corpo em markup entra **depois** do detalhe e **antes** dos botões: a
    // ordem do `QDialog` (mensagem, conteúdo, caixa de botões), e a única em
    // que os botões continuam sendo a última coisa que a leitura encontra.
    if let Some(body) = body {
        card = card.push(container(body).width(Length::Fill));
    }

    // Os botões quebram linha quando não cabem no cartão (rótulos longos,
    // traduções), alinhados à direita — um botão a mais nunca vaza da moldura.
    let mut buttons = row![].spacing(8).width(Length::Fill);
    for b in &spec.buttons {
        buttons = buttons.push(dialog_button(b, style.paint(b.role).clone()));
    }
    card = card.push(
        buttons
            .wrap()
            .vertical_spacing(8)
            .align_x(iced::alignment::Horizontal::Right),
    );

    // Elevação por fundo opaco, não por `shadow` — ver `TROUBLESHOOTING.md`.
    // Nos drivers Vulkan incompletos (Intel Ivy Bridge/Haswell na Mesa) o quad
    // de uma sombra translúcida não é apagado junto com o corpo do container:
    // ele se soma quadro após quadro até o cartão virar um retângulo preto. Um
    // tom mais claro que o fundo da tela, mais a borda, dizem a mesma coisa
    // ("isto flutua") com cores opacas, que não acumulam em driver nenhum.
    let card_bg = style.card_bg;
    let card_border = style.card_border_color;
    let card_border_width = style.card_border_width;
    let card_radius = style.card_radius;
    // 380 é a largura de uma frase; um formulário não cabe nela. Com corpo, o
    // cartão vai a 480 — ainda estreito o bastante para ler como modal, largo o
    // bastante para um `form` de duas colunas não quebrar.
    //
    // E o cartão alarga para os botões caberem numa linha só (até 600): dois
    // botões empilhados num modal de confirmação leem como erro de layout. A
    // largura do rótulo é estimada por caractere no pior caso — fonte
    // monoespaçada de 16 px (≈ 0,6 em = 9,6 px por caractere), que é a de um
    // app como o rustploy; numa fonte proporcional a estimativa só sobra
    // folga. Sem medir o texto (isso é trabalho do layout), a quebra de linha
    // continua lá como último recurso.
    let base: f32 = if spec.body.is_some() { 480.0 } else { 380.0 };
    let largura = style
        .card_width
        .unwrap_or_else(|| base.max((largura_dos_botoes(&spec.buttons) + 40.0).min(600.0)));
    let card_box = container(card)
        .width(Length::Fixed(largura))
        .padding(style.card_padding)
        .style(move |_theme: &iced::Theme| container::Style {
            background: Some(card_bg),
            border: Border {
                radius: iced::border::Radius::new(card_radius),
                width: card_border_width,
                color: card_border,
            },
            ..Default::default()
        });

    let centered = container(card_box)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(style.backdrop_padding)
        .align_x(Alignment::Center)
        .align_y(style.align_y);
    let backdrop_color = style.backdrop;

    let backdrop = container(Space::new())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme: &iced::Theme| container::Style {
            background: Some(Background::Color(backdrop_color)),
            ..Default::default()
        });

    // `Idle` (not `None`) is deliberate: `iced::widget::Stack` picks the
    // topmost layer whose `mouse_interaction()` isn't `Interaction::None` —
    // `None` doesn't mean "the idle/arrow cursor", it means "no opinion,
    // check the layer underneath". Reporting `None` here (the default,
    // if `.interaction()` is never called) let hover state leak through the
    // backdrop to whatever button sat at the same screen position on the
    // base screen below, showing its hand cursor right through the modal.
    //
    // `on_press` is always attached, even for non-dismissible dialogs, for
    // the same reason: `MouseArea::update` only calls `shell.capture_event()`
    // when it actually has a press handler — without one, a click on the
    // backdrop wouldn't just fail to close the dialog, it would fall through
    // the stack and land on whatever's underneath (a real click-through, not
    // just a cosmetic hover leak). `dispatch()` already checks `dismissible`
    // before honoring `DialogDismiss`, so attaching it unconditionally here
    // only affects event capture, not whether clicking outside closes it.
    let backdrop_area = mouse_area(backdrop)
        .interaction(iced::mouse::Interaction::Idle)
        .on_press(EngineMessage::DialogDismiss);

    iced::widget::stack![Element::from(backdrop_area), centered].into()
}

/// A largura estimada da fileira de botões: rótulo (9,6 px por caractere,
/// o pior caso de uma fonte monoespaçada de 16 px) + padding horizontal (16 de
/// cada lado) + 8 entre botões + uma folga de arredondamento.
fn largura_dos_botoes(botoes: &[DialogButton]) -> f32 {
    let soma: f32 = botoes
        .iter()
        .map(|b| b.label.chars().count() as f32 * 9.6 + 32.0)
        .sum();
    soma + 8.0 * botoes.len().saturating_sub(1) as f32 + 4.0
}

/// Renderiza um botão do diálogo com a pintura do seu [`ButtonRole`].
fn dialog_button<'a>(b: &'a DialogButton, paint: ButtonPaint) -> Element<'a, EngineMessage> {
    let mut label = text(b.label.as_str()).color(paint.text);
    if let Some(size) = paint.size {
        label = label.size(size);
    }
    if let Some(font) = paint.font {
        label = label.font(font);
    }
    button(label)
        .padding(paint.padding)
        .style(move |_theme: &iced::Theme, status: button::Status| {
            let bg = match (status, paint.hover) {
                (button::Status::Hovered | button::Status::Pressed, Some(h)) => h,
                (button::Status::Hovered, None) => clareia(paint.background, 0.85),
                (button::Status::Pressed, None) => clareia(paint.background, 0.7),
                _ => paint.background,
            };
            button::Style {
                background: Some(bg),
                text_color: paint.text,
                border: Border {
                    radius: iced::border::Radius::new(paint.radius),
                    width: paint.border_width,
                    color: paint.border_color,
                },
                shadow: Shadow::default(),
                snap: false,
            }
        })
        .on_press(EngineMessage::DialogButton(b.action.clone()))
        .into()
}

/// O realce de sempre sem `:hover` no `.gss`: a cor perde alfa. Um gradiente
/// fica como está (não há um "mais claro" óbvio dele).
fn clareia(bg: Background, alfa: f32) -> Background {
    match bg {
        Background::Color(c) => Background::Color(Color { a: c.a * alfa, ..c }),
        outro => outro,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn botoes(lista: &str) -> Vec<(String, String, ButtonRole)> {
        lista
            .split('|')
            .filter_map(botao_de)
            .map(|b| (b.label, b.action, b.role))
            .collect()
    }

    #[test]
    fn rotulo_acao_papel_posicional() {
        let b = botoes("Salvar:salvar_perfil:accept");
        assert_eq!(
            b,
            vec![("Salvar".into(), "salvar_perfil".into(), ButtonRole::Accept)]
        );
    }

    #[test]
    fn papel_ausente_com_acao_vira_accept() {
        let b = botoes("Salvar:salvar_perfil");
        assert_eq!(b[0].2, ButtonRole::Accept);
        assert_eq!(b[0].1, "salvar_perfil");
    }

    #[test]
    fn acao_vazia_vira_close_e_papel_neutral() {
        // `Cancelar::`, `Cancelar:` e `Cancelar` são o mesmo botão "só fecha".
        for forma in ["Cancelar::", "Cancelar:", "Cancelar"] {
            let b = botoes(forma);
            assert_eq!(b[0].1, DIALOG_CLOSE, "{forma}");
            assert_eq!(b[0].2, ButtonRole::Neutral, "{forma}");
        }
    }

    #[test]
    fn acao_pode_conter_dois_pontos_encadeamento_de_dialogo() {
        // A regressão que motivou o conserto: o papel sai do ÚLTIMO `:`, e o
        // que sobra no meio é a ação inteira — `dialog:editar`, não `dialog`.
        let b =
            botoes("Voltar:dialog:editar_servico:neutral|Remover:remover_confirmado:destructive");
        assert_eq!(
            b,
            vec![
                (
                    "Voltar".into(),
                    "dialog:editar_servico".into(),
                    ButtonRole::Neutral
                ),
                (
                    "Remover".into(),
                    "remover_confirmado".into(),
                    ButtonRole::Destructive
                ),
            ]
        );
    }

    #[test]
    fn encadeamento_sem_papel_explicito_mantem_a_acao_inteira() {
        let b = botoes("Voltar:dialog:editar");
        assert_eq!(b[0].1, "dialog:editar");
        assert_eq!(b[0].2, ButtonRole::Accept);
    }

    #[test]
    fn espacos_em_volta_dos_campos_sao_tolerados() {
        let b = botoes(" Salvar : salvar_perfil : accept ");
        assert_eq!(
            b,
            vec![("Salvar".into(), "salvar_perfil".into(), ButtonRole::Accept)]
        );
    }

    #[test]
    fn rotulo_vazio_descarta_o_botao() {
        assert!(botao_de(":acao:accept").is_none());
        assert!(botao_de("").is_none());
    }

    #[test]
    fn from_meta_actions_mandam_sobre_buttons_com_papeis_default() {
        use crate::parser::{DialogActionMeta as A, DialogMeta};
        let acao = |l: &str, a: Option<&str>, r: Option<&str>| A {
            label: l.into(),
            action: a.map(Into::into),
            role: r.map(Into::into),
            value: None,
        };
        let meta = DialogMeta {
            name: "x".into(),
            buttons: Some("Velho::".into()),
            actions: Some(vec![
                acao("Rejeitar", None, None),
                acao("Só", Some("so"), Some("neutral")),
                acao("Aceitar", Some("ok"), None),
                acao("Remover", Some("rm"), Some("danger")),
                acao("  ", Some("vazio"), None),
            ]),
            ..Default::default()
        };
        let b = DialogSpec::from_meta(&meta).buttons;
        assert_eq!(
            b.len(),
            4,
            "rótulo vazio é descartado; `buttons` é ignorado"
        );
        assert_eq!(
            (b[0].action.as_str(), b[0].role),
            (DIALOG_CLOSE, ButtonRole::Neutral)
        );
        assert_eq!(
            (b[1].action.as_str(), b[1].role),
            ("so", ButtonRole::Neutral)
        );
        assert_eq!(
            (b[2].action.as_str(), b[2].role),
            ("ok", ButtonRole::Accept)
        );
        assert_eq!(b[3].role, ButtonRole::Destructive);
    }

    #[test]
    fn from_meta_actions_vazio_nao_tem_botao() {
        let meta = crate::parser::DialogMeta {
            name: "x".into(),
            actions: Some(vec![]),
            ..Default::default()
        };
        assert!(DialogSpec::from_meta(&meta).buttons.is_empty());
    }

    #[test]
    fn from_meta_sem_buttons_traz_um_fechar() {
        let meta = crate::parser::DialogMeta {
            name: "x".into(),
            ..Default::default()
        };
        let spec = DialogSpec::from_meta(&meta);
        assert_eq!(spec.buttons.len(), 1);
        assert_eq!(spec.buttons[0].action, DIALOG_CLOSE);
    }
}
