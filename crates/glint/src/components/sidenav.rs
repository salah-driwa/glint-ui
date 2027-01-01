//! [`SideNav`]: side menus in several designs built from the same parts.
//!
//! A design is a [`SideNavStyle`] (expanded, icon rail, floating dock, rail plus panel, inset
//! card, overlay drawer). Inside it, [`NavHover`] picks what the pointer does to a row and
//! [`NavIndicator`] how the current row is marked; the mark glides between rows.

use std::rc::Rc;
use std::time::Duration;

use gpui::{AnimationExt as _, Div};

use crate::components::navigation::NavItem;
use crate::prelude::*;
use crate::presence::presence;
use crate::state::{ValueHandler, keyed, sub_id, update};


/// The overall design.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SideNavStyle {
    /// Icons and names; narrows to icons with `.collapsed(true)`.
    #[default]
    Expanded,
    /// A narrow column of icons with a tooltip-sized label on hover.
    Rail,
    /// A dark floating pill of icons, away from the edges.
    Dock,
    /// An icon rail for the sections and a panel beside it for the chosen section's items.
    Split,
    /// A rounded card inset from the window edges, on the page colour.
    Inset,
    /// Hidden until `.open(true)`, then slides over the page above a dimming layer.
    Drawer,
}

impl SideNavStyle {
    pub const ALL: [SideNavStyle; 6] = [
        SideNavStyle::Expanded,
        SideNavStyle::Rail,
        SideNavStyle::Dock,
        SideNavStyle::Split,
        SideNavStyle::Inset,
        SideNavStyle::Drawer,
    ];

    pub fn name(self) -> &'static str {
        match self {
            SideNavStyle::Expanded => "Expanded",
            SideNavStyle::Rail => "Rail",
            SideNavStyle::Dock => "Dock",
            SideNavStyle::Split => "Split",
            SideNavStyle::Inset => "Inset",
            SideNavStyle::Drawer => "Drawer",
        }
    }
}

/// What the pointer does to a row.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum NavHover {
    /// A soft fill fades in.
    #[default]
    Fill,
    /// The row nudges towards the page.
    Slide,
    /// The icon swells.
    Scale,
    /// A halo of the accent colour.
    Glow,
}

/// How the current row is marked.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum NavIndicator {
    /// A soft accent fill behind the row.
    #[default]
    Pill,
    /// A solid pill in the text colour, with the text inverted.
    Solid,
    /// A thin accent bar at the edge.
    Bar,
    /// A dot at the end of the row.
    Dot,
}

/// The measures of a [`SideNav`], in pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spacing {
    /// Height of a row.
    pub row: f32,
    /// Space between rows.
    pub gap: f32,
    /// Space between the frame and the rows.
    pub pad: f32,
    /// Space between an icon and its label.
    pub icon_gap: f32,
    /// Width with labels.
    pub wide: f32,
    /// Width of icons only.
    pub narrow: f32,
    /// How far nested rows move in.
    pub indent: f32,
    /// In the narrow bar, a small label under each icon (the `Rail` design does this).
    pub stacked: bool,
}

impl Default for Spacing {
    fn default() -> Self {
        Spacing {
            row: 40.0,
            gap: 4.0,
            pad: 8.0,
            icon_gap: 12.0,
            wide: 232.0,
            narrow: 64.0,
            indent: 18.0,
            stacked: false,
        }
    }
}

impl Spacing {
    /// The rail's own measures: taller rows, a little wider, labels under the icons.
    pub fn rail() -> Self {
        Spacing {
            row: 56.0,
            narrow: 88.0,
            stacked: true,
            ..Spacing::default()
        }
    }
}

/// A slim bar that sits in its own gutter beside the rows.
fn thin_bar() -> crate::scroll::ScrollbarStyle {
    crate::scroll::ScrollbarStyle::standard().width(4.0).hover_width(6.0).inset(1.0)
}

const ICON: f32 = 17.0;
/// One column holds every icon or picture, so labels start at the same place.
const ICON_COL: f32 = 24.0;

impl Spacing {
    /// Space left of the icon in every state: the icon sits in the middle of the narrow bar
    /// and stays exactly there when the labels appear.
    fn inset(&self) -> f32 {
        ((self.narrow - 2.0 * self.pad - ICON_COL) / 2.0).max(0.0)
    }
}

/// A side menu. Items are [`NavItem`]s numbered depth first, as in `Sidebar`.
#[derive(IntoElement)]
pub struct SideNav {
    id: ElementId,
    style: SideNavStyle,
    items: Vec<NavItem>,
    selected: usize,
    title: Option<SharedString>,
    footer: Option<AnyElement>,
    hover: NavHover,
    indicator: NavIndicator,
    radius: Option<f32>,
    collapsed: bool,
    open: bool,
    right: bool,
    spacing: Spacing,
    limit: Option<usize>,
    on_toggle: Option<ValueHandler<bool>>,
    on_select: Option<ValueHandler<usize>>,
    on_dismiss: Option<crate::state::Handler>,
}

impl SideNav {
    pub fn new(id: impl Into<ElementId>, style: SideNavStyle) -> Self {
        SideNav {
            id: id.into(),
            style,
            items: Vec::new(),
            selected: 0,
            title: None,
            footer: None,
            hover: NavHover::Fill,
            indicator: NavIndicator::Pill,
            radius: None,
            collapsed: false,
            open: false,
            right: false,
            spacing: Spacing::default(),
            limit: None,
            on_toggle: None,
            on_select: None,
            on_dismiss: None,
        }
    }

    pub fn item(mut self, item: NavItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = NavItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn selected(mut self, ix: usize) -> Self {
        self.selected = ix;
        self
    }

    /// A name at the top (or the panel heading of `Split`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Something at the bottom, such as the signed in user.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    pub fn hover(mut self, hover: NavHover) -> Self {
        self.hover = hover;
        self
    }

    pub fn indicator(mut self, indicator: NavIndicator) -> Self {
        self.indicator = indicator;
        self
    }

    /// Corner radius of the rows and the frame; the theme's by default.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// `Expanded` only: narrow to icons, gliding.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// `Drawer` only: whether it is out.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The border and shadow fall on the left instead of the right.
    pub fn right(mut self, right: bool) -> Self {
        self.right = right;
        self
    }

    /// Show only the first `n` top level rows, then a "Show more" row that unfolds the rest.
    pub fn show_first(mut self, n: usize) -> Self {
        self.limit = Some(n);
        self
    }

    /// Adds a button at the top that asks to collapse or expand (`Expanded` and `Inset` designs);
    /// you keep the state and pass it back with `.collapsed(..)`.
    pub fn on_toggle(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    /// Row height, gaps, padding and widths.
    pub fn spacing(mut self, spacing: Spacing) -> Self {
        self.spacing = spacing;
        self
    }

    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    /// `Drawer` only: the dimming layer was clicked.
    pub fn on_dismiss(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(f));
        self
    }
}

/// What clicking a row does besides choosing it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Pick,
    /// Unfold or fold the group of this top level number.
    Fold(usize),
    /// Show more or fewer of the group.
    More(usize),
}

/// One row as drawn.
#[derive(Clone)]
struct Entry {
    index: usize,
    icon: SharedString,
    label: SharedString,
    badge: Option<SharedString>,
    depth: usize,
    /// A group header: whether it is open.
    chevron: Option<bool>,
    avatar: Option<SharedString>,
    unread: bool,
    act: Act,
}

/// Groups the user has changed from how they started.
#[derive(Default)]
struct Fold {
    toggled: std::collections::HashSet<usize>,
    more: std::collections::HashSet<usize>,
}

/// A top level row, the rows nested in it, whether it starts folded and the limit shown.
type Top = (Entry, Vec<Entry>, bool, Option<usize>);

fn number(items: &[NavItem]) -> Vec<Top> {
    let mut next = 0;
    let mut tops = Vec::new();
    for item in items {
        let entry = |n: &NavItem, at: usize, depth: usize| {
            let (icon, label, badge, _) = n.parts();
            let (avatar, unread, _, _) = n.extras();
            Entry {
                index: at,
                icon: icon.clone(),
                label: label.clone(),
                badge: badge.cloned(),
                depth,
                chevron: None,
                avatar: avatar.cloned(),
                unread,
                act: Act::Pick,
            }
        };
        let top = entry(item, next, 0);
        next += 1;
        let mut kids = Vec::new();
        for kid in item.parts().3 {
            kids.push(entry(kid, next, 1));
            next += 1;
        }
        let (_, _, closed, limit) = item.extras();
        tops.push((top, kids, closed, limit));
    }
    tops
}

/// The rows of the unfolded menu, and the runs of rows each open group's guide line spans.
fn display(tops: &[Top], fold: &Fold, cap_top: Option<usize>) -> (Vec<Entry>, Vec<(usize, usize)>) {
    let (mut out, mut guides) = (Vec::new(), Vec::new());
    let all_tops = fold.more.contains(&usize::MAX);
    let shown_tops = cap_top.filter(|_| !all_tops).unwrap_or(tops.len());
    for (top, kids, closed, limit) in tops.iter().take(shown_tops) {
        let mut head = top.clone();
        if kids.is_empty() {
            out.push(head);
            continue;
        }
        let open = *closed == fold.toggled.contains(&top.index);
        head.chevron = Some(open);
        head.act = Act::Fold(top.index);
        out.push(head);
        if !open {
            continue;
        }
        let first = out.len();
        let all = fold.more.contains(&top.index);
        let cap = limit.filter(|_| !all).unwrap_or(kids.len()).min(kids.len());
        out.extend(kids.iter().take(cap).cloned());
        if let Some(limit) = limit.filter(|l| kids.len() > *l) {
            let _ = limit;
            out.push(Entry {
                index: usize::MAX - 1 - top.index,
                icon: if all { "chevron-up" } else { "chevron-down" }.into(),
                label: if all { "Show less" } else { "Show more" }.into(),
                badge: None,
                depth: 1,
                chevron: None,
                avatar: None,
                unread: false,
                act: Act::More(top.index),
            });
        }
        guides.push((first, out.len() - 1));
    }
    if cap_top.is_some_and(|n| tops.len() > n) {
        out.push(Entry {
            index: usize::MAX,
            icon: if all_tops { "chevron-up" } else { "chevron-down" }.into(),
            label: if all_tops { "Show less" } else { "Show more" }.into(),
            badge: None,
            depth: 0,
            chevron: None,
            avatar: None,
            unread: false,
            act: Act::More(usize::MAX),
        });
    }
    (out, guides)
}

/// The paint shared by every design.
#[derive(Clone, Copy)]
struct Paint {
    hover: NavHover,
    indicator: NavIndicator,
    radius: f32,
    /// Text on the frame, text on the marked row, the mark, the hover fill.
    ink: Hsla,
    ink_on: Hsla,
    mark: Hsla,
    fill: Hsla,
    accent: Hsla,
    line: Hsla,
}

fn rows(
    id: &ElementId,
    entries: &[Entry],
    guides: &[(usize, usize)],
    at: Option<usize>,
    labels: bool,
    paint: Paint,
    sp: Spacing,
    fold: &Entity<Fold>,
    on_select: &Option<ValueHandler<usize>>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let (row_h, gap) = (sp.row, sp.gap);
    let pos = at.and_then(|a| {
        entries
            .iter()
            .position(|e| e.index == a && matches!(e.act, Act::Pick | Act::Fold(_)))
    });
    let y = pos.map_or(0.0, |p| p as f32 * (row_h + gap));
    let mut list = div().relative().flex().flex_col().flex_none().gap(px(gap)).w_full();
    // Guide lines run from under a group's header to the middle of its last row.
    if labels {
        for (first, last) in guides {
            let top = (*first as f32 - 1.0) * (row_h + gap) + row_h / 2.0 + ICON_COL / 2.0 + 6.0;
            let bottom = *last as f32 * (row_h + gap) + row_h / 2.0;
            list = list.child(
                div()
                    .absolute()
                    .left(px(sp.inset() + ICON_COL / 2.0))
                    .top(px(top))
                    .w(px(1.0))
                    .h(px((bottom - top).max(0.0)))
                    .bg(paint.line),
            );
        }
    }
    if pos.is_some() {
        let base = div().absolute().left_0().w_full();
        let shape = match paint.indicator {
            NavIndicator::Pill | NavIndicator::Solid => {
                base.h(px(row_h)).rounded(px(paint.radius)).bg(paint.mark)
            }
            NavIndicator::Bar => base
                .w(px(3.0))
                .h(px(row_h - 16.0))
                .mt(px(8.0))
                .rounded(px(2.0))
                .bg(paint.mark),
            NavIndicator::Dot => base
                .w(px(6.0))
                .h(px(6.0))
                .mt(px((row_h - 6.0) / 2.0))
                .left_auto()
                .right(px(10.0))
                .rounded_full()
                .bg(paint.mark),
        };
        list = list.child(shape.with_spring(
            sub_id(id, "mark"),
            motion::spring(motion::SMOOTH, y),
            |d, v| d.top(px(v)),
        ));
    }
    for (i, e) in entries.iter().enumerate() {
        let on = Some(i) == pos;
        let hovered = keyed(sub_id(id, format!("hover-{}", e.index)), window, cx, || false);
        let over = *hovered.read(cx);
        let ink = if on && paint.indicator == NavIndicator::Solid {
            paint.ink_on
        } else if on {
            paint.accent_or(paint)
        } else {
            paint.ink
        };
        let (select, fold_state) = (on_select.clone(), fold.clone());
        let (index, act, hover, fill, glow, radius) = (e.index, e.act, paint.hover, paint.fill, paint.accent, paint.radius);
        let column = div()
            .flex_none()
            .w(px(ICON_COL))
            .flex()
            .items_center()
            .justify_center()
            .child(match &e.avatar {
                Some(url) => crate::components::pictures::web_picture(url, ICON_COL, ICON_COL, ICON_COL / 2.0)
                    .into_any_element(),
                None => Icon::new(e.icon.clone()).size(ICON).color(ink).into_any_element(),
            });
        let shift = if labels { sp.indent * e.depth as f32 } else { 0.0 };
        let stacked = sp.stacked && !labels;
        let inner = if stacked {
            div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(3.0))
                .w(px(sp.narrow - 2.0 * sp.pad))
                .h_full()
                .overflow_hidden()
                .text_color(ink)
                .font_weight(FontWeight::MEDIUM)
                .child(column)
                .child(div().w(px(sp.narrow - 2.0 * sp.pad - 4.0)).text_center().truncate().text_size(px(10.0)).child(e.label.clone()))
        } else {
            div()
            .relative()
            .flex()
            .items_center()
            .gap(px(sp.icon_gap))
            .size_full()
            .pl(px(sp.inset() + shift))
            .pr(px(sp.inset().min(12.0)))
            .text_color(ink)
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .child(column)
            .when(labels, |d| {
                d.child(div().flex_1().min_w_0().truncate().whitespace_nowrap().child(e.label.clone()))
                    .children(e.badge.clone().map(|b| {
                        div()
                            .px(px(6.0))
                            .rounded_full()
                            .text_size(px(10.0))
                            .bg(paint.accent.opacity(0.18))
                            .text_color(paint.accent)
                            .child(b)
                    }))
                    .when(e.unread, |d| {
                        d.child(div().flex_none().size(px(6.0)).rounded_full().bg(paint.accent))
                    })
                    .children(e.chevron.map(|open| {
                        Icon::new(if open { "chevron-up" } else { "chevron-down" })
                            .size(16.0)
                            .color(ink)
                    }))
            })
        };
        let row = div()
            .id(sub_id(id, format!("row-{}", e.index)))
            .h(px(row_h))
            .w_full()
            .flex_none()
            .rounded(px(radius))
            .cursor_pointer()
            .overflow_hidden()
            .on_hover(move |v, _, cx| {
                let v = *v;
                update(&hovered, cx, |h| *h = v);
            })
            .on_click(move |_, window, cx| {
                match act {
                    Act::Fold(group) => update(&fold_state, cx, |f| {
                        if !f.toggled.remove(&group) {
                            f.toggled.insert(group);
                        }
                    }),
                    Act::More(group) => update(&fold_state, cx, |f| {
                        if !f.more.remove(&group) {
                            f.more.insert(group);
                        }
                    }),
                    Act::Pick => {}
                }
                if !matches!(act, Act::More(_))
                    && let Some(f) = &select
                {
                    f(&index, window, cx);
                }
            })
            .child(inner);
        let row = row.with_spring(
            sub_id(id, format!("fx-{}", e.index)),
            motion::spring(motion::SNAPPY, if over && !on { 1.0 } else { 0.0 }),
            move |d, v| {
                let v = v.clamp(0.0, 1.0);
                match hover {
                    NavHover::Fill => d.bg(fill.opacity(fill.a * v)),
                    NavHover::Slide => d.bg(fill.opacity(fill.a * v * 0.5)).pl(px(5.0 * v)),
                    NavHover::Scale => d.bg(fill.opacity(fill.a * v * 0.5)).opacity(0.75 + 0.25 * v),
                    NavHover::Glow => d.shadow(vec![gpui::BoxShadow {
                        color: glow.opacity(0.45 * v),
                        offset: gpui::point(px(0.0), px(0.0)),
                        blur_radius: px(14.0 * v),
                        spread_radius: px(0.0),
                        inset: false,
                    }]),
                }
            },
        );
        list = list.child(if labels {
            row.into_any_element()
        } else {
            crate::components::overlays::Tooltip::new(sub_id(id, format!("tip-{}", e.index)), e.label.clone())
                .placement(crate::components::overlays::Placement::Right)
                .child(row)
                .into_any_element()
        });
    }
    list
}

impl Paint {
    fn accent_or(&self, p: Paint) -> Hsla {
        match p.indicator {
            NavIndicator::Solid => p.ink_on,
            _ => p.accent,
        }
    }
}

fn heading(title: SharedString, t: &Theme, ink: Hsla, inset: f32) -> Div {
    div()
        .h(px(40.0))
        .flex()
        .items_center()
        .px(px(inset))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
        .whitespace_nowrap()
        .child(title)
        .text_size(px(t.radius.min(15.0).max(14.0)))
}

impl RenderOnce for SideNav {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let radius = self.radius.unwrap_or(if self.style == SideNavStyle::Dock {
            20.0
        } else {
            (t.radius - 2.0).max(4.0)
        });
        let dark = false;
        let solid = self.indicator == NavIndicator::Solid;
        let paint = Paint {
            hover: self.hover,
            indicator: self.indicator,
            radius,
            ink: if dark { t.bg.opacity(0.7) } else { t.fg_muted },
            ink_on: if dark { t.fg } else { t.bg },
            mark: match self.indicator {
                NavIndicator::Pill => if dark { t.bg.opacity(0.18) } else { t.soft(Tone::Accent) },
                NavIndicator::Solid => if dark { t.bg } else { t.fg },
                _ => t.accent,
            },
            fill: if dark { t.bg.opacity(0.14) } else { t.surface_raised },
            accent: if dark && !solid { t.bg } else { t.accent },
            line: if dark { t.bg.opacity(0.3) } else { t.border_strong },
        };
        let tops = number(&self.items);
        let fold = keyed(sub_id(&self.id, "fold"), window, cx, Fold::default);
        let sp = if self.style == SideNavStyle::Rail && self.spacing == Spacing::default() {
            Spacing::rail()
        } else {
            self.spacing
        };
        let id = self.id.clone();
        let select = self.on_select.clone();
        let selected = self.selected;
        let right = self.right;
        let edge = |d: Div| if right { d.border_l_1() } else { d.border_r_1() };

        match self.style {
            SideNavStyle::Expanded | SideNavStyle::Rail | SideNavStyle::Inset => {
                let rail = self.style == SideNavStyle::Rail || (self.style == SideNavStyle::Expanded && self.collapsed);
                let top: Vec<Entry> = tops.iter().map(|(e, ..)| e.clone()).collect();
                let at = tops.iter().find(|(e, k, ..)| e.index == selected || k.iter().any(|x| x.index == selected)).map(|(e, ..)| e.index);
                let list = if rail {
                    rows(&id, &top, &[], at, false, paint, sp, &fold, &select, window, cx)
                } else {
                    let (shown, guides) = display(&tops, fold.read(cx), self.limit);
                    rows(&id, &shown, &guides, Some(selected), true, paint, sp, &fold, &select, window, cx)
                };
                let width = if rail { sp.narrow } else { sp.wide };
                let has_toggle = self.on_toggle.is_some() && self.style != SideNavStyle::Rail;
                let toggle = self.on_toggle.clone().filter(|_| has_toggle).map(|f| {
                    let open = !rail;
                    let title = self.title.clone().filter(|_| open);
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .h(px(sp.row))
                        .gap(px(sp.icon_gap))
                        .pl(px(sp.inset()))
                        .child(
                            div()
                                .id(sub_id(&id, "toggle"))
                                .flex_none()
                                .size(px(ICON_COL))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(6.0))
                                .cursor_pointer()
                                .text_color(t.fg_muted)
                                .hover(|d| d.bg(t.surface_raised).text_color(t.fg))
                                .on_click(move |_, window, cx| f(&open, window, cx))
                                .child(Icon::new(if open { "panel-left-close" } else { "panel-left-open" }).size(ICON)),
                        )
                        .children(title.map(|title| {
                            div().font_weight(FontWeight::SEMIBOLD).text_size(px(14.0)).child(title)
                        }))
                });
                let body = div()
                    .flex()
                    .flex_col()
                    .gap(px(sp.gap * 2.0))
                    .p(px(sp.pad))
                    .h_full()
                    .w_full()
                    .overflow_hidden()
                    .text_color(t.fg)
                    .children(toggle)
                    .children(self.title.filter(|_| !rail && !has_toggle).map(|title| heading(title, &t, t.fg, sp.inset())))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .child(if rail {
                                div()
                                    .id(sub_id(&id, "scroll-narrow"))
                                    .size_full()
                                    .overflow_y_scroll()
                                    .child(list)
                                    .into_any_element()
                            } else {
                                crate::scroll::ScrollView::new(sub_id(&id, "scroll"))
                                    .style(thin_bar())
                                    .child(div().mr(px(7.0)).child(list))
                                    .into_any_element()
                            }),
                    )
                    .children(self.footer.filter(|_| !rail));
                let frame = if self.style == SideNavStyle::Inset {
                    div().h_full().p(px(12.0)).child(
                        body.rounded(px(t.radius + 8.0))
                            .bg(t.surface)
                            .border_1()
                            .border_color(t.border)
                            .shadow(t.shadow_md()),
                    )
                } else {
                    edge(body.bg(t.surface)).border_color(t.border)
                };
                div()
                    .h_full()
                    .flex_none()
                    .child(frame)
                    .with_spring(
                        sub_id(&id, "width"),
                        motion::spring(motion::SMOOTH, width + if self.style == SideNavStyle::Inset { 24.0 } else { 0.0 }),
                        |d, v| d.w(px(v)),
                    )
                    .into_any_element()
            }
            SideNavStyle::Dock => {
                let top: Vec<Entry> = tops.iter().map(|(e, ..)| e.clone()).collect();
                let at = tops.iter().find(|(e, k, ..)| e.index == selected || k.iter().any(|x| x.index == selected)).map(|(e, ..)| e.index);
                // The pill is narrower than the bar and has a border, so its rows measure from it.
                let inner = Spacing { narrow: sp.narrow - 10.0, ..sp };
                let list = rows(&id, &top, &[], at, false, paint, inner, &fold, &select, window, cx);
                div()
                    .h_full()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .flex_none()
                    .px(px(12.0))
                    .child(
                        div()
                            .w(px(sp.narrow - 8.0))
                            .px(px(sp.pad))
                            .py(px(sp.pad + 4.0))
                            .rounded_full()
                            .bg(t.surface)
                            .border_1()
                            .border_color(t.border)
                            .shadow(t.shadow_lg())
                            .child(list),
                    )
                    .into_any_element()
            }
            SideNavStyle::Split => {
                let top: Vec<Entry> = tops.iter().map(|(e, ..)| e.clone()).collect();
                let section = tops
                    .iter()
                    .position(|(e, k, ..)| e.index == selected || k.iter().any(|x| x.index == selected))
                    .unwrap_or(0);
                let at = top.get(section).map(|e| e.index);
                let rail = rows(&id, &top, &[], at, false, paint, sp, &fold, &select, window, cx);
                let (head, kids) = tops
                    .get(section)
                    .map(|(e, k, ..)| (e.label.clone(), k.clone()))
                    .unwrap_or_default();
                let panel_items = if kids.is_empty() { Vec::new() } else { kids };
                let sub_id_ = sub_id(&id, "panel");
                let panel_at = panel_items.iter().find(|e| e.index == selected).map(|e| e.index);
                let panel_empty = panel_items.is_empty();
                let panel_items: Vec<Entry> = panel_items.into_iter().map(|mut e| { e.depth = 0; e }).collect();
                let panel_rows = rows(&sub_id_, &panel_items, &[], panel_at, true, paint, sp, &fold, &select, window, cx);
                // The panel content settles in again whenever the section changes.
                let panel = div()
                    .flex()
                    .flex_col()
                    .gap(px(sp.gap * 2.0))
                    .p(px(sp.pad))
                    .w(px(sp.wide - 20.0))
                    .h_full()
                    .bg(t.surface_raised)
                    .child(heading(head, &t, t.fg, sp.inset()))
                    .child(panel_rows)
                    .children(self.footer);
                let panel = crate::motion::enter(sub_id(&id, format!("panel-{section}")), (-10.0, 0.0), 220, panel);
                let order = |d: Div| if right { d.flex_row_reverse() } else { d };
                order(div().h_full().flex().flex_none())
                    .child(
                        edge(div().h_full().w(px(sp.narrow)).p(px(sp.pad)).bg(t.surface))
                            .border_color(t.border)
                            .child(rail),
                    )
                    .children((!panel_empty).then_some(panel))
                    .into_any_element()
            }
            SideNavStyle::Drawer => {
                let phase = presence(sub_id(&id, "presence"), self.open, Duration::from_millis(260), window, cx);
                let Some(phase) = phase else {
                    return div().into_any_element();
                };
                let top: Vec<Entry> = tops.iter().map(|(e, ..)| e.clone()).collect();
                let at = tops.iter().find(|(e, k, ..)| e.index == selected || k.iter().any(|x| x.index == selected)).map(|(e, ..)| e.index);
                let _ = (&top, at);
                let (shown, guides) = display(&tops, fold.read(cx), self.limit);
                let list = rows(&id, &shown, &guides, Some(selected), true, paint, sp, &fold, &select, window, cx);
                let dismiss = self.on_dismiss.clone();
                let panel = div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .when(right, |d| d.right_0())
                    .when(!right, |d| d.left_0())
                    .w(px(sp.wide + 28.0))
                    .p(px(sp.pad))
                    .flex()
                    .flex_col()
                    .gap(px(sp.gap * 2.0))
                    .bg(t.surface)
                    .shadow(t.shadow_lg())
                    .children(self.title.map(|title| heading(title, &t, t.fg, sp.inset())))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .child(
                                crate::scroll::ScrollView::new(sub_id(&id, "scroll"))
                                    .style(thin_bar())
                                    .child(div().mr(px(7.0)).child(list)),
                            ),
                    )
                    .children(self.footer);
                let scrim = div()
                    .id(sub_id(&id, "scrim"))
                    .absolute()
                    .size_full()
                    .bg(t.scrim)
                    .on_click(move |_, window, cx| {
                        if let Some(f) = &dismiss {
                            f(window, cx);
                        }
                    });
                let key = sub_id(&id, format!("slide-{}", phase.key()));
                let sign = if right { 1.0 } else { -1.0 };
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .child(scrim.with_animation(sub_id(&key, "fade"), motion::once(220), move |d, v| {
                        d.opacity(phase.visibility(v))
                    }))
                    .child(panel.with_animation(key, motion::once(260), move |d, v| {
                        let shown = phase.visibility(v);
                        let off = (sp.wide + 28.0) * (1.0 - shown) * sign;
                        if right { d.right(px(-off)) } else { d.left(px(off)) }
                    }))
                    .into_any_element()
            }
        }
    }
}
