//! Cards, panels, grids, scrolling, splitting and the things that open and close.

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnimationExt as _, BoxShadow, ClickEvent, Div, DragMoveEvent, Render, ScrollHandle, Stateful, prelude::*,
};

pub use gpui_kit::base::{GridArea, GridItem, GridLayout, GridLayoutEvent, GridLayoutState};
use gpui_kit::base::Transition;
use crate::components::button::focus_ring;
use crate::components::button::{Button, ButtonVariant, Size};
use crate::prelude::*;
use crate::presence::presence;
use crate::reveal::{Appear, Easing, Entrance, Motion, OnView, defaults, on_view};
use crate::reveal::{Played, played};
use crate::scroll::{Scrollbar, ScrollbarStyle};
use crate::state::{keyed, sub_id, update};

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Shadows drawn at a fraction of their strength.
fn faded(shadows: Vec<BoxShadow>, v: f32) -> Vec<BoxShadow> {
    shadows
        .into_iter()
        .map(|mut s| {
            s.color = s.color.opacity(v.clamp(0.0, 1.0));
            s
        })
        .collect()
}

// ---------------------------------------------------------------- Entrances and scrolling

/// Past this many, items arrive together, so a long list does not keep anyone waiting.
const STAGGER_CAP: usize = 14;

/// An [`Appear`] for item `index` of `count`; `None` follows the app-wide motion.
pub(crate) fn appear(id: ElementId, motion: Option<Motion>, index: usize, count: usize) -> Appear {
    let appear = Appear::new(id).index(index.min(STAGGER_CAP - 1), count.clamp(1, STAGGER_CAP));
    match motion {
        Some(motion) => appear.motion(motion),
        None => appear,
    }
}

/// How far item `ix` has arrived when the clock reads `t`. Nothing moves before it is `shown`.
pub(crate) fn arrived(how: Motion, shown: bool, t: f32, ix: usize, count: usize) -> f32 {
    if how.entrance == Entrance::None {
        1.0
    } else if shown {
        let count = count.clamp(1, STAGGER_CAP);
        how.progress(t, ix.min(count - 1), count)
    } else {
        0.0
    }
}

/// Give `el` the entrance of item `ix`, on the clock of a component already watched by `view`.
pub(crate) fn arrive<E: Styled + IntoElement + 'static>(
    view: &OnView,
    how: Motion,
    part: impl std::fmt::Display,
    ix: usize,
    count: usize,
    el: E,
) -> Played<E> {
    let shown = view.shown;
    played(
        el,
        sub_id(&view.id, &part),
        sub_id(&view.key, part),
        how.length_ms(count.clamp(1, STAGGER_CAP)),
        move |el, t| how.style(el, arrived(how, shown, t, ix, count)),
    )
}

/// An icon that pops to size a moment after its surroundings arrive.
pub(crate) fn pop_icon(
    view: &OnView,
    how: Motion,
    part: impl std::fmt::Display,
    name: SharedString,
    size: f32,
    color: Hsla,
) -> AnyElement {
    let shown = view.shown;
    let clock = how.easing(Easing::Linear).delay(how.delay_ms + 140);
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size))
        .with_animation(sub_id(&view.key, part), clock.animation(1), move |d, t| {
            let v = motion::ease_out_back(arrived(clock, shown, t, 0, 1));
            d.child(Icon::new(name.clone()).size(size * v.max(0.05)).color(color))
        })
        .into_any_element()
}

/// Cap `content` at `max_height`, scrolling under a [`Scrollbar`] past it.
pub(crate) fn scroll_box(
    id: &ElementId,
    max_height: Option<f32>,
    style: ScrollbarStyle,
    content: Stateful<Div>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let Some(height) = max_height else {
        return content.into_any_element();
    };
    let handle = keyed(sub_id(id, "scroll-handle"), window, cx, ScrollHandle::new)
        .read(cx)
        .clone();
    div()
        .relative()
        .w_full()
        .child(
            content
                .max_h(px(height))
                .overflow_y_scroll()
                .track_scroll(&handle),
        )
        .child(Scrollbar::new(sub_id(id, "scrollbar"), &handle).style(style))
        .into_any_element()
}

/// Stands in for the cursor while a handle is dragged; draws nothing.
#[derive(Clone)]
struct HandleDrag(ElementId);

impl Render for HandleDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

// ---------------------------------------------------------------- Card

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CardVariant {
    /// A border and a small shadow.
    #[default]
    Outlined,
    /// No border, a deeper shadow.
    Elevated,
    /// A tinted fill.
    Soft,
    /// Nothing until the pointer is on it.
    Ghost,
    /// Text colour as the fill and the page colour as the text: a dark card on a light page.
    Inverted,
    /// The accent gradient as the fill, white text.
    Gradient,
}

/// What a hoverable [`Card`] does under the pointer.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CardHover {
    /// Rises with a deeper shadow.
    #[default]
    Lift,
    /// Stays put and glows in the accent colour.
    Glow,
    /// Stays put; only the border takes the accent.
    Border,
}

/// A surface for one thing. `.hoverable()` lifts it under the pointer.
#[derive(IntoElement)]
pub struct Card {
    id: ElementId,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    action: Option<AnyElement>,
    footer: Option<AnyElement>,
    width: Option<f32>,
    fill: bool,
    hover_fx: CardHover,
    hoverable: bool,
    on_click: Option<Click>,
    variant: CardVariant,
    tone: Option<Tone>,
    radius: Option<f32>,
    padding: f32,
    motion: Option<Motion>,
    index: (usize, usize),
    children: Vec<AnyElement>,
}

impl Card {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Card {
            id: id.into(),
            title: None,
            subtitle: None,
            action: None,
            footer: None,
            width: None,
            fill: false,
            hover_fx: CardHover::Lift,
            hoverable: false,
            on_click: None,
            variant: CardVariant::Outlined,
            tone: None,
            radius: None,
            padding: -1.0,
            motion: None,
            index: (0, 1),
            children: Vec::new(),
        }
    }

    pub fn variant(mut self, variant: CardVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Colour the border, the soft fill and the hover.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Space inside the edges, in pixels. Without it the padding is 16 scaled by the density.
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// How it arrives when scrolled into view.
    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    /// Arrive as item `index` of `count`, after the ones before it.
    pub fn index(mut self, index: usize, count: usize) -> Self {
        self.index = (index, count);
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Something in the top right corner.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Share the room of a row with the other filling cards, instead of keeping the size of
    /// the content.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }

    /// What the pointer does to a hoverable card.
    pub fn hover_effect(mut self, fx: CardHover) -> Self {
        self.hover_fx = fx;
        self
    }

    pub fn hoverable(mut self) -> Self {
        self.hoverable = true;
        self
    }

    /// Also makes the card hoverable.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self.hoverable = true;
        self
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let hovered = keyed(sub_id(&self.id, "hover"), window, cx, || false);
        let hover = self.hoverable && *hovered.read(cx);
        let has_head = self.title.is_some() || self.action.is_some();

        let head = div()
            .flex()
            .items_start()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .min_w_0()
                    .when_some(self.title, |d, title| {
                        d.child(
                            div()
                                .text_size(px(15.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title),
                        )
                    })
                    .when_some(self.subtitle, |d, sub| {
                        d.child(div().text_size(px(12.0)).text_color(t.fg_muted).child(sub))
                    }),
            )
            .when_some(self.action, |d, action| d.child(action));

        let card = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_col()
            .flex_grow(1.0)
            .min_w_0()
            .overflow_hidden()
            .gap_3()
            .p(px(if self.padding < 0.0 { t.space(16.0) } else { self.padding }))
            .when_some(self.width, |d, w| d.w(px(w)))
            .rounded(px(self.radius.unwrap_or(t.radius + 4.0)))
            .border_1()
            .bg(match self.variant {
                CardVariant::Outlined | CardVariant::Elevated => t.surface.into(),
                CardVariant::Soft => self.tone.map_or(t.surface_raised, |tone| t.soft(tone)).into(),
                CardVariant::Ghost => t.surface.opacity(0.0).into(),
                CardVariant::Inverted => t.fg.into(),
                CardVariant::Gradient => linear_gradient(
                    135.0,
                    linear_color_stop(t.accent, 0.0),
                    linear_color_stop(t.accent_to, 1.0),
                ),
            })
            .when(matches!(self.variant, CardVariant::Inverted | CardVariant::Gradient), |d| {
                d.text_color(if self.variant == CardVariant::Gradient { hsla(0.0, 0.0, 1.0, 1.0) } else { t.bg })
            })
            .when(has_head, |d| d.child(head))
            .children(self.children)
            .when_some(self.footer, |d, footer| {
                d.child(div().pt_3().border_t_1().border_color(t.border).child(footer))
            })
            .when_some(self.on_click, |d, click| {
                d.cursor_pointer()
                    .on_click(move |event, window, cx| click(event, window, cx))
            });

        let accent = self.tone.map_or(t.accent, |tone| t.tone(tone));
        let (rest, base) = match self.variant {
            CardVariant::Outlined => (self.tone.map_or(t.border, |_| accent.opacity(0.4)), t.shadow_sm()),
            CardVariant::Elevated | CardVariant::Inverted | CardVariant::Gradient => {
                (t.border.opacity(0.0), t.shadow_md())
            }
            CardVariant::Soft | CardVariant::Ghost => (t.border.opacity(0.0), Vec::new()),
        };
        let over = motion::mix(t.border, accent, 0.55);
        let lift = t.shadow_lg();
        let fx = self.hover_fx;
        let th = t.clone();
        let lifted = card.with_spring(
            sub_id(&self.id, "lift"),
            motion::spring(motion::SMOOTH, if hover { 1.0 } else { 0.0 }),
            move |card, v| {
                let v = v.clamp(0.0, 1.0);
                let card = card.border_color(motion::mix(rest, over, v));
                match fx {
                    CardHover::Lift => card
                        .top(px(-3.0 * v))
                        .shadow(if v > 0.01 { faded(lift.clone(), v) } else { base.clone() }),
                    CardHover::Glow => card.shadow(if v > 0.01 { th.glow(accent, 0.6 * v) } else { base.clone() }),
                    CardHover::Border => card.shadow(base.clone()),
                }
            },
        );
        let fill = self.fill;
        let body = appear(
            sub_id(&self.id, "appear"),
            self.motion,
            self.index.0,
            self.index.1,
        )
        // The hover area stays put, so the card cannot lift itself off the pointer.
        .child(
            div()
                .id(sub_id(&self.id, "hit"))
                .flex()
                .flex_col()
                .flex_none()
                .when(fill, |d| d.w_full())
                .on_hover(move |over, _, cx| {
                    let over = *over;
                    update(&hovered, cx, |h| *h = over);
                })
                .child(lifted),
        );
        if fill {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(body)
                .into_any_element()
        } else {
            body.into_any_element()
        }
    }
}

// ---------------------------------------------------------------- Panel

/// A titled block with a header bar, optionally foldable.
#[derive(IntoElement)]
pub struct Panel {
    id: ElementId,
    title: SharedString,
    icon: Option<SharedString>,
    action: Option<AnyElement>,
    collapsible: bool,
    radius: Option<f32>,
    motion: Option<Motion>,
    children: Vec<AnyElement>,
}

impl Panel {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Panel {
            id: id.into(),
            title: title.into(),
            icon: None,
            action: None,
            collapsible: false,
            radius: None,
            motion: None,
            children: Vec::new(),
        }
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn collapsible(mut self) -> Self {
        self.collapsible = true;
        self
    }
}

impl ParentElement for Panel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Panel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let folded = keyed(sub_id(&self.id, "folded"), window, cx, || false);
        let open = !*folded.read(cx);
        let collapsible = self.collapsible;
        let body = div().flex().flex_col().gap_3().p_4().children(self.children);

        let head = div()
            .id(sub_id(&self.id, "head"))
            .flex()
            .items_center()
            .gap_2()
            .px_4()
            .py_2()
            .bg(t.surface_raised)
            .when_some(self.icon, |d, name| {
                d.child(Icon::new(name).size(15.0).color(t.accent))
            })
            .child(div().flex_1().font_weight(FontWeight::SEMIBOLD).child(self.title))
            .when_some(self.action, |d, action| d.child(action))
            .when(collapsible, |d| {
                d.cursor_pointer()
                    .child(div().with_spring(
                        sub_id(&self.id, "chevron"),
                        motion::spring(motion::SNAPPY, if open { 0.0 } else { -0.25 }),
                        |d, v| d.child(Icon::new("chevron-down").size(15.0).rotate(v)),
                    ))
                    .on_click(move |_, _, cx| update(&folded, cx, |f| *f = !*f))
            });

        let panel = div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .rounded(px(self.radius.unwrap_or(t.radius)))
            .border_1()
            .border_color(t.border)
            .bg(t.surface)
            .child(head)
            .child(if collapsible {
                Collapsible::new(sub_id(&self.id, "body"))
                    .open(open)
                    .child(body)
                    .into_any_element()
            } else {
                body.into_any_element()
            });
        appear(sub_id(&self.id, "appear"), self.motion, 0, 1).child(panel)
    }
}

// ---------------------------------------------------------------- Stack and Grid

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum StackAlign {
    #[default]
    Stretch,
    Start,
    Center,
    End,
}

/// Children in one direction with even gaps.
#[derive(IntoElement)]
pub struct Stack {
    horizontal: bool,
    gap: f32,
    align: StackAlign,
    between: bool,
    wrap: bool,
    children: Vec<AnyElement>,
}

impl Stack {
    pub fn vertical() -> Self {
        Stack {
            horizontal: false,
            gap: 12.0,
            align: StackAlign::Stretch,
            between: false,
            wrap: false,
            children: Vec::new(),
        }
    }

    pub fn horizontal() -> Self {
        Stack {
            horizontal: true,
            align: StackAlign::Center,
            ..Stack::vertical()
        }
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn align(mut self, align: StackAlign) -> Self {
        self.align = align;
        self
    }

    /// Push the children to both ends.
    pub fn between(mut self) -> Self {
        self.between = true;
        self
    }

    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }
}

impl ParentElement for Stack {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Stack {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let horizontal = self.horizontal;
        div()
            .flex()
            .map(|d| if horizontal { d.flex_row() } else { d.flex_col() })
            .gap(px(self.gap))
            .map(|d| match self.align {
                StackAlign::Stretch => d,
                StackAlign::Start => d.items_start(),
                StackAlign::Center => d.items_center(),
                StackAlign::End => d.items_end(),
            })
            .when(self.between, |d| d.justify_between())
            .when(self.wrap, |d| d.flex_wrap())
            .children(self.children)
    }
}

/// Equal columns.
#[derive(IntoElement)]
pub struct Grid {
    cols: u16,
    gap: f32,
    children: Vec<AnyElement>,
}

impl Grid {
    pub fn new(cols: u16) -> Self {
        Grid {
            cols: cols.max(1),
            gap: 12.0,
            children: Vec::new(),
        }
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
}

impl ParentElement for Grid {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Grid {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .grid()
            .grid_cols(self.cols)
            .gap(px(self.gap))
            .w_full()
            .children(self.children)
    }
}

// ---------------------------------------------------------------- BentoGrid

/// One tile of a [`BentoGrid`].
pub struct BentoCell {
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<SharedString>,
    cols: u16,
    rows: u16,
    content: Option<AnyElement>,
}

impl BentoCell {
    pub fn new(title: impl Into<SharedString>) -> Self {
        BentoCell {
            title: title.into(),
            description: None,
            icon: None,
            cols: 1,
            rows: 1,
            content: None,
        }
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn span(mut self, cols: u16, rows: u16) -> Self {
        self.cols = cols.max(1);
        self.rows = rows.max(1);
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

/// Feature tiles of mixed sizes that light up under the pointer.
#[derive(IntoElement)]
pub struct BentoGrid {
    id: ElementId,
    cols: u16,
    row_height: f32,
    gap: f32,
    radius: Option<f32>,
    motion: Option<Motion>,
    cells: Vec<BentoCell>,
}

impl BentoGrid {
    pub fn new(id: impl Into<ElementId>) -> Self {
        BentoGrid {
            id: id.into(),
            cols: 3,
            row_height: 130.0,
            gap: 12.0,
            radius: None,
            motion: None,
            cells: Vec::new(),
        }
    }

    pub fn cols(mut self, cols: u16) -> Self {
        self.cols = cols.max(1);
        self
    }

    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn cell(mut self, cell: BentoCell) -> Self {
        self.cells.push(cell);
        self
    }
}

impl RenderOnce for BentoGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let gap = self.gap;
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let count = self.cells.len();
        let mut grid = div()
            .relative()
            .grid()
            .grid_cols(self.cols)
            .gap(px(gap))
            .w_full()
            .child(view.probe());
        for (ix, cell) in self.cells.into_iter().enumerate() {
            let id = sub_id(&self.id, format!("cell-{ix}"));
            let hovered = keyed(sub_id(&id, "hover"), window, cx, || false);
            let hover = *hovered.read(cx);
            let cols = cell.cols.min(self.cols);
            let height = self.row_height * cell.rows as f32 + gap * (cell.rows as f32 - 1.0);
            let span = cell.rows;
            let tile = div()
                .id(id.clone())
                .relative()
                .flex()
                .flex_col()
                .justify_end()
                .gap_1()
                .p_4()
                .w_full()
                .h(px(height))
                .min_w_0()
                .overflow_hidden()
                .rounded(px(self.radius.unwrap_or(t.radius + 6.0)))
                .border_1()
                .when_some(cell.content, |d, content| {
                    d.child(div().flex_1().min_h_0().overflow_hidden().child(content))
                })
                .when_some(cell.icon, |d, name| {
                    d.child(Icon::new(name).size(22.0).color(t.accent))
                })
                .child(div().font_weight(FontWeight::SEMIBOLD).child(cell.title))
                .when_some(cell.description, |d, text| {
                    d.child(div().text_size(px(12.0)).text_color(t.fg_muted).child(text))
                });
            let (surface, raised) = (t.surface, t.surface_raised);
            let (border, accent) = (t.border, t.accent);
            let glow = t.glow(t.accent, 0.7);
            let tile = tile.with_spring(
                sub_id(&id, "glow"),
                motion::spring(motion::SMOOTH, if hover { 1.0 } else { 0.0 }),
                move |tile, v| {
                    let v = v.clamp(0.0, 1.0);
                    tile.bg(linear_gradient(
                        160.0,
                        linear_color_stop(surface, 0.0),
                        linear_color_stop(motion::mix(surface, raised, v), 1.0),
                    ))
                    .border_color(motion::mix(border, accent, v * 0.7))
                    .top(px(-2.0 * v))
                    .when(v > 0.01, |d| d.shadow(faded(glow, v)))
                },
            );
            // The wrapper takes the grid place, so it can move without disturbing the spring.
            let slot = div()
                .relative()
                .flex()
                .flex_col()
                .min_w_0()
                .col_span(cols)
                .row_span(span)
                .child(tile)
                .id(sub_id(&id, "hit"))
                .on_hover(move |over, _, cx| {
                    let over = *over;
                    update(&hovered, cx, |h| *h = over);
                });
            grid = grid.child(arrive(&view, how, format!("tile-{ix}"), ix, count, slot));
        }
        grid
    }
}

// ---------------------------------------------------------------- Masonry

/// Columns of unequal blocks, each new one going to the shortest column.
#[derive(IntoElement)]
pub struct Masonry {
    cols: usize,
    gap: f32,
    items: Vec<(f32, AnyElement)>,
}

impl Masonry {
    pub fn new(cols: usize) -> Self {
        Masonry {
            cols: cols.max(1),
            gap: 12.0,
            items: Vec::new(),
        }
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// `height` is the expected height, used only to balance the columns.
    pub fn item(mut self, height: f32, element: impl IntoElement) -> Self {
        self.items.push((height, element.into_any_element()));
        self
    }
}

impl RenderOnce for Masonry {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut columns: Vec<(f32, Vec<AnyElement>)> = (0..self.cols).map(|_| (0.0, Vec::new())).collect();
        for (height, element) in self.items {
            let mut shortest = 0;
            for ix in 1..columns.len() {
                if columns[ix].0 < columns[shortest].0 {
                    shortest = ix;
                }
            }
            columns[shortest].0 += height + self.gap;
            columns[shortest].1.push(element);
        }
        let gap = self.gap;
        div()
            .flex()
            .items_start()
            .w_full()
            .gap(px(gap))
            .children(columns.into_iter().map(|(_, items)| {
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(gap))
                    .children(items)
            }))
    }
}

// ---------------------------------------------------------------- Divider

/// A hairline, optionally with a word in the middle.
#[derive(IntoElement)]
pub struct Divider {
    vertical: bool,
    dashed: bool,
    fade: bool,
    label: Option<SharedString>,
    tone: Option<Tone>,
    thickness: f32,
}

impl Divider {
    pub fn horizontal() -> Self {
        Divider {
            vertical: false,
            dashed: false,
            fade: false,
            label: None,
            tone: None,
            thickness: 1.0,
        }
    }

    pub fn vertical() -> Self {
        Divider {
            vertical: true,
            ..Divider::horizontal()
        }
    }

    pub fn dashed(mut self) -> Self {
        self.dashed = true;
        self
    }

    /// Fades out toward the ends.
    pub fn fade(mut self) -> Self {
        self.fade = true;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness.max(1.0);
        self
    }
}

impl RenderOnce for Divider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let thickness = self.thickness;
        let color = self.tone.map_or(t.border_strong, |tone| t.tone(tone));
        if self.vertical {
            return div()
                .flex_none()
                .h_full()
                .min_h(px(16.0))
                .border_l(px(thickness))
                .when(self.dashed, |d| d.border_dashed())
                .border_color(color)
                .into_any_element();
        }
        let (fade, dashed) = (self.fade, self.dashed);
        let line = move |from: f32, to: f32| {
            let d = div().flex_1();
            if fade {
                d.h(px(thickness)).bg(linear_gradient(
                    90.0,
                    linear_color_stop(color.opacity(from), 0.0),
                    linear_color_stop(color.opacity(to), 1.0),
                ))
            } else {
                d.border_t(px(thickness))
                    .when(dashed, |d| d.border_dashed())
                    .border_color(color)
            }
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .child(line(0.0, 1.0))
            .when_some(self.label, |d, label| {
                d.child(
                    div()
                        .px_3()
                        .text_size(px(11.0))
                        .text_color(t.fg_subtle)
                        .child(label),
                )
            })
            .child(line(1.0, 0.0))
            .into_any_element()
    }
}

// ---------------------------------------------------------------- AspectRatio

/// A box whose height follows its width. `ratio` is width over height.
#[derive(IntoElement)]
pub struct AspectRatio {
    ratio: f32,
    children: Vec<AnyElement>,
}

impl AspectRatio {
    pub fn new(ratio: f32) -> Self {
        AspectRatio {
            ratio: ratio.max(0.01),
            children: Vec::new(),
        }
    }
}

impl ParentElement for AspectRatio {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AspectRatio {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .relative()
            .w_full()
            .aspect_ratio(self.ratio)
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .flex_col()
                    .children(self.children),
            )
    }
}

// ---------------------------------------------------------------- Collapsible

/// Records the natural height of its single child.
fn measure(store: &Entity<f32>, child: impl IntoElement) -> gpui::Div {
    let store = store.clone();
    div()
        .flex_none()
        .w_full()
        .on_children_prepainted(move |bounds, window, cx| {
            let Some(first) = bounds.first() else {
                return;
            };
            let height = first.size.height.as_f32();
            if (*store.read(cx) - height).abs() > 0.5 {
                let store = store.clone();
                window.on_next_frame(move |_, cx| update(&store, cx, |h| *h = height));
            }
        })
        .child(child)
}

/// Content that unfolds smoothly to its own height when `open` turns on.
#[derive(IntoElement)]
pub struct Collapsible {
    id: ElementId,
    open: bool,
    children: Vec<AnyElement>,
}

impl Collapsible {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Collapsible {
            id: id.into(),
            open: false,
            children: Vec::new(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = self.open;
        let height = keyed(sub_id(&self.id, "height"), window, cx, || 0.0f32);
        let full = *height.read(cx);
        let mounted = presence(
            sub_id(&self.id, "presence"),
            open,
            Duration::from_millis(420),
            window,
            cx,
        )
        .is_some();
        let children = self.children;

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .overflow_hidden()
            .when(mounted, |d| {
                d.child(measure(&height, div().flex().flex_col().children(children)))
            })
            .with_spring(
                sub_id(&self.id, "open"),
                motion::spring(motion::SMOOTH, if open { 1.0 } else { 0.0 }),
                move |el, v| {
                    // Once fully open, leave the height free so nested changes show at once.
                    if open && v > 0.995 {
                        el
                    } else {
                        let v = v.clamp(0.0, 1.0);
                        el.h(px(full * v)).opacity(v)
                    }
                },
            )
    }
}

// ---------------------------------------------------------------- Accordion

/// One row of an [`Accordion`]. Add the body with `.child(..)`.
pub struct AccordionItem {
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<SharedString>,
    children: Vec<AnyElement>,
    disabled: bool,
}

impl AccordionItem {
    pub fn new(title: impl Into<SharedString>) -> Self {
        AccordionItem {
            title: title.into(),
            description: None,
            icon: None,
            children: Vec::new(),
            disabled: false,
        }
    }

    /// Greyed out; it cannot be opened or closed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

impl ParentElement for AccordionItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Stacked rows that open and close. One at a time unless `.multiple()`.
#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    items: Vec<AccordionItem>,
    multiple: bool,
    default_open: Vec<usize>,
    open: Option<Vec<usize>>,
    on_toggle: Option<ValueHandler<Vec<usize>>>,
    separated: bool,
    compact: bool,
    radius: Option<f32>,
    motion: Option<Motion>,
}

impl Accordion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Accordion {
            id: id.into(),
            items: Vec::new(),
            multiple: false,
            default_open: Vec::new(),
            open: None,
            on_toggle: None,
            separated: false,
            compact: false,
            radius: None,
            motion: None,
        }
    }

    /// Each row in a box of its own.
    pub fn separated(mut self, separated: bool) -> Self {
        self.separated = separated;
        self
    }

    /// Shorter rows.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn item(mut self, item: AccordionItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    pub fn default_open(mut self, ix: usize) -> Self {
        self.default_open.push(ix);
        self
    }

    /// Control which rows are open. Without this the accordion keeps track itself.
    pub fn open(mut self, open: impl IntoIterator<Item = usize>) -> Self {
        self.open = Some(open.into_iter().collect());
        self
    }

    /// Told which rows should be open after a click or key press.
    pub fn on_toggle(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let initial = self.default_open.clone();
        let state = keyed(sub_id(&self.id, "open"), window, cx, move || initial);
        let controlled = self.open.is_some();
        let opened = self.open.clone().unwrap_or_else(|| state.read(cx).clone());
        let multiple = self.multiple;

        let (separated, radius) = (self.separated, self.radius.unwrap_or(t.radius));
        let height = if self.compact { 36.0 } else { 48.0 };
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let count = self.items.len();
        let mut list = div()
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .child(view.probe())
            .map(|d| {
                if separated {
                    d.gap_2()
                } else {
                    d.rounded(px(radius))
                        .border_1()
                        .border_color(t.border)
                        .bg(t.surface)
                }
            });
        for (ix, item) in self.items.into_iter().enumerate() {
            let id = sub_id(&self.id, format!("item-{ix}"));
            let open = opened.contains(&ix);
            let hovered = keyed(sub_id(&id, "hover"), window, cx, || false);
            let hover = *hovered.read(cx);
            let state = state.clone();
            let off = item.disabled;
            let ring = focus_ring(&t);
            let toggle = self.on_toggle.clone();
            let opened_now = opened.clone();

            let marker = div()
                .absolute()
                .left_0()
                .w(px(3.0))
                .rounded_full()
                .bg(t.accent)
                .with_spring(
                    sub_id(&id, "marker"),
                    motion::spring(
                        motion::SNAPPY,
                        if open {
                            1.0
                        } else if hover {
                            0.45
                        } else {
                            0.0
                        },
                    ),
                    |d, v| {
                        let v = v.clamp(0.0, 1.0);
                        d.top(px(24.0 - 14.0 * v)).h(px(28.0 * v)).opacity(v)
                    },
                );

            let head = div()
                .id(id.clone())
                .relative()
                .flex()
                .items_center()
                .gap_3()
                .px_4()
                .min_h(px(height))
                .py_1()
                .when(off, |d| d.opacity(0.4))
                .when(hover && !off, |d| d.bg(t.surface_raised))
                .child(marker)
                .when_some(item.icon, |d, name| {
                    let color = if open { t.accent } else { t.fg_muted };
                    d.child(Icon::new(name).size(16.0).color(color))
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(div().font_weight(FontWeight::MEDIUM).child(item.title))
                        .when_some(item.description, |d, text| {
                            d.child(div().text_size(px(11.0)).text_color(t.fg_muted).child(text))
                        }),
                )
                .child(div().with_spring(
                    sub_id(&id, "chevron"),
                    motion::spring(motion::SNAPPY, if open { 0.5 } else { 0.0 }),
                    {
                        let color = t.fg_muted;
                        move |d, v| d.child(Icon::new("chevron-down").size(16.0).color(color).rotate(v))
                    },
                ))
                .on_hover(move |over, _, cx| {
                    let over = *over;
                    update(&hovered, cx, |h| *h = over);
                })
                // Enter and Space open the focused row.
                .when(!off, |d| {
                    d.cursor_pointer()
                        .tab_index(0)
                        .focus_visible(move |s| s.shadow(ring))
                        .on_click(move |_, window, cx| {
                            let mut next = opened_now.clone();
                            if let Some(at) = next.iter().position(|o| *o == ix) {
                                next.remove(at);
                            } else {
                                if !multiple {
                                    next.clear();
                                }
                                next.push(ix);
                            }
                            if !controlled {
                                let next = next.clone();
                                update(&state, cx, |opened| *opened = next);
                            }
                            if let Some(toggle) = &toggle {
                                toggle(&next, window, cx);
                            }
                        })
                });

            let row = div()
                .flex()
                .flex_col()
                .flex_none()
                .map(|d| {
                    if separated {
                        d.rounded(px(radius))
                            .border_1()
                            .border_color(t.border)
                            .bg(t.surface)
                    } else {
                        d.when(ix > 0, |d| d.border_t_1().border_color(t.border))
                    }
                })
                .child(head)
                .child(
                    Collapsible::new(sub_id(&id, "body")).open(open).child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .px_4()
                            .pt_1()
                            .pb_4()
                            .text_color(t.fg_muted)
                            .children(item.children),
                    ),
                );
            list = list.child(arrive(&view, how, format!("row-{ix}"), ix, count, row));
        }
        list
    }
}

// ---------------------------------------------------------------- Spoiler

/// Long content cut off with a fade and a "Show more" button.
#[derive(IntoElement)]
pub struct Spoiler {
    id: ElementId,
    max_height: f32,
    fade: Option<Hsla>,
    children: Vec<AnyElement>,
}

impl Spoiler {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Spoiler {
            id: id.into(),
            max_height: 80.0,
            fade: None,
            children: Vec::new(),
        }
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = height;
        self
    }

    /// The colour behind the spoiler, for the fade. The surface colour by default.
    pub fn fade_to(mut self, color: Hsla) -> Self {
        self.fade = Some(color);
        self
    }
}

impl ParentElement for Spoiler {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Spoiler {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let height = keyed(sub_id(&self.id, "height"), window, cx, || 0.0f32);
        let shown = keyed(sub_id(&self.id, "shown"), window, cx, || false);
        let full = *height.read(cx);
        let open = *shown.read(cx);
        let max = self.max_height;
        let long = full > max + 1.0;
        let fade = self.fade.unwrap_or(t.surface);

        let body = measure(&height, div().flex().flex_col().gap_2().children(self.children));
        let clip = div()
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .overflow_hidden()
            .child(body)
            .with_spring(
                sub_id(&self.id, "open"),
                motion::spring(motion::SMOOTH, if open { 1.0 } else { 0.0 }),
                move |el, v| {
                    if full <= 0.0 {
                        el.max_h(px(max))
                    } else if !long {
                        el
                    } else {
                        let v = v.clamp(0.0, 1.0);
                        el.h(px(lerp(max, full, v))).child(
                            div()
                                .absolute()
                                .left_0()
                                .bottom_0()
                                .w_full()
                                .h(px(36.0))
                                .opacity(1.0 - v)
                                .bg(linear_gradient(
                                    180.0,
                                    linear_color_stop(fade.opacity(0.0), 0.0),
                                    linear_color_stop(fade, 1.0),
                                )),
                        )
                    }
                },
            );

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .items_start()
            .gap_1()
            .child(clip)
            .when(long, |d| {
                d.child(
                    Button::new(sub_id(&self.id, "toggle"))
                        .label(if open { "Show less" } else { "Show more" })
                        .trailing_icon(if open { "chevron-up" } else { "chevron-down" })
                        .variant(ButtonVariant::Ghost)
                        .size(Size::Sm)
                        .on_click(move |_, _, cx| update(&shown, cx, |s| *s = !*s)),
                )
            })
    }
}

// ---------------------------------------------------------------- ScrollArea

struct ScrollState {
    handle: ScrollHandle,
    /// Scroll range at the last frame, to repaint when it first becomes known.
    range: f32,
}

/// Vertical scrolling with a slim thumb that widens under the pointer.
#[derive(IntoElement)]
pub struct ScrollArea {
    id: ElementId,
    height: Option<f32>,
    shadows: bool,
    fade: Option<Hsla>,
    scrollbar: ScrollbarStyle,
    children: Vec<AnyElement>,
    horizontal: bool,
}

impl ScrollArea {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ScrollArea {
            id: id.into(),
            height: None,
            shadows: false,
            fade: None,
            scrollbar: ScrollbarStyle::default().width(5.0).hover_width(9.0),
            children: Vec::new(),
            horizontal: false,
        }
    }

    /// Scroll sideways: the children sit in a row.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// How the scrollbar looks.
    pub fn scrollbar(mut self, style: ScrollbarStyle) -> Self {
        self.scrollbar = style;
        self
    }

    /// Without a height the area fills its parent.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Fade the top and bottom edges while there is more to see.
    pub fn shadows(mut self) -> Self {
        self.shadows = true;
        self
    }

    /// The colour behind the area, for the edge fades. The surface colour by default.
    pub fn fade_to(mut self, color: Hsla) -> Self {
        self.fade = Some(color);
        self
    }
}

impl ParentElement for ScrollArea {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// A [`ScrollArea`] with edge fades turned on.
pub struct ScrollShadow;

impl ScrollShadow {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(id: impl Into<ElementId>) -> ScrollArea {
        ScrollArea::new(id).shadows()
    }
}

impl RenderOnce for ScrollArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let state = keyed(sub_id(&self.id, "scroll"), window, cx, || ScrollState {
            handle: ScrollHandle::new(),
            range: 0.0,
        });
        let handle = state.read(cx).handle.clone();
        let across = self.horizontal;
        let along = move |p: Point<Pixels>| if across { p.x.as_f32() } else { p.y.as_f32() };
        let range = along(handle.max_offset()).max(0.0);
        let scrolled = (-along(handle.offset())).clamp(0.0, range);
        let fade = self.fade.unwrap_or(t.surface);

        let watch = {
            let state = state.clone();
            canvas(
                move |_, window, cx| {
                    let now = along(state.read(cx).handle.max_offset());
                    if (state.read(cx).range - now).abs() > 0.5 {
                        let state = state.clone();
                        window.on_next_frame(move |_, cx| update(&state, cx, |s| s.range = now));
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size(px(1.0))
        };

        let edge = |top: bool, strength: f32| {
            let (from, to) = if top { (1.0, 0.0) } else { (0.0, 1.0) };
            div()
                .absolute()
                .map(|d| match (across, top) {
                    (false, true) => d.left_0().w_full().h(px(28.0)).top_0(),
                    (false, false) => d.left_0().w_full().h(px(28.0)).bottom_0(),
                    (true, true) => d.top_0().h_full().w(px(28.0)).left_0(),
                    (true, false) => d.top_0().h_full().w(px(28.0)).right_0(),
                })
                .opacity(strength)
                .bg(linear_gradient(
                    if across { 90.0 } else { 180.0 },
                    linear_color_stop(fade.opacity(from), 0.0),
                    linear_color_stop(fade.opacity(to), 1.0),
                ))
        };

        div()
            .relative()
            .w_full()
            .map(|d| match self.height {
                Some(h) => d.h(px(h)).flex_none(),
                // A sideways strip is as tall as what it holds.
                None => d.when(!across, |d| d.h_full()),
            })
            .child(
                div()
                    .id(self.id.clone())
                    .w_full()
                    .when(!across || self.height.is_some(), |d| d.h_full())
                    .map(|d| {
                        if across {
                            d.flex().overflow_x_scroll()
                        } else {
                            d.overflow_y_scroll()
                        }
                    })
                    .track_scroll(&handle)
                    .child(
                        div()
                            .flex()
                            .map(|d| if across { d.flex_none() } else { d.flex_col() })
                            .children(self.children),
                    ),
            )
            .child(watch)
            .when(self.shadows && scrolled > 0.5, |d| {
                d.child(edge(true, (scrolled / 24.0).min(1.0)))
            })
            .when(self.shadows && range - scrolled > 0.5, |d| {
                d.child(edge(false, ((range - scrolled) / 24.0).min(1.0)))
            })
            .child(
                Scrollbar::new(sub_id(&self.id, "scrollbar"), &handle)
                    .style(self.scrollbar)
                    .map(|bar| if across { bar.horizontal() } else { bar }),
            )
    }
}

// ---------------------------------------------------------------- Splitter

struct SplitState {
    ratio: f32,
    hover: bool,
}

/// Two panes with a draggable bar between them. Double click the bar to reset.
#[derive(IntoElement)]
pub struct Splitter {
    id: ElementId,
    first: Option<AnyElement>,
    second: Option<AnyElement>,
    vertical: bool,
    initial: f32,
    min: f32,
    height: f32,
    on_change: Option<ValueHandler<f32>>,
}

impl Splitter {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Splitter {
            id: id.into(),
            first: None,
            second: None,
            vertical: false,
            initial: 0.5,
            min: 0.15,
            height: 220.0,
            on_change: None,
        }
    }

    pub fn first(mut self, pane: impl IntoElement) -> Self {
        self.first = Some(pane.into_any_element());
        self
    }

    pub fn second(mut self, pane: impl IntoElement) -> Self {
        self.second = Some(pane.into_any_element());
        self
    }

    /// Panes above each other instead of side by side.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// The first pane's share, 0 to 1.
    pub fn initial(mut self, ratio: f32) -> Self {
        self.initial = ratio;
        self
    }

    /// The smallest share either pane can have.
    pub fn min(mut self, share: f32) -> Self {
        self.min = share.clamp(0.0, 0.45);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Splitter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let initial = self.initial.clamp(self.min, 1.0 - self.min);
        let state = keyed(sub_id(&self.id, "split"), window, cx, move || SplitState {
            ratio: initial,
            hover: false,
        });
        let (ratio, hover) = {
            let s = state.read(cx);
            (s.ratio, s.hover)
        };
        let vertical = self.vertical;
        let min = self.min;
        let drag_id = self.id.clone();
        let on_change = self.on_change;

        let grip = div().rounded_full().with_spring(
            sub_id(&self.id, "grip"),
            motion::spring(motion::SNAPPY, if hover { 1.0 } else { 0.0 }),
            {
                let (rest, over) = (t.border_strong, t.accent);
                move |d, v| {
                    let v = v.clamp(0.0, 1.0);
                    let (long, thick) = (32.0 + 24.0 * v, 3.0 + v);
                    let d = d.bg(motion::mix(rest, over, v));
                    if vertical {
                        d.w(px(long)).h(px(thick))
                    } else {
                        d.w(px(thick)).h(px(long))
                    }
                }
            },
        );

        let hover_state = state.clone();
        let reset = state.clone();
        let handle = div()
            .id(sub_id(&self.id, "handle"))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .map(|d| {
                if vertical {
                    d.h(px(10.0)).w_full().cursor_row_resize()
                } else {
                    d.w(px(10.0)).h_full().cursor_col_resize()
                }
            })
            .child(grip)
            .on_hover(move |over, _, cx| {
                let over = *over;
                update(&hover_state, cx, |s| s.hover = over);
            })
            .on_click(move |event, _, cx| {
                if event.click_count() == 2 {
                    update(&reset, cx, |s| s.ratio = initial);
                }
            })
            .on_drag(HandleDrag(self.id.clone()), |drag, _, _, cx| {
                cx.new(|_| drag.clone())
            });

        let pane = || div().flex().flex_col().min_w_0().min_h_0().overflow_hidden();
        div()
            .flex()
            .map(|d| if vertical { d.flex_col() } else { d.flex_row() })
            .flex_none()
            .w_full()
            .h(px(self.height))
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .child(
                pane()
                    .flex_none()
                    .map(|d| {
                        if vertical {
                            d.h(relative(ratio)).w_full()
                        } else {
                            d.w(relative(ratio)).h_full()
                        }
                    })
                    .when_some(self.first, |d, p| d.child(p)),
            )
            .child(handle)
            .child(pane().flex_1().when_some(self.second, |d, p| d.child(p)))
            .on_drag_move::<HandleDrag>(move |e: &DragMoveEvent<HandleDrag>, window, cx| {
                if e.drag(cx).0 != drag_id {
                    return;
                }
                let (at, length) = if vertical {
                    (
                        e.event.position.y.as_f32() - e.bounds.origin.y.as_f32(),
                        e.bounds.size.height.as_f32(),
                    )
                } else {
                    (
                        e.event.position.x.as_f32() - e.bounds.origin.x.as_f32(),
                        e.bounds.size.width.as_f32(),
                    )
                };
                let next = (at / length.max(1.0)).clamp(min, 1.0 - min);
                update(&state, cx, |s| s.ratio = next);
                if let Some(f) = &on_change {
                    f(&next, window, cx);
                }
            })
    }
}

// ---------------------------------------------------------------- SplitPanes

/// One pane of [`SplitPanes`]: its content, starting share and how small or large it may get.
pub struct SplitPane {
    content: AnyElement,
    size: Option<f32>,
    min: f32,
    max: f32,
}

impl SplitPane {
    /// A pane holding `content`. Panes without a size share what is left equally.
    pub fn new(content: impl IntoElement) -> Self {
        SplitPane {
            content: content.into_any_element(),
            size: None,
            min: 0.1,
            max: 1.0,
        }
    }

    /// Its starting share of the whole, 0 to 1.
    pub fn size(mut self, share: f32) -> Self {
        self.size = Some(share.clamp(0.0, 1.0));
        self
    }

    /// The smallest and largest share it can be dragged to.
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min.clamp(0.0, 1.0);
        self.max = max.clamp(self.min, 1.0);
        self
    }
}

/// Move the bar after pane `at` to `position` (0 to 1 from the start), trading space between the
/// two panes beside it and keeping both inside their ranges.
fn move_bar(shares: &mut [f32], ranges: &[(f32, f32)], at: usize, position: f32) {
    let before: f32 = shares[..at].iter().sum();
    let pair = shares[at] + shares[at + 1];
    let (low, high) = (
        ranges[at].0.max(pair - ranges[at + 1].1),
        ranges[at].1.min(pair - ranges[at + 1].0),
    );
    if low <= high {
        let first = (position - before).clamp(low, high);
        shares[at] = first;
        shares[at + 1] = pair - first;
    }
}

/// Any number of panes with draggable bars between them. Double click a bar to reset.
#[derive(IntoElement)]
pub struct SplitPanes {
    id: ElementId,
    panes: Vec<SplitPane>,
    vertical: bool,
    height: f32,
    on_change: Option<ValueHandler<Vec<f32>>>,
}

impl SplitPanes {
    /// Panes side by side.
    pub fn new(id: impl Into<ElementId>) -> Self {
        SplitPanes {
            id: id.into(),
            panes: Vec::new(),
            vertical: false,
            height: 220.0,
            on_change: None,
        }
    }

    /// Add the next pane.
    pub fn pane(mut self, pane: SplitPane) -> Self {
        self.panes.push(pane);
        self
    }

    /// Panes above each other instead.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// The height of the whole box.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Told every pane's share while a bar is dragged.
    pub fn on_change(mut self, f: impl Fn(&Vec<f32>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

#[derive(Clone)]
struct BarDrag(ElementId, usize);

impl gpui::Render for BarDrag {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}

impl RenderOnce for SplitPanes {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let count = self.panes.len();
        let given: f32 = self.panes.iter().filter_map(|p| p.size).sum();
        let free = self.panes.iter().filter(|p| p.size.is_none()).count();
        let each = (1.0 - given).max(0.0) / free.max(1) as f32;
        let mut initial: Vec<f32> = self.panes.iter().map(|p| p.size.unwrap_or(each)).collect();
        let total: f32 = initial.iter().sum();
        initial.iter_mut().for_each(|s| *s /= total.max(0.001));
        let ranges: Vec<(f32, f32)> = self.panes.iter().map(|p| (p.min, p.max)).collect();
        let start = initial.clone();
        let state = keyed(sub_id(&self.id, "shares"), window, cx, move || start);
        if state.read(cx).len() != count {
            let fresh = initial.clone();
            state.update(cx, |s, _| *s = fresh);
        }
        let shares = state.read(cx).clone();
        let vertical = self.vertical;

        let mut whole = div()
            .flex()
            .map(|d| if vertical { d.flex_col() } else { d.flex_row() })
            .flex_none()
            .w_full()
            .h(px(self.height))
            .overflow_hidden()
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border);
        for (ix, pane) in self.panes.into_iter().enumerate() {
            let share = shares[ix];
            whole = whole.child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .min_h_0()
                    .overflow_hidden()
                    // Shares of what the bars leave over.
                    .flex_basis(relative(share))
                    .flex_shrink(1.0)
                    .child(pane.content),
            );
            if ix + 1 == count {
                break;
            }
            let (reset, initial) = (state.clone(), initial.clone());
            whole = whole.child(
                div()
                    .id(sub_id(&self.id, format!("bar-{ix}")))
                    .group("split-bar")
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .map(|d| {
                        if vertical {
                            d.h(px(8.0)).w_full().cursor_row_resize()
                        } else {
                            d.w(px(8.0)).h_full().cursor_col_resize()
                        }
                    })
                    .child(
                        div()
                            .rounded_full()
                            .bg(t.border_strong)
                            .group_hover("split-bar", |s| s.bg(t.accent))
                            .map(|d| {
                                if vertical {
                                    d.w(px(36.0)).h(px(3.0))
                                } else {
                                    d.w(px(3.0)).h(px(36.0))
                                }
                            }),
                    )
                    .on_click(move |event, _, cx| {
                        if event.click_count() == 2 {
                            let initial = initial.clone();
                            update(&reset, cx, |s| *s = initial);
                        }
                    })
                    .on_drag(BarDrag(self.id.clone(), ix), |drag, _, _, cx| {
                        cx.new(|_| drag.clone())
                    }),
            );
        }
        let id = self.id;
        let on_change = self.on_change;
        whole.on_drag_move::<BarDrag>(move |e: &DragMoveEvent<BarDrag>, window, cx| {
            let BarDrag(owner, bar) = e.drag(cx).clone();
            if owner != id {
                return;
            }
            let (at, length) = if vertical {
                (
                    e.event.position.y.as_f32() - e.bounds.origin.y.as_f32(),
                    e.bounds.size.height.as_f32(),
                )
            } else {
                (
                    e.event.position.x.as_f32() - e.bounds.origin.x.as_f32(),
                    e.bounds.size.width.as_f32(),
                )
            };
            let mut next = state.read(cx).clone();
            move_bar(&mut next, &ranges, bar, at / length.max(1.0));
            let report = next.clone();
            update(&state, cx, |s| *s = next);
            if let Some(f) = &on_change {
                f(&report, window, cx);
            }
        })
    }
}

// ---------------------------------------------------------------- DashboardGrid

/// Tiles the user drags and resizes on a grid. This is `gpui-kit`'s grid layout wearing Glint's
/// colours: keep a [`GridLayoutState`] in your view, give it [`GridArea`]s, and add a
/// [`GridItem`] for each.
///
/// ```ignore
/// let state = cx.new(|cx| GridLayoutState::new(cx).cols(12).default_areas(areas));
/// dashboard_grid("home", &state, cx).item(GridItem::new("sales").child(sales_card))
/// ```
pub fn dashboard_grid(
    id: impl Into<ElementId>,
    state: &Entity<GridLayoutState>,
    cx: &App,
) -> GridLayout {
    let t = cx.theme().clone();
    let (accent, subtle, radius) = (t.accent, t.fg_subtle, t.radius);
    let (lifted, ring) = (t.shadow_lg(), focus_ring(&t));
    GridLayout::new(id, state)
        .gap(px(12.0))
        .transition(Transition::new(std::time::Duration::from_millis(220)))
        .dragging_item(move |style| style.shadow(lifted.to_vec()))
        .focused_item(move |style| style.shadow(ring))
        .placeholder(move |_, _| {
            div()
                .size_full()
                .rounded(px(radius))
                .bg(accent.opacity(0.08))
                .border_1()
                .border_dashed()
                .border_color(accent.opacity(0.5))
                .into_any_element()
        })
        .resize_handle(move |_, _| {
            div()
                .size_full()
                .child(
                    div()
                        .absolute()
                        .right(px(4.0))
                        .bottom(px(4.0))
                        .size(px(7.0))
                        .border_r_2()
                        .border_b_2()
                        .border_color(subtle),
                )
                .into_any_element()
        })
}

// ---------------------------------------------------------------- Resizable

/// A box resized by pulling its bottom right corner.
#[derive(IntoElement)]
pub struct Resizable {
    id: ElementId,
    initial: (f32, f32),
    min: (f32, f32),
    max: (f32, f32),
    children: Vec<AnyElement>,
}

impl Resizable {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Resizable {
            id: id.into(),
            initial: (280.0, 160.0),
            min: (120.0, 80.0),
            max: (800.0, 600.0),
            children: Vec::new(),
        }
    }

    pub fn initial(mut self, width: f32, height: f32) -> Self {
        self.initial = (width, height);
        self
    }

    pub fn min(mut self, width: f32, height: f32) -> Self {
        self.min = (width, height);
        self
    }

    pub fn max(mut self, width: f32, height: f32) -> Self {
        self.max = (width, height);
        self
    }
}

impl ParentElement for Resizable {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Resizable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let initial = self.initial;
        let state = keyed(sub_id(&self.id, "size"), window, cx, move || initial);
        let (w, h) = *state.read(cx);
        let (min, max) = (self.min, self.max);
        let drag_id = self.id.clone();

        let grip = div()
            .id(sub_id(&self.id, "grip"))
            .absolute()
            .right(px(2.0))
            .bottom(px(2.0))
            .p(px(2.0))
            .rounded(px(4.0))
            .cursor_pointer()
            .hover(|s| s.bg(t.surface_raised))
            .child(Icon::new("move-diagonal-2").size(14.0).color(t.fg_subtle))
            .on_drag(HandleDrag(self.id.clone()), |drag, _, _, cx| {
                cx.new(|_| drag.clone())
            });

        div()
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(w))
            .h(px(h))
            .overflow_hidden()
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border_strong)
            .bg(t.surface)
            .children(self.children)
            .child(
                div()
                    .absolute()
                    .left(px(8.0))
                    .bottom(px(4.0))
                    .text_size(px(10.0))
                    .text_color(t.fg_subtle)
                    .child(format!("{w:.0} x {h:.0}")),
            )
            .child(grip)
            .on_drag_move::<HandleDrag>(move |e: &DragMoveEvent<HandleDrag>, _, cx| {
                if e.drag(cx).0 != drag_id {
                    return;
                }
                let x = e.event.position.x.as_f32() - e.bounds.origin.x.as_f32();
                let y = e.event.position.y.as_f32() - e.bounds.origin.y.as_f32();
                let next = (x.max(min.0).min(max.0), y.max(min.1).min(max.1));
                update(&state, cx, |s| *s = next);
            })
    }
}

// ---------------------------------------------------------------- DeviceFrame

#[derive(Clone, PartialEq)]
enum Device {
    Phone,
    Browser(SharedString),
}

/// A phone or a browser window around some content.
#[derive(IntoElement)]
pub struct DeviceFrame {
    device: Device,
    width: f32,
    height: f32,
    children: Vec<AnyElement>,
}

impl DeviceFrame {
    pub fn phone() -> Self {
        DeviceFrame {
            device: Device::Phone,
            width: 260.0,
            height: 520.0,
            children: Vec::new(),
        }
    }

    pub fn browser(url: impl Into<SharedString>) -> Self {
        DeviceFrame {
            device: Device::Browser(url.into()),
            width: 520.0,
            height: 320.0,
            children: Vec::new(),
        }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
}

impl ParentElement for DeviceFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DeviceFrame {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let screen = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .children(self.children);
        let frame = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(self.width))
            .h(px(self.height))
            .overflow_hidden()
            .bg(t.surface)
            .shadow(t.shadow_lg());
        match self.device {
            Device::Phone => frame
                .rounded(px(40.0))
                .border(px(8.0))
                .border_color(t.border_strong)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(20.0))
                        .h(px(34.0))
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("9:41")
                        .child(div().w(px(80.0)).h(px(20.0)).rounded_full().bg(t.fg))
                        .child(Icon::new("battery-full").size(15.0)),
                )
                .child(screen)
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .py_2()
                        .child(div().w(px(96.0)).h(px(4.0)).rounded_full().bg(t.fg_subtle)),
                ),
            Device::Browser(url) => frame
                .rounded(px(t.radius + 2.0))
                .border_1()
                .border_color(t.border)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_3()
                        .h(px(38.0))
                        .bg(t.surface_raised)
                        .children(
                            [t.danger, t.warning, t.success]
                                .map(|c| div().size(px(10.0)).rounded_full().bg(c)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_1()
                                .items_center()
                                .gap_2()
                                .ml_2()
                                .px_3()
                                .h(px(24.0))
                                .rounded_full()
                                .bg(t.surface_sunken)
                                .text_size(px(11.0))
                                .text_color(t.fg_muted)
                                .child(Icon::new("lock").size(11.0).color(t.fg_subtle))
                                .child(url),
                        ),
                )
                .child(screen),
        }
    }
}
