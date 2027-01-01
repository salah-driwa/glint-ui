//! What a settings panel drives: the look, the sidebar and the way widgets are laid out.
//!
//! The shell reads the sidebar choice from here and a [`WidgetBoard`] reads the layout, so an
//! [`AppearancePanel`] changes a whole app live without the app wiring each choice.

use std::collections::HashSet;
use std::rc::Rc;

use gpui::{Div, Global};

use crate::components::actions::IconButton;
use crate::components::button::{Button, ButtonVariant};
use crate::components::controls::{SegmentedControl, Slider};
use crate::components::navigation::{Side, SidebarMode};
use crate::components::sidenav::SideNavStyle;
use crate::prelude::*;
use crate::state::{keyed, sub_id, update};
use crate::theme::{self, Accent, Density, Preset, Shadows};

/// How a [`WidgetBoard`] packs its widgets.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LayoutMode {
    /// Three columns.
    #[default]
    Grid,
    /// Two columns.
    Columns,
    /// One column.
    Stack,
}

impl LayoutMode {
    pub const ALL: [LayoutMode; 3] = [LayoutMode::Grid, LayoutMode::Columns, LayoutMode::Stack];

    pub fn name(self) -> &'static str {
        match self {
            LayoutMode::Grid => "Grid",
            LayoutMode::Columns => "Columns",
            LayoutMode::Stack => "Stack",
        }
    }

    /// Columns a row holds.
    pub fn columns(self) -> usize {
        match self {
            LayoutMode::Grid => 3,
            LayoutMode::Columns => 2,
            LayoutMode::Stack => 1,
        }
    }
}

/// The app-wide choices a settings panel changes.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Arrangement {
    pub sidebar: SidebarMode,
    pub side: Side,
    pub layout: LayoutMode,
    /// A `SideNav` design for the shell; `None` keeps the classic `Sidebar` with its modes.
    pub design: Option<SideNavStyle>,
}

impl Global for Arrangement {}

pub fn arrangement(cx: &App) -> Arrangement {
    cx.try_global::<Arrangement>().copied().unwrap_or_default()
}

fn change(cx: &mut App, f: impl FnOnce(&mut Arrangement)) {
    let mut next = arrangement(cx);
    f(&mut next);
    cx.set_global(next);
    cx.refresh_windows();
}

pub fn set_sidebar_mode(mode: SidebarMode, cx: &mut App) {
    change(cx, |a| a.sidebar = mode);
}

pub fn set_sidebar_side(side: Side, cx: &mut App) {
    change(cx, |a| a.side = side);
}

pub fn set_sidebar_design(design: Option<SideNavStyle>, cx: &mut App) {
    change(cx, |a| a.design = design);
}

pub fn set_layout(layout: LayoutMode, cx: &mut App) {
    change(cx, |a| a.layout = layout);
}

// ---------------------------------------------------------------------------------------------
// AppearancePanel
// ---------------------------------------------------------------------------------------------

/// Controls for the theme preset, accent, corner radius, density, shadows, sidebar and layout.
/// Every change applies at once to the whole app.
#[derive(IntoElement)]
pub struct AppearancePanel {
    id: ElementId,
    theme: bool,
    sidebar: bool,
    layout: bool,
    width: f32,
}

impl AppearancePanel {
    pub fn new(id: impl Into<ElementId>) -> Self {
        AppearancePanel {
            id: id.into(),
            theme: true,
            sidebar: true,
            layout: true,
            width: 300.0,
        }
    }

    /// Show the preset, accent, radius, density and shadow controls (on by default).
    pub fn theme(mut self, on: bool) -> Self {
        self.theme = on;
        self
    }

    /// Show the sidebar mode and side (on by default).
    pub fn sidebar(mut self, on: bool) -> Self {
        self.sidebar = on;
        self
    }

    /// Show the layout choice (on by default).
    pub fn layout(mut self, on: bool) -> Self {
        self.layout = on;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

fn section(title: &str, t: &Theme) -> Div {
    div()
        .pt(px(4.0))
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.fg_subtle)
        .child(title.to_uppercase())
}

fn segments<T: Copy + 'static>(
    id: ElementId,
    items: &[T],
    name: impl Fn(T) -> &'static str,
    at: Option<usize>,
    width: f32,
    on: impl Fn(T, &mut App) + 'static,
) -> SegmentedControl {
    let all: Vec<T> = items.to_vec();
    let mut control = SegmentedControl::new(id)
        .selected(at.unwrap_or(usize::MAX))
        .item_width(width);
    for item in items {
        control = control.item(name(*item));
    }
    control.on_change(move |ix, _, cx| {
        if let Some(item) = all.get(*ix) {
            on(*item, cx);
        }
    })
}

impl RenderOnce for AppearancePanel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let look = theme::look(cx);
        let arrangement = arrangement(cx);
        let id = self.id;
        let each = |n: usize| (self.width - 8.0) / n as f32 - 2.0;

        let mut panel = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .w(px(self.width))
            .text_size(px(12.0));

        if self.theme {
            let preset_at = look.preset.and_then(|p| Preset::ALL.iter().position(|x| *x == p));
            let accents = Accent::ALL.iter().map(|a| {
                let on = *a == t.accent_name;
                let a = *a;
                let color = Theme::new(Mode::Light, a).accent;
                div()
                    .id(sub_id(&id, format!("accent-{}", a.name())))
                    .size(px(22.0))
                    .rounded_full()
                    .bg(color)
                    .cursor_pointer()
                    .border_2()
                    .border_color(if on { t.fg } else { t.border })
                    .on_click(move |_, _, cx| theme::set_accent(a, cx))
            });
            panel = panel
                .child(section("Theme", &t))
                .child(segments(
                    sub_id(&id, "preset"),
                    &Preset::ALL,
                    Preset::name,
                    preset_at,
                    each(3),
                    |p, cx| theme::set_preset(p, cx),
                ))
                .child(section("Accent", &t))
                .child(div().flex().gap(px(8.0)).children(accents))
                .child(section("Corner radius", &t))
                .child(
                    Slider::new(sub_id(&id, "radius"))
                        .range(0.0, 28.0)
                        .step(1.0)
                        .value(t.radius)
                        .width(self.width - 8.0)
                        .on_change(|v, _, cx| theme::set_radius(*v, cx)),
                )
                .child(section("Density", &t))
                .child(segments(
                    sub_id(&id, "density"),
                    &Density::ALL,
                    Density::name,
                    Density::ALL.iter().position(|d| *d == look.density),
                    each(3),
                    |d, cx| theme::set_density(d, cx),
                ))
                .child(section("Shadows", &t))
                .child(segments(
                    sub_id(&id, "shadows"),
                    &Shadows::ALL,
                    Shadows::name,
                    Shadows::ALL.iter().position(|d| *d == look.shadows),
                    each(4),
                    |d, cx| theme::set_shadows(d, cx),
                ));
        }
        if self.sidebar {
            let design_at = arrangement
                .design
                .and_then(|d| SideNavStyle::ALL.iter().position(|x| *x == d))
                .map_or(0, |i| i + 1);
            // Seven choices do not fit one row, so they wrap onto as many as they need.
            let mut names = vec![SharedString::from("Classic")];
            names.extend(SideNavStyle::ALL.iter().map(|s| SharedString::from(s.name())));
            let chips = names.into_iter().enumerate().map(|(at, name)| {
                crate::components::controls::Chip::new(sub_id(&id, format!("design-{at}")), name)
                    .selected(at == design_at)
                    .check(false)
                    .on_change(move |_, _, cx| set_sidebar_design(at.checked_sub(1).map(|i| SideNavStyle::ALL[i]), cx))
            });
            panel = panel
                .child(section("Sidebar design", &t))
                .child(div().flex().flex_wrap().gap_2().children(chips))
                .child(section("Sidebar", &t))
                .child(segments(
                    sub_id(&id, "sidebar"),
                    &SidebarMode::ALL,
                    SidebarMode::name,
                    SidebarMode::ALL.iter().position(|m| *m == arrangement.sidebar),
                    each(4),
                    set_sidebar_mode,
                ))
                .child(segments(
                    sub_id(&id, "side"),
                    &[Side::Left, Side::Right],
                    |s| if s == Side::Left { "Left" } else { "Right" },
                    Some(if arrangement.side == Side::Left { 0 } else { 1 }),
                    each(2),
                    set_sidebar_side,
                ));
        }
        if self.layout {
            panel = panel
                .child(section("Layout", &t))
                .child(segments(
                    sub_id(&id, "layout"),
                    &LayoutMode::ALL,
                    LayoutMode::name,
                    LayoutMode::ALL.iter().position(|m| *m == arrangement.layout),
                    each(3),
                    set_layout,
                ));
        }
        panel.child(
            Button::new(sub_id(&id, "replay"))
                .label("Replay animations")
                .icon("rotate-ccw")
                .variant(ButtonVariant::Outline)
                .on_click(|_, _, cx| crate::reveal::replay(cx)),
        )
    }
}

// ---------------------------------------------------------------------------------------------
// WidgetBoard
// ---------------------------------------------------------------------------------------------

type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// One tile of a [`WidgetBoard`].
pub struct Widget {
    key: SharedString,
    title: SharedString,
    span: usize,
    build: Build,
}

impl Widget {
    /// `key` names it in saved orders; `title` shows while the board is being edited.
    pub fn new(
        key: impl Into<SharedString>,
        title: impl Into<SharedString>,
        build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Widget {
            key: key.into(),
            title: title.into(),
            span: 1,
            build: Rc::new(build),
        }
    }

    /// How many columns wide it wants to be in a grid (more than the layout has is cut down).
    pub fn span(mut self, span: usize) -> Self {
        self.span = span.max(1);
        self
    }
}

#[derive(Default)]
struct BoardState {
    order: Vec<SharedString>,
    hidden: HashSet<SharedString>,
    /// Counts moves, so the board can play a short settle animation.
    moves: u64,
}

/// Widgets in rows that follow the app's layout choice, which the user can reorder and hide
/// while `.editing(true)`. Pair with an [`AppearancePanel`].
#[derive(IntoElement)]
pub struct WidgetBoard {
    id: ElementId,
    widgets: Vec<Widget>,
    layout: Option<LayoutMode>,
    editing: bool,
    gap: Option<f32>,
    on_change: Option<Rc<dyn Fn(&Vec<SharedString>, &HashSet<SharedString>, &mut Window, &mut App)>>,
    order: Option<Vec<SharedString>>,
}

impl WidgetBoard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        WidgetBoard {
            id: id.into(),
            widgets: Vec::new(),
            layout: None,
            editing: false,
            gap: None,
            on_change: None,
            order: None,
        }
    }

    pub fn widget(mut self, widget: Widget) -> Self {
        self.widgets.push(widget);
        self
    }

    /// Force a layout instead of following the app-wide choice.
    pub fn layout(mut self, layout: LayoutMode) -> Self {
        self.layout = Some(layout);
        self
    }

    /// Show the move and hide controls on every widget.
    pub fn editing(mut self, editing: bool) -> Self {
        self.editing = editing;
        self
    }

    /// Pixels between widgets; by default 16 scaled by the density.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// The order to start with, by widget key, for example one loaded from disk.
    pub fn initial_order(mut self, order: Vec<SharedString>) -> Self {
        self.order = Some(order);
        self
    }

    /// Called after a move or a hide with the order and the hidden keys, so the app can save them.
    pub fn on_change(
        mut self,
        f: impl Fn(&Vec<SharedString>, &HashSet<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for WidgetBoard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let mode = self.layout.unwrap_or_else(|| arrangement(cx).layout);
        let cols = mode.columns();
        let gap = self.gap.unwrap_or_else(|| t.space(16.0));
        let initial = self.order.clone();
        let state = keyed(sub_id(&self.id, "state"), window, cx, move || BoardState {
            order: initial.unwrap_or_default(),
            ..Default::default()
        });

        // The saved order first, then whatever is new.
        let mut order: Vec<SharedString> = state
            .read(cx)
            .order
            .iter()
            .filter(|k| self.widgets.iter().any(|w| &w.key == *k))
            .cloned()
            .collect();
        for w in &self.widgets {
            if !order.contains(&w.key) {
                order.push(w.key.clone());
            }
        }
        let hidden = state.read(cx).hidden.clone();
        let moves = state.read(cx).moves;
        let editing = self.editing;

        let mut widgets = self.widgets;
        widgets.sort_by_key(|w| order.iter().position(|k| *k == w.key).unwrap_or(usize::MAX));
        let shown: Vec<&Widget> = widgets
            .iter()
            .filter(|w| editing || !hidden.contains(&w.key))
            .collect();

        // Pack widgets into rows of `cols` columns.
        let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
        let mut used = 0;
        for (i, w) in shown.iter().enumerate() {
            let span = w.span.min(cols);
            if used + span > cols {
                rows.push(Vec::new());
                used = 0;
            }
            rows.last_mut().unwrap().push(i);
            used += span;
        }

        let notify = self.on_change.clone();
        let count = shown.len();
        let mut body = div().flex().flex_col().w_full().gap(px(gap));
        for (r, row) in rows.iter().enumerate() {
            let mut line = div().flex().w_full().gap(px(gap)).items_stretch();
            for &i in row {
                let w = shown[i];
                let key = w.key.clone();
                let off = hidden.contains(&key);
                let inner = (w.build)(window, cx);
                let mut tile = div()
                    .flex()
                    .flex_col()
                    .flex_grow(w.span.min(cols) as f32)
                    .flex_basis(relative(0.0))
                    .min_w_0()
                    .gap(px(6.0));
                if editing {
                    let step = |name: &'static str, icon: &'static str, delta: isize, enabled: bool| {
                        let (state, key, order, notify) = (state.clone(), key.clone(), order.clone(), notify.clone());
                        IconButton::new(sub_id(&self.id, format!("{name}-{key}")), icon).on_click(move |window, cx| {
                            if !enabled {
                                return;
                            }
                            let mut next = order.clone();
                            if let Some(at) = next.iter().position(|k| *k == key) {
                                let to = (at as isize + delta).clamp(0, next.len() as isize - 1) as usize;
                                next.swap(at, to);
                            }
                            update(&state, cx, |s| {
                                s.order = next.clone();
                                s.moves += 1;
                            });
                            if let Some(f) = &notify {
                                let hidden = state.read(cx).hidden.clone();
                                f(&next, &hidden, window, cx);
                            }
                        })
                    };
                    let hide = {
                        let (state, key, notify) = (state.clone(), key.clone(), notify.clone());
                        IconButton::new(sub_id(&self.id, format!("eye-{key}")), if off { "eye" } else { "eye-off" })
                            .on_click(move |window, cx| {
                                update(&state, cx, |s| {
                                    if !s.hidden.remove(&key) {
                                        s.hidden.insert(key.clone());
                                    }
                                    s.moves += 1;
                                });
                                if let Some(f) = &notify {
                                    let (order, hidden) = {
                                        let s = state.read(cx);
                                        (s.order.clone(), s.hidden.clone())
                                    };
                                    f(&order, &hidden, window, cx);
                                }
                            })
                    };
                    let place = order.iter().position(|k| *k == key).unwrap_or(0);
                    tile = tile
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .px(px(8.0))
                                .h(px(30.0))
                                .rounded(px(t.radius))
                                .bg(t.soft(Tone::Accent))
                                .text_color(t.accent)
                                .child(Icon::new("grip-vertical").size(14.0).color(t.accent))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(w.title.clone()),
                                )
                                .child(step("back", "arrow-left", -1, place > 0))
                                .child(step("next", "arrow-right", 1, place + 1 < order.len()))
                                .child(hide),
                        )
                        .child(
                            div()
                                .flex_1()
                                .rounded(px(t.radius + 4.0))
                                .border_1()
                                .border_dashed()
                                .border_color(t.accent.opacity(0.5))
                                .when(off, |d| d.opacity(0.35))
                                .child(inner),
                        );
                } else {
                    tile = tile.child(inner);
                }
                line = line.child(tile);
            }
            // A last row that is not full keeps the widgets' sizes instead of stretching them.
            let filled: usize = row.iter().map(|i| shown[*i].span.min(cols)).sum();
            if filled < cols && r + 1 == rows.len() && count > 0 && cols > 1 {
                line = line.child(
                    div()
                        .flex_grow((cols - filled) as f32)
                        .flex_basis(relative(0.0))
                        .min_w_0(),
                );
            }
            body = body.child(line);
        }

        // The whole board settles again when the layout or the order changes.
        let key = format!("{}-{:?}-{moves}", self.id, mode);
        crate::motion::enter(ElementId::Name(key.into()), (0.0, 10.0), 260, body)
    }
}

/// A button that opens an [`AppearancePanel`] in a popover: drop it in a title bar.
pub fn appearance_button(id: impl Into<ElementId>) -> crate::components::overlays::Popover {
    use crate::components::overlays::{Placement, Popover};
    let id: ElementId = id.into();
    let panel_id = sub_id(&id, "panel");
    Popover::new(id.clone())
        .placement(Placement::BottomEnd)
        .width(330.0)
        .trigger(IconButton::new(sub_id(&id, "trigger"), "sliders-horizontal"))
        .content(move |_, _, _| AppearancePanel::new(panel_id.clone()).into_any_element())
}
