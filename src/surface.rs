//! `surface`: a grade de **células** em que cada filho mora num retângulo
//! `(column, row, width, height)`, se arrasta para outra célula e se seleciona —
//! a área de trabalho e a pasta de ícones. Exemplo e contrato em
//! `docs/PRIMITIVAS.md` ("surface").
//!
//! O arrasto e o laço moram no estado do widget: mover o mouse só pede um
//! redesenho, e o app ouve uma vez, ao soltar. Quem decide o que fazer com uma
//! colisão é o app — a `surface` manda onde cada item está (inclusive os que ela
//! mesma acomodou) e onde o arrastado caiu.
//!
//! Arrastar um item **selecionado** leva junto os demais selecionados: todos
//! acompanham o mouse, cada um com o seu destino marcado, e o grupo para inteiro
//! na borda da grade. Quem os reposiciona é o app, pelas `keys` do `on_move`.

use std::collections::HashSet;

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::keyboard::{self, key::Named};
use iced::{Border, Color, Element, Event, Length, Padding, Point, Rectangle, Size, Vector, mouse};
use serde_json::{Value, json};

use crate::widget::EngineMessage;

/// Quanto o mouse anda apertado antes de um clique virar arrasto.
pub(crate) const LIMIAR: f32 = 6.0;

/// Um item da grade, como o app o declarou em `items`.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub key: String,
    /// A célula (a partir de 1); `None` = a primeira livre.
    pub celula: Option<(usize, usize)>,
    pub largura: usize,
    pub altura: usize,
    pub selecionado: bool,
    pub arrastavel: bool,
    /// Altura, em px a partir do topo, da faixa que arrasta. `None` = o item todo.
    pub alca: Option<f32>,
}

/// Onde um item ficou: coluna e linha a partir de 1, tamanho em células.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lugar {
    pub coluna: usize,
    pub linha: usize,
    pub largura: usize,
    pub altura: usize,
}

impl Lugar {
    fn celulas(self) -> impl Iterator<Item = (usize, usize)> {
        (self.linha..self.linha + self.altura)
            .flat_map(move |l| (self.coluna..self.coluna + self.largura).map(move |c| (c, l)))
    }
}

/// Lê a lista de itens. Um item sem `key` usa o índice dele.
pub fn itens_de(json: &str) -> Vec<Item> {
    let Ok(Value::Array(lista)) = serde_json::from_str::<Value>(json) else {
        return Vec::new();
    };
    let numero = |v: &Value, k: &str| -> Option<f64> {
        match v.get(k)? {
            Value::Number(n) => n.as_f64(),
            Value::String(s) => s.trim().parse().ok(),
            _ => None,
        }
    };
    let celula = |v: &Value, k: &str| numero(v, k).filter(|n| *n >= 1.0).map(|n| n as usize);
    let verdade = |v: &Value, k: &str| match v.get(k) {
        Some(Value::Bool(b)) => Some(*b),
        Some(Value::String(s)) => Some(s == "true"),
        _ => None,
    };
    lista
        .iter()
        .enumerate()
        .map(|(i, v)| Item {
            key: match v.get("key") {
                Some(Value::String(s)) => s.clone(),
                Some(Value::Number(n)) => n.to_string(),
                _ => i.to_string(),
            },
            celula: celula(v, "column").zip(celula(v, "row")),
            largura: celula(v, "width").unwrap_or(1),
            altura: celula(v, "height").unwrap_or(1),
            selecionado: verdade(v, "selected").unwrap_or(false),
            arrastavel: verdade(v, "movable").unwrap_or(true),
            alca: numero(v, "handle").map(|n| n as f32).filter(|n| *n > 0.0),
        })
        .collect()
}

/// Acomoda os itens em `colunas` colunas, sem sobreposição. Quem tem célula e
/// cabe nela fica; quem não tem, não cabe (a janela encolheu) ou chegou a uma
/// célula já ocupada vai para a primeira livre, em ordem de leitura. A grade
/// cresce para baixo. Nada disso altera as células que o app declarou.
pub fn acomoda(itens: &[Item], colunas: usize) -> Vec<Lugar> {
    let colunas = colunas.max(1);
    let mut ocupadas: HashSet<(usize, usize)> = HashSet::new();
    let mut lugares: Vec<Option<Lugar>> = itens
        .iter()
        .map(|item| {
            let (coluna, linha) = item.celula?;
            let lugar = Lugar {
                coluna,
                linha,
                largura: item.largura.min(colunas),
                altura: item.altura,
            };
            if coluna + lugar.largura > colunas + 1
                || lugar.celulas().any(|c| ocupadas.contains(&c))
            {
                return None;
            }
            ocupadas.extend(lugar.celulas());
            Some(lugar)
        })
        .collect();
    // Depois de um 1×1, o próximo 1×1 não precisa procurar do começo.
    let mut desde = 1;
    for (item, vaga) in itens.iter().zip(&mut lugares) {
        if vaga.is_some() {
            continue;
        }
        let largura = item.largura.min(colunas);
        let inicio = if largura == 1 && item.altura == 1 {
            desde
        } else {
            1
        };
        let lugar = (inicio..)
            .flat_map(|linha| (1..=colunas + 1 - largura).map(move |coluna| (coluna, linha)))
            .map(|(coluna, linha)| Lugar {
                coluna,
                linha,
                largura,
                altura: item.altura,
            })
            .find(|l| l.celulas().all(|c| !ocupadas.contains(&c)));
        if let Some(lugar) = lugar {
            if largura == 1 && item.altura == 1 {
                desde = lugar.linha;
            }
            ocupadas.extend(lugar.celulas());
            *vaga = Some(lugar);
        }
    }
    lugares.into_iter().flatten().collect()
}

/// Quem vai junto quando o item `i` é arrastado: os selecionados que se movem, se
/// `i` é um deles; senão, só ele.
fn grupo(itens: &[Item], i: usize) -> Vec<usize> {
    if !itens[i].selecionado {
        return vec![i];
    }
    (0..itens.len())
        .filter(|&j| j == i || (itens[j].selecionado && itens[j].arrastavel))
        .collect()
}

/// Segura o deslocamento `(colunas, linhas)` para nenhum item do grupo sair da
/// grade: o grupo para junto e mantém o desenho dele.
fn prende(
    lugares: &[Lugar],
    grupo: &[usize],
    andou: (isize, isize),
    colunas: usize,
) -> (isize, isize) {
    let (mut esquerda, mut direita, mut topo) = (isize::MAX, 0, isize::MAX);
    for l in grupo.iter().map(|&i| lugares[i]) {
        esquerda = esquerda.min(l.coluna as isize);
        direita = direita.max((l.coluna + l.largura) as isize);
        topo = topo.min(l.linha as isize);
    }
    let folga = colunas as isize + 1 - direita;
    (andou.0.min(folga).max(1 - esquerda), andou.1.max(1 - topo))
}

/// `nome([a])` + `v` → `nome([a,v])`: o valor do gesto entra como o último
/// argumento da ação, com o tipo dele.
pub(crate) fn com_argumento(acao: &str, valor: &Value) -> String {
    if let Some(antes) = acao.strip_suffix("()") {
        format!("{antes}([{valor}])")
    } else if let Some(antes) = acao.strip_suffix("])") {
        format!("{antes},{valor}])")
    } else {
        format!("{acao}([{valor}])")
    }
}

/// Medidas e ações; ver o [módulo](self).
#[derive(Debug, Clone)]
pub struct Opcoes {
    /// `None` = quantas couberem na largura.
    pub colunas: Option<usize>,
    /// `0` = a largura repartida entre as colunas.
    pub celula_largura: f32,
    pub celula_altura: f32,
    pub vao: f32,
    pub padding: Padding,
    pub altura: Length,
    pub cor: Color,
    pub on_move: String,
    pub on_select: String,
}

pub struct Surface<'a> {
    filhos: Vec<Element<'a, EngineMessage>>,
    itens: Vec<Item>,
    op: Opcoes,
}

/// O que o botão esquerdo apertado está fazendo.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Gesto {
    /// Apertou no item `i`: `de` é o ponto; vira arrasto se o mouse andar.
    Item {
        i: usize,
        de: Point,
        move_: bool,
    },
    Arrasto {
        i: usize,
        de: Point,
        em: Point,
    },
    Fundo {
        de: Point,
    },
    Laco {
        de: Point,
        em: Point,
    },
}

#[derive(Debug, Default)]
struct Estado {
    gesto: Option<Gesto>,
    teclas: keyboard::Modifiers,
    colunas: usize,
    largura: f32,
    lugares: Vec<Lugar>,
    /// Dentro de um `scrollable`: o vazio abaixo do último item também é fundo.
    rola: bool,
}

impl<'a> Surface<'a> {
    pub fn new(filhos: Vec<Element<'a, EngineMessage>>, mut itens: Vec<Item>, op: Opcoes) -> Self {
        // Filho e item casam pela ordem; um filho sem item entra na primeira
        // célula livre, e um item sem filho não existe.
        while itens.len() < filhos.len() {
            itens.push(Item {
                key: itens.len().to_string(),
                celula: None,
                largura: 1,
                altura: 1,
                selecionado: false,
                arrastavel: false,
                alca: None,
            });
        }
        itens.truncate(filhos.len());
        Self { filhos, itens, op }
    }

    fn passo(&self, largura: f32) -> Size {
        Size::new(largura + self.op.vao, self.op.celula_altura + self.op.vao)
    }

    fn retangulo(&self, l: Lugar, largura: f32) -> Rectangle {
        let passo = self.passo(largura);
        Rectangle {
            x: self.op.padding.left + (l.coluna - 1) as f32 * passo.width,
            y: self.op.padding.top + (l.linha - 1) as f32 * passo.height,
            width: l.largura as f32 * passo.width - self.op.vao,
            height: l.altura as f32 * passo.height - self.op.vao,
        }
    }

    /// Quantas colunas e linhas o grupo andaria se o item `i`, o que o mouse
    /// segura, fosse solto em `em`.
    fn andou(&self, estado: &Estado, i: usize, de: Point, em: Point) -> (isize, isize) {
        let lugar = estado.lugares[i];
        let caixa = self.retangulo(lugar, estado.largura) + (em - de);
        let passo = self.passo(estado.largura);
        let celula =
            |px: f32, recuo: f32, passo: f32| ((px - recuo) / passo.max(1.0)).round() as isize + 1;
        let andou = (
            celula(caixa.x, self.op.padding.left, passo.width) - lugar.coluna as isize,
            celula(caixa.y, self.op.padding.top, passo.height) - lugar.linha as isize,
        );
        prende(
            &estado.lugares,
            &grupo(&self.itens, i),
            andou,
            estado.colunas,
        )
    }

    /// Onde o item `i` cai depois de andar `(colunas, linhas)`.
    fn destino(estado: &Estado, i: usize, andou: (isize, isize)) -> Lugar {
        let lugar = estado.lugares[i];
        Lugar {
            coluna: lugar.coluna.saturating_add_signed(andou.0),
            linha: lugar.linha.saturating_add_signed(andou.1),
            ..lugar
        }
    }

    /// A ordem em que o olho lê os itens — a do `Shift+clique`.
    fn ordem(&self, estado: &Estado) -> Vec<&str> {
        let mut indices: Vec<usize> = (0..self.itens.len()).collect();
        indices.sort_by_key(|i| (estado.lugares[*i].linha, estado.lugares[*i].coluna));
        indices
            .iter()
            .map(|i| self.itens[*i].key.as_str())
            .collect()
    }

    fn selecao(&self, estado: &Estado, origem: &str, chaves: Vec<&str>) -> EngineMessage {
        EngineMessage::UiClick(com_argumento(
            &self.op.on_select,
            &json!({
                "source": origem,
                "keys": chaves,
                "ctrl": estado.teclas.command(),
                "shift": estado.teclas.shift(),
                "order": self.ordem(estado),
            }),
        ))
    }

    fn movimento(&self, estado: &Estado, i: usize, destino: Lugar) -> EngineMessage {
        let keys: Vec<&str> = grupo(&self.itens, i)
            .into_iter()
            .map(|j| self.itens[j].key.as_str())
            .collect();
        let posicoes: serde_json::Map<String, Value> = self
            .itens
            .iter()
            .zip(&estado.lugares)
            .map(|(item, l)| {
                (
                    item.key.clone(),
                    json!({
                        "column": l.coluna, "row": l.linha,
                        "width": l.largura, "height": l.altura,
                    }),
                )
            })
            .collect();
        EngineMessage::UiClick(com_argumento(
            &self.op.on_move,
            &json!({
                "key": self.itens[i].key,
                "keys": keys,
                "column": destino.coluna,
                "row": destino.linha,
                "columns": estado.colunas,
                "order": self.ordem(estado),
                "positions": posicoes,
            }),
        ))
    }

    fn item_em(&self, layout: Layout<'_>, p: Point) -> Option<usize> {
        layout.children().position(|f| f.bounds().contains(p))
    }

    fn no_laco(layout: Layout<'_>, laco: Rectangle) -> Vec<usize> {
        layout
            .children()
            .enumerate()
            .filter(|(_, f)| laco.intersects(&f.bounds()))
            .map(|(i, _)| i)
            .collect()
    }
}

fn entre(a: Point, b: Point) -> Rectangle {
    Rectangle {
        x: a.x.min(b.x),
        y: a.y.min(b.y),
        width: (a.x - b.x).abs(),
        height: (a.y - b.y).abs(),
    }
}

impl Widget<EngineMessage, iced::Theme, iced::Renderer> for Surface<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Estado>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Estado::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.filhos.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.filhos);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, self.op.altura)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let op = &self.op;
        let maximo = limits.max();
        let total = if maximo.width.is_finite() {
            maximo.width
        } else {
            limits.min().width
        };
        let util = (total - op.padding.left - op.padding.right).max(1.0);
        let colunas = op
            .colunas
            .unwrap_or_else(|| {
                if op.celula_largura > 0.0 {
                    ((util + op.vao) / (op.celula_largura + op.vao)).floor() as usize
                } else {
                    1
                }
            })
            .max(1);
        let largura = if op.celula_largura > 0.0 {
            op.celula_largura
        } else {
            ((util - op.vao * (colunas - 1) as f32) / colunas as f32).max(1.0)
        };
        let lugares = acomoda(&self.itens, colunas);
        let caixas: Vec<Rectangle> = lugares
            .iter()
            .map(|l| self.retangulo(*l, largura))
            .collect();
        let fundo = caixas.iter().map(|c| c.y + c.height).fold(0.0, f32::max);
        let filhos = self
            .filhos
            .iter_mut()
            .zip(&mut tree.children)
            .zip(&caixas)
            .map(|((filho, estado), caixa)| {
                let limites = layout::Limits::new(Size::ZERO, caixa.size());
                let no = filho.as_widget_mut().layout(estado, renderer, &limites);
                // O retângulo do item é o da célula, não o do conteúdo: é nele que
                // se clica, e é ele que o laço toca.
                layout::Node::with_children(caixa.size(), vec![no]).move_to(caixa.position())
            })
            .collect();
        let estado = tree.state.downcast_mut::<Estado>();
        estado.colunas = colunas;
        estado.largura = largura;
        estado.lugares = lugares;
        estado.rola = maximo.height.is_infinite();
        // A lista encolheu no meio do gesto.
        if let Some(Gesto::Item { i, .. } | Gesto::Arrasto { i, .. }) = estado.gesto
            && i >= self.itens.len()
        {
            estado.gesto = None;
        }
        let conteudo = Size::new(total, fundo + self.op.padding.bottom);
        layout::Node::with_children(
            limits.resolve(Length::Fill, self.op.altura, conteudo),
            filhos,
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for ((filho, estado), caixa) in self
                .filhos
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                if let Some(l) = caixa.children().next() {
                    filho
                        .as_widget_mut()
                        .operate(estado, l, renderer, operation);
                }
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, EngineMessage>,
        viewport: &Rectangle,
    ) {
        let Tree {
            state, children, ..
        } = tree;
        let estado = state.downcast_mut::<Estado>();
        let apertou = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        );
        let ja_capturado = shell.is_event_captured();
        // Ctrl/Shift+clique é da seleção: o conteúdo do item não o vê.
        let com_tecla = apertou
            && !self.op.on_select.is_empty()
            && (estado.teclas.command() || estado.teclas.shift());
        let arrastando = matches!(
            estado.gesto,
            Some(Gesto::Arrasto { .. } | Gesto::Laco { .. })
        );
        let dos_filhos = if com_tecla || arrastando {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        for ((filho, arvore), caixa) in self
            .filhos
            .iter_mut()
            .zip(children.iter_mut())
            .zip(layout.children())
        {
            if let Some(l) = caixa.children().next() {
                filho.as_widget_mut().update(
                    arvore, event, l, dos_filhos, renderer, clipboard, shell, viewport,
                );
            }
        }

        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(m)) => estado.teclas = *m,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(Named::Escape),
                ..
            }) if arrastando => {
                estado.gesto = None;
                shell.capture_event();
                shell.request_redraw();
            }
            // Um segundo botão no meio do arrasto o cancela.
            Event::Mouse(mouse::Event::ButtonPressed(_)) if arrastando => {
                estado.gesto = None;
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonPressed(
                botao @ (mouse::Button::Left | mouse::Button::Right),
            )) => {
                let Some(p) = cursor.position() else { return };
                let caixa = layout.bounds();
                let dentro =
                    caixa.contains(p) || (estado.rola && p.y >= caixa.y && viewport.contains(p));
                if ja_capturado || !dentro {
                    return;
                }
                let esquerdo = *botao == mouse::Button::Left;
                let seleciona = !self.op.on_select.is_empty();
                match self.item_em(layout, p) {
                    Some(i) => {
                        let item = &self.itens[i];
                        let topo = layout.child(i).bounds().y;
                        if esquerdo {
                            estado.gesto = Some(Gesto::Item {
                                i,
                                de: p,
                                move_: item.arrastavel
                                    && !self.op.on_move.is_empty()
                                    && item.alca.is_none_or(|a| p.y - topo <= a),
                            });
                        }
                        // Num item já selecionado o clique só vale ao soltar: ele
                        // pode ser o começo de um arrasto, ou do menu do grupo.
                        if seleciona && (com_tecla || !item.selecionado) {
                            let origem = if esquerdo { "click" } else { "context" };
                            shell.publish(self.selecao(estado, origem, vec![&item.key]));
                        }
                        // Com seleção, o clique esquerdo é da grade: deixá-lo seguir
                        // faria um `on_press` em volta ("clicar fora limpa") desfazer a
                        // escolha, e o grupo do arrasto junto. O direito segue, para o
                        // menu de contexto de fora continuar abrindo.
                        if com_tecla || (esquerdo && seleciona) {
                            shell.capture_event();
                        }
                    }
                    None if seleciona => {
                        if esquerdo {
                            estado.gesto = Some(Gesto::Fundo { de: p });
                            shell.capture_event();
                        } else {
                            shell.publish(self.selecao(estado, "background", Vec::new()));
                        }
                    }
                    None => {}
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let Some(p) = cursor.land().position() else {
                    return;
                };
                let andou = |de: Point| de.distance(p) >= LIMIAR;
                estado.gesto = match estado.gesto {
                    Some(Gesto::Item { i, de, move_: true }) if andou(de) => {
                        Some(Gesto::Arrasto { i, de, em: p })
                    }
                    Some(Gesto::Arrasto { i, de, .. }) => Some(Gesto::Arrasto { i, de, em: p }),
                    Some(Gesto::Fundo { de }) if andou(de) => Some(Gesto::Laco { de, em: p }),
                    Some(Gesto::Laco { de, .. }) => Some(Gesto::Laco { de, em: p }),
                    outro => outro,
                };
                if matches!(
                    estado.gesto,
                    Some(Gesto::Arrasto { .. } | Gesto::Laco { .. })
                ) {
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                match estado.gesto.take() {
                    Some(Gesto::Arrasto { i, de, em }) => {
                        let caixa = layout.bounds();
                        // Soltar fora da grade desiste.
                        let dentro = em.x >= caixa.x
                            && em.x <= caixa.x + caixa.width
                            && em.y >= caixa.y
                            && (viewport.contains(em) || caixa.contains(em));
                        let destino = Self::destino(estado, i, self.andou(estado, i, de, em));
                        if dentro && destino != estado.lugares[i] {
                            shell.publish(self.movimento(estado, i, destino));
                        }
                        shell.capture_event();
                        shell.request_redraw();
                    }
                    Some(Gesto::Laco { de, em }) => {
                        let chaves = Self::no_laco(layout, entre(de, em))
                            .into_iter()
                            .map(|i| self.itens[i].key.as_str())
                            .collect();
                        shell.publish(self.selecao(estado, "rect", chaves));
                        shell.capture_event();
                        shell.request_redraw();
                    }
                    Some(Gesto::Fundo { .. }) => {
                        shell.publish(self.selecao(estado, "background", Vec::new()));
                    }
                    Some(Gesto::Item { i, .. })
                        if !self.op.on_select.is_empty()
                            && self.itens[i].selecionado
                            && self.itens.iter().filter(|o| o.selecionado).count() > 1
                            && !(estado.teclas.command() || estado.teclas.shift()) =>
                    {
                        shell.publish(self.selecao(estado, "click", vec![&self.itens[i].key]));
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let estado = tree.state.downcast_ref::<Estado>();
        match estado.gesto {
            Some(Gesto::Arrasto { .. }) => return mouse::Interaction::Grabbing,
            Some(Gesto::Laco { .. }) => return mouse::Interaction::Crosshair,
            _ => {}
        }
        self.filhos
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .filter_map(|((filho, estado), caixa)| {
                let l = caixa.children().next()?;
                Some(
                    filho
                        .as_widget()
                        .mouse_interaction(estado, l, cursor, viewport, renderer),
                )
            })
            .max()
            .unwrap_or_default()
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let estado = tree.state.downcast_ref::<Estado>();
        let arrastado = match estado.gesto {
            Some(Gesto::Arrasto { i, de, em }) => Some((i, de, em)),
            _ => None,
        };
        let cursor = if estado.gesto.is_some() && arrastado.is_some() {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        let desenha = |renderer: &mut iced::Renderer, i: usize, viewport: &Rectangle| {
            if let Some(l) = layout.child(i).children().next() {
                self.filhos[i].as_widget().draw(
                    &tree.children[i],
                    renderer,
                    theme,
                    style,
                    l,
                    cursor,
                    viewport,
                );
            }
        };
        let levados = arrastado.map_or_else(Vec::new, |(i, ..)| grupo(&self.itens, i));
        for (i, caixa) in layout.children().enumerate() {
            if levados.contains(&i) || !caixa.bounds().intersects(viewport) {
                continue;
            }
            desenha(renderer, i, viewport);
        }
        if let Some((i, de, em)) = arrastado {
            let andou = self.andou(estado, i, de, em);
            renderer.with_layer(*viewport, |renderer| {
                for &j in &levados {
                    let alvo = self.retangulo(Self::destino(estado, j, andou), estado.largura)
                        + (layout.position() - Point::ORIGIN);
                    moldura(renderer, alvo, self.op.cor, 6.0);
                }
                let salto: Vector = em - de;
                renderer.with_translation(salto, |renderer| {
                    for &j in &levados {
                        desenha(renderer, j, &(*viewport - salto));
                    }
                });
            });
        }
        if let Some(Gesto::Laco { de, em }) = estado.gesto {
            let laco = entre(de, em);
            renderer.with_layer(*viewport, |renderer| {
                for i in Self::no_laco(layout, laco) {
                    moldura(renderer, layout.child(i).bounds(), self.op.cor, 6.0);
                }
                moldura(renderer, laco, self.op.cor, 0.0);
            });
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, EngineMessage, iced::Theme, iced::Renderer>> {
        let camadas: Vec<_> = self
            .filhos
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
            .filter_map(|((filho, estado), caixa)| {
                let l = caixa.children().next()?;
                filho
                    .as_widget_mut()
                    .overlay(estado, l, renderer, viewport, translation)
            })
            .collect();
        (!camadas.is_empty()).then(|| overlay::Group::with_children(camadas).overlay())
    }
}

/// Corpo translúcido e borda sólida, na mesma cor.
pub(crate) fn moldura(renderer: &mut iced::Renderer, bounds: Rectangle, cor: Color, raio: f32) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border: Border {
                color: cor,
                width: 1.0,
                radius: raio.into(),
            },
            ..Default::default()
        },
        Color { a: 0.18, ..cor },
    );
}

impl<'a> From<Surface<'a>> for Element<'a, EngineMessage> {
    fn from(s: Surface<'a>) -> Self {
        Element::new(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lugares(json: &str, colunas: usize) -> Vec<(usize, usize)> {
        acomoda(&itens_de(json), colunas)
            .iter()
            .map(|l| (l.coluna, l.linha))
            .collect()
    }

    #[test]
    fn sem_celula_entra_na_primeira_livre() {
        assert_eq!(
            lugares(
                r#"[{"key":"a"},{"key":"b","column":1,"row":1},{"key":"c"}]"#,
                2
            ),
            vec![(2, 1), (1, 1), (1, 2)]
        );
    }

    #[test]
    fn celula_ocupada_ou_fora_da_grade_cai_na_livre() {
        assert_eq!(
            lugares(
                r#"[{"column":1,"row":1},{"column":1,"row":1},{"column":9,"row":1}]"#,
                2
            ),
            vec![(1, 1), (2, 1), (1, 2)]
        );
    }

    #[test]
    fn bloco_nao_sobrepoe_e_encolhe_na_grade_estreita() {
        let itens = itens_de(
            r#"[{"column":2,"row":1,"width":4,"height":2},{"column":1,"row":1},{"key":"c"}]"#,
        );
        let l = acomoda(&itens, 3);
        assert_eq!((l[0].coluna, l[0].linha, l[0].largura), (1, 2, 3));
        assert_eq!((l[2].coluna, l[2].linha), (2, 1));
    }

    #[test]
    fn grupo_so_quando_o_segurado_esta_selecionado() {
        let itens = itens_de(
            r#"[{"key":"a","selected":true},{"key":"b"},{"key":"c","selected":true},
                {"key":"d","selected":true,"movable":false}]"#,
        );
        assert_eq!(grupo(&itens, 0), vec![0, 2]);
        assert_eq!(grupo(&itens, 1), vec![1]);
    }

    #[test]
    fn grupo_para_inteiro_na_borda() {
        let lugar = |coluna, linha| Lugar {
            coluna,
            linha,
            largura: 1,
            altura: 1,
        };
        let lugares = [lugar(2, 3), lugar(4, 2)];
        assert_eq!(prende(&lugares, &[0, 1], (9, 9), 6), (2, 9));
        assert_eq!(prende(&lugares, &[0, 1], (-9, -9), 6), (-1, -1));
    }

    #[test]
    fn argumento_do_gesto_entra_no_fim() {
        assert_eq!(com_argumento("f()", &json!({"a":1})), r#"f([{"a":1}])"#);
        assert_eq!(com_argumento(r#"f(["x"])"#, &json!(2)), r#"f(["x",2])"#);
        assert_eq!(com_argumento("f", &json!("s")), r#"f(["s"])"#);
    }
}
