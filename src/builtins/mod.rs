//! Biblioteca de widgets **embutidos** da `glacier-ui`.
//!
//! Ao contrário de um [`Component`] do app — que o host precisa `register`ar —
//! estes componentes a própria lib registra sozinha em [`crate::GlacierUI::new`]
//! (via `register_builtins`), antes de `self` retornar. O efeito é que a tag
//! fica disponível em qualquer template **sem o app configurar nada**: `Badge`
//! funciona igual a uma primitiva `Button`.
//!
//! O passo a passo para adicionar um widget está em `BUILTINS.md`; este
//! módulo documenta as garantias e restrições do motor que moldam o formato de
//! um builtin.
//!
//! # Como um builtin é registrado
//!
//! `GlacierUI::new()` chama `register_builtins()`, que percorre
//! [`builtin_components`], instala cada um e as folhas globais deles ([`folhas`]).
//! O template só é parseado no primeiro uso, uma vez por processo ([`template`]).
//! O nome de cada builtin também entra num conjunto (`builtin_component_names`) usado para a regra de override abaixo.
//!
//! Todo builtin usa [`Template::Inline`] — `.gv` **compilado no binário**, nunca
//! lido de disco. Isso torna o parse determinístico: se ele falhar é bug *da
//! lib* (não do app), então [`template`] entra em pânico, o que
//! mantém `new()` infalível (devolve `Self`, não `Result`). Um builtin que
//! precisasse de I/O ou hot-reload (`Template::File`) violaria essa garantia e
//! exigiria repensar a assinatura de `new()`.
//!
//! # Espaço de nomes e override
//!
//! Builtins vivem no **mesmo espaço de nomes** dos componentes do app (o motor
//! resolve qualquer tag desconhecida por `parsed_templates.get(name)`). Para que
//! um builtin nunca "sequestre" um nome que o app quer usar, uma definição
//! explícita do app **sobrescreve** o builtin de mesmo nome:
//!
//! - `register(Box::new(MeuBadge))` e `register_component("Badge", …)` inserem
//!   por cima no `parsed_templates` e removem o nome de `builtin_component_names`.
//! - `import(name = Badge, from = "…")`: o guarda de `load_imports` normalmente
//!   pula um nome já carregado, mas abre exceção quando o nome atual é um builtin
//!   — o import assume e o nome deixa de ser builtin.
//!
//! Regra prática: builtin é o padrão; qualquer registro/importe explícito do app
//! ganha. Uma vez sobrescrito, o nome vira um componente comum (imports
//! seguintes do mesmo nome voltam a ser ignorados, como antes).
//!
//! # O que o motor oferece a um widget
//!
//! Dois mecanismos (ver `crate::eval` e [`crate::parser::NumAttr`]) tornam um
//! widget parametrizável sem estado externo:
//!
//! 1. **Props em qualquer atributo.** As props de `Badge(foo = x)` são
//!    mescladas num *clone por instância* do contexto durante a avaliação, então
//!    `{foo}` no template resolve por instância. Atributos string (`content`,
//!    `color`, `background`, `width`, `height`, `padding`, …) sempre aceitaram
//!    `{prop}`; os **numéricos** (`size`, `spacing`, `border_radius`,
//!    `border_width`, `max_width`, `max_height`) também — quando o valor contém
//!    `{`, o parser guarda a string crua em `UiNode.numeric_templates` e o eval a
//!    resolve e converte para `f32` na hora certa.
//!
//! 2. **Defaults por instância, sem estado global.** A sintaxe `{prop|default}`
//!    usa `default` quando `prop` não está no contexto. Assim o widget se
//!    auto-configura **sem semear nada no contexto global** em [`Component::init`]
//!    — evitando colisão de chaves entre componentes. Cada instância sobrescreve
//!    só o que quer; o resto cai no default declarado no próprio template.
//!
//! Precedência de um campo, do mais forte ao mais fraco: valor templado (`{…}`
//! resolvido) → literal inline no atributo → valor vindo de uma classe `.gss`.
//!
//! # Restrição em aberto: contexto global único
//!
//! O estado escrito com `ctx.set` num `update`/`init` vai para **um** contexto
//! global, não para um estado por instância. Consequência: um widget **com
//! estado** usado mais de uma vez na mesma tela compartilha esse estado entre as
//! instâncias (elas colidem). Por isso os builtins atuais são **apresentacionais
//! / prop-driven** (Badge e afins): recebem tudo por prop e não guardam estado.
//! Widgets interativos com estado por instância dependem de uma evolução do
//! motor ainda não feita.
//!
//! # Como crescer a biblioteca
//!
//! Escreva o `impl Component` neste arquivo e inclua-o em [`builtin_components`]
//! — é o **único** ponto que o motor lê; nada mais precisa mudar. Guia completo,
//! com checklist e armadilhas, em `BUILTINS.md`.
/// Gerado do `.gv` de cada embutido. Mudou um? `GLACIER_REGERA=1 cargo test --lib
/// embutidos_compilados_em_dia` reescreve.
#[rustfmt::skip]
pub(crate) mod compilado;
mod accordion;
mod alert;
mod avatar;
mod badge;
mod button_box;
mod card;
mod chip;
mod color_dialog;
mod command;
mod command_link;
mod description_list;
mod drawer;
mod dropdown_button;
mod field;
mod font_dialog;
mod font_select;
mod frame;
mod group_box;
mod input_dialog;
mod input_group;
mod kbd;
pub(crate) mod list_view;
mod notification_dot;
mod progress_dialog;
mod radio_group;
mod round_button;
mod size_grip;
mod skeleton;
mod spin_box;
mod splash_screen;
mod stack_view;
mod status_bar;
mod subtitle_style;
mod tab_bar;
mod tabs;
mod tool_bar;
mod tool_button;
mod video_player;
mod wizard;

use crate::parser::UiNode;
use crate::stylesheet::StyleSheet;
use std::collections::HashMap;
use std::sync::{LazyLock, OnceLock};

use crate::builtins::accordion::{Accordion, AccordionItem, ToolBox, ToolBoxItem};
use crate::builtins::alert::Alert;
use crate::builtins::avatar::Avatar;
use crate::builtins::badge::Badge;
use crate::builtins::button_box::ButtonBox;
use crate::builtins::card::Card;
use crate::builtins::chip::Chip;
use crate::builtins::color_dialog::ColorDialog;
// Consumidos pela camada Luau, que não existe no alvo web.
#[cfg_attr(target_arch = "wasm32", allow(unused_imports))]
pub(crate) use crate::builtins::color_dialog::{
    COLOR_DIALOG_BODY, HEX_KEY as COLOR_DIALOG_HEX_KEY,
};
use crate::builtins::command::Command;
use crate::builtins::command_link::CommandLink;
use crate::builtins::description_list::DescriptionList;
use crate::builtins::drawer::Drawer;
use crate::builtins::dropdown_button::DropdownButton;
use crate::builtins::field::Field;
// Consumidos pela camada Luau, que não existe no alvo web.
#[cfg_attr(target_arch = "wasm32", allow(unused_imports))]
pub(crate) use crate::builtins::font_dialog::FONT_DIALOG_BODY;
use crate::builtins::font_dialog::FontDialog;
use crate::builtins::font_select::FontSelect;
use crate::builtins::frame::Frame;
use crate::builtins::group_box::GroupBox;
// Consumidos pela camada Luau, que não existe no alvo web.
#[cfg_attr(target_arch = "wasm32", allow(unused_imports))]
pub(crate) use crate::builtins::input_dialog::INPUT_DIALOG_BODY;
use crate::builtins::input_dialog::InputDialog;
use crate::builtins::input_group::InputGroup;
use crate::builtins::kbd::Kbd;
use crate::builtins::list_view::ListView;
use crate::builtins::notification_dot::NotificationDot;
// Consumidos pela camada Luau, que não existe no alvo web.
#[cfg_attr(target_arch = "wasm32", allow(unused_imports))]
pub(crate) use crate::builtins::progress_dialog::PROGRESS_DIALOG_BODY;
use crate::builtins::progress_dialog::ProgressDialog;
use crate::builtins::radio_group::RadioGroup;
use crate::builtins::round_button::RoundButton;
use crate::builtins::size_grip::SizeGrip;
use crate::builtins::skeleton::Skeleton;
use crate::builtins::spin_box::SpinBox;
use crate::builtins::splash_screen::SplashScreen;
use crate::builtins::stack_view::StackView;
use crate::builtins::status_bar::StatusBar;
use crate::builtins::subtitle_style::SubtitleStyle;
use crate::builtins::tab_bar::TabBar;
use crate::builtins::tabs::Tabs;
use crate::builtins::tool_bar::ToolBar;
use crate::builtins::tool_button::ToolButton;
use crate::builtins::video_player::VideoPlayer;
use crate::builtins::wizard::Wizard;
use crate::component::{Component, Context, Template};

/// Todos os componentes embutidos, na ordem em que o motor os registra.
///
/// **Ponto único de crescimento** da biblioteca: para publicar um widget novo,
/// escreva o `impl Component` neste módulo e adicione um `Box::new(...)` aqui.
/// O motor lê só esta lista (em [`crate::GlacierUI::new`]); nenhuma outra parte
/// da lib precisa saber do widget.
pub fn builtin_components() -> Vec<Box<dyn Component>> {
    vec![
        Box::new(Accordion),
        Box::new(AccordionItem),
        Box::new(Alert),
        Box::new(Avatar),
        Box::new(Badge),
        Box::new(ButtonBox),
        Box::new(Card),
        Box::new(Chip),
        Box::new(ColorDialog),
        Box::new(Command),
        Box::new(CommandLink),
        Box::new(DescriptionList),
        Box::new(Drawer),
        Box::new(DropdownButton),
        Box::new(Field),
        Box::new(FontDialog),
        Box::new(FontSelect),
        Box::new(Frame),
        Box::new(GroupBox),
        Box::new(InputDialog),
        Box::new(InputGroup),
        Box::new(Kbd),
        Box::new(ListView),
        Box::new(NotificationDot),
        Box::new(ProgressDialog),
        Box::new(RadioGroup),
        Box::new(RoundButton),
        Box::new(SizeGrip),
        Box::new(Skeleton),
        Box::new(SpinBox),
        Box::new(SplashScreen),
        Box::new(StackView),
        Box::new(StatusBar),
        Box::new(TabBar),
        Box::new(Tabs),
        Box::new(ToolBar),
        Box::new(ToolBox),
        Box::new(ToolBoxItem),
        Box::new(ToolButton),
        Box::new(SubtitleStyle),
        Box::new(VideoPlayer),
        Box::new(Wizard),
    ]
}

/// O mesmo widget publicado sob um **segundo nome, todo em minúsculas**:
/// `groupbox` além de `GroupBox`, `toolbutton` além de `ToolButton`.
///
/// # Por que precisa de um wrapper
///
/// Primitiva e builtin resolvem por caminhos diferentes. Uma primitiva casa num
/// `match` de tags que já lista as grafias à mão (`"TextInput" | "textinput" |
/// "Input" | …` em `parser.rs`), então `textinput` sempre funcionou. Um
/// builtin, não: a tag desconhecida vira uma referência de componente resolvida
/// por `parsed_templates.get(name)` — igualdade exata de string. Sem um segundo
/// registro, `groupbox` não seria um widget em minúsculas, seria um
/// `UnknownComponent`.
///
/// A grafia escolhida é a **concatenada** (`groupbox`, `toolbutton`), não
/// `group_box`: é a que as primitivas do motor já usam para os nomes em inglês
/// (`textinput`, `progressbar`, `contextmenu`, `menuitem`). O `snake_case` no
/// motor é a convenção dos apelidos em **português** (`barra_progresso`,
/// `entrada_texto`).
///
/// # O que o alias delega
///
/// Tudo o que tem efeito: `template`, `init` e todos os hooks de comportamento.
/// O alias é um registro independente no mapa de componentes, com sua própria
/// instância — o que importa porque as ações carregam o nome pelo qual a tag
/// foi resolvida (`namespace_action`): escrever `tabbar` produz
/// `tabbar::pick:aba|rede`, e é a instância registrada sob `tabbar` que recebe
/// esse `update`. Como todo builtin desta lib é sem estado (o estado mora em
/// chaves que o app nomeia), as duas instâncias serem separadas não muda nada.
///
/// `children()` **não** é delegado: os filhos já são registrados pelo cadastro
/// do nome canônico, e repassá-los aqui os registraria duas vezes. Nenhum
/// builtin da lib tem filhos hoje.
struct Alias {
    nome: String,
    inner: Box<dyn Component>,
}

impl Component for Alias {
    fn name(&self) -> &str {
        &self.nome
    }
    fn template(&self) -> Template {
        self.inner.template()
    }
    fn init(&mut self, ctx: &mut Context) {
        self.inner.init(ctx);
    }
    fn update(&mut self, action: &str, value: Option<&str>, ctx: &mut Context) {
        self.inner.update(action, value, ctx);
    }
    fn on_form_submit(&mut self, action: &str, ctx: &mut Context) {
        self.inner.on_form_submit(action, ctx);
    }
    fn on_broadcast(&mut self, event: &str, payload: &str, ctx: &mut Context) {
        self.inner.on_broadcast(event, payload, ctx);
    }
}

/// Os aliases em minúsculas de [`builtin_components`] — um por widget cujo nome
/// canônico tenha maiúscula. `GlacierUI::new` registra estes **depois** dos
/// canônicos, e ambos entram no conjunto de nomes builtin, então a regra de
/// override vale igual para as duas grafias: um `register`/`import` do app com
/// esse nome vence.
pub fn builtin_aliases() -> Vec<Box<dyn Component>> {
    builtin_components()
        .into_iter()
        .map(|c| {
            let minusculo = c.name().to_lowercase();
            if minusculo == c.name() {
                // Já nasceu em minúsculas (os corpos internos `__inputdialog`, `__progressdialog`…):
                // é registrado como está. Antes só os nomes com maiúscula entravam, e estes ficavam
                // de fora — `pedir_texto`/`escolher_cor`/o progresso deixaram de montar o corpo.
                c
            } else {
                Box::new(Alias {
                    nome: minusculo,
                    inner: c,
                }) as Box<dyn Component>
            }
        })
        .collect()
}

/// O template de um embutido, parseado na primeira vez que alguém o usa e guardado para o
/// processo todo. Parsear os quarenta ao criar o motor custava mais do que o `.gv` do app
/// inteiro, em cada janela, e uma tela usa meia dúzia.
///
/// Um registro do app com o mesmo nome está em `RenderInputs`, que se consulta antes.
pub(crate) fn template(nome: &str) -> Option<&'static UiNode> {
    type Guardado = (String, OnceLock<UiNode>);
    static TODOS: LazyLock<HashMap<String, Guardado>> = LazyLock::new(|| {
        builtin_aliases()
            .iter()
            .filter_map(|c| match c.template() {
                Template::Inline(gv) => Some((c.name().to_string(), (gv, OnceLock::new()))),
                Template::File(_) => None,
            })
            .collect()
    });
    let (gv, pronto) = TODOS.get(nome)?;
    Some(pronto.get_or_init(|| {
        crate::perf::fase(crate::perf::Fase::Embutidos, || {
            let xml = crate::gv::desugar_inline(gv);
            xml.and_then(|xml| crate::parse_markup(None, &xml))
                .unwrap_or_else(|e| panic!("o componente embutido '{nome}' não parseia: {e}"))
                .0
        })
    }))
}

/// As folhas `style(global = true)` dos embutidos, com a chave de cada uma, para instalar
/// num motor novo. O texto delas é gerado junto com [`compilado`], para não parsear o `.gv`
/// de todos só para achá-las.
pub(crate) fn folhas() -> &'static [(String, StyleSheet)] {
    static PRONTAS: LazyLock<Vec<(String, StyleSheet)>> = LazyLock::new(|| {
        compilado::FOLHAS
            .iter()
            .map(|(chave, css)| {
                let folha = StyleSheet::parse_in(css, None, 1)
                    .unwrap_or_else(|e| panic!("a folha embutida {chave}: {e}"));
                (chave.to_string(), folha)
            })
            .collect()
    });
    &PRONTAS
}

#[cfg(test)]
mod testes_compilado {
    /// O registro de um embutido pula o que só o registro de um componente do app faz:
    /// declarações, imports, folhas locais, `@media` do template e filhos. As folhas globais
    /// chegam por [`super::folhas`].
    #[test]
    fn embutido_so_tem_markup() {
        for b in super::builtin_aliases() {
            let nome = b.name();
            let t = super::template(nome).unwrap_or_else(|| panic!("{nome} sem template"));
            assert!(b.children().is_empty(), "{nome} tem `children`");
            let media = crate::eval::media_do_template(t);
            assert!(media == Default::default(), "{nome} lê a media");
            let crate::Template::Inline(gv) = b.template() else {
                unreachable!()
            };
            for tag in ["resources", "dialog", "script", "viewmodel", "screen"] {
                assert!(
                    !gv.lines().any(|l| l.trim_start().starts_with(tag)),
                    "{nome} declara `{tag}`"
                );
            }
        }
    }

    #[test]
    fn embutidos_compilados_em_dia() {
        let mut c = glacier_markup::aot::Coleta::default();
        for b in super::builtin_components() {
            if let crate::Template::Inline(gv) = b.template() {
                c.gv(&gv).unwrap_or_else(|e| panic!("{}: {e}", b.name()));
            }
        }
        assert!(c.recusados.is_empty(), "{:?}", c.recusados);
        let mut folhas = String::new();
        for b in super::builtin_aliases() {
            let nome = b.name();
            for (chave, css) in crate::folhas_globais_de(nome, super::template(nome).unwrap()) {
                folhas.push_str(&format!("    ({chave:?}, {css:?}),\n"));
            }
        }
        let novo = format!(
            "//! Gerado de `src/builtins`; não edite. Ver `mod.rs`.\n\n\
             pub(crate) static TEXTOS: &[crate::aot::Texto] = {};\n\n\
             pub(crate) static FOLHAS: &[(&str, &str)] = &[\n{folhas}];\n",
            c.gera("crate").trim_end()
        );
        let arquivo = concat!(env!("CARGO_MANIFEST_DIR"), "/src/builtins/compilado.rs");
        if std::env::var_os("GLACIER_REGERA").is_some() {
            std::fs::write(arquivo, &novo).unwrap();
        }
        let atual = std::fs::read_to_string(arquivo).unwrap();
        assert!(
            atual == novo,
            "os embutidos mudaram: GLACIER_REGERA=1 cargo test --lib embutidos_compilados_em_dia"
        );
    }
}
