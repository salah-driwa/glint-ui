//! Buttons beyond the basic one: groups, toggles, speed dial, and buttons with motion.

use web_time::Instant;
use std::{
    rc::Rc,
    time::Duration,
};

use gpui::{Animation, AnimationExt as _, ClipboardItem, Empty, PathBuilder, Render, prelude::*};

use crate::components::controls::tabbable;
use crate::components::button::{ButtonVariant, Size};
use crate::overlay::{floating, probe, trigger_bounds};
use crate::prelude::*;
use crate::presence::{Phase, presence};
use crate::state::{Handler, keyed, sub_id, update};

/// Hover flag for a component, and the handle its `on_hover` writes to.
fn hover_state(id: &ElementId, window: &mut Window, cx: &mut App) -> (Entity<bool>, bool) {
    let state = keyed(sub_id(id, "hover"), window, cx, || false);
    let value = *state.read(cx);
    (state, value)
}

fn flag(on: bool) -> f32 {
    if on { 1.0 } else { 0.0 }
}

/// Fill and ink of a tone used as a solid background.
fn solid(t: &Theme, tone: Tone) -> (Hsla, Hsla) {
    match tone {
        Tone::Neutral => (t.fg, t.bg),
        other => (t.tone(other), t.accent_fg),
    }
}

/// How far the edge of a rounded box is from its top (and bottom) at `x`.
fn pill_inset(x: f32, width: f32, radius: f32) -> f32 {
    let dx = (radius - x).max(x - (width - radius)).max(0.0);
    radius - (radius * radius - dx.min(radius).powi(2)).sqrt()
}

fn inside_pill(x: f32, y: f32, width: f32, height: f32, radius: f32) -> bool {
    if x < 0.0 || y < 0.0 || x > width || y > height {
        return false;
    }
    let dx = (radius - x).max(x - (width - radius)).max(0.0);
    let dy = (radius - y).max(y - (height - radius)).max(0.0);
    dx * dx + dy * dy <= radius * radius
}

fn paint_polygon(window: &mut Window, points: &[Point<Pixels>], color: Hsla) {
    let Some((first, rest)) = points.split_first() else {
        return;
    };
    let mut path = PathBuilder::fill();
    path.move_to(*first);
    for p in rest {
        path.line_to(*p);
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// The part of a rounded box left of `until`, since children cannot be clipped round.
fn paint_progress(window: &mut Window, bounds: Bounds<Pixels>, radius: f32, until: f32, color: Hsla) {
    let width = f32::from(bounds.size.width);
    let height = f32::from(bounds.size.height);
    let radius = radius.min(height / 2.0).min(width / 2.0);
    if until <= 0.5 {
        return;
    }
    let corners = [
        (width - radius, radius, -90.0f32),
        (width - radius, height - radius, 0.0),
        (radius, height - radius, 90.0),
        (radius, radius, 180.0),
    ];
    let mut points = Vec::with_capacity(36);
    for (cx, cy, start) in corners {
        for step in 0..=8 {
            let a = (start + step as f32 * 90.0 / 8.0).to_radians();
            let x = (cx + radius * a.cos()).min(until);
            let y = cy + radius * a.sin();
            points.push(point(bounds.origin.x + px(x), bounds.origin.y + px(y)));
        }
    }
    paint_polygon(window, &points, color);
}

/// Fade and slide a floating menu in or out. `from` is the vertical start offset.
fn menu_motion(id: &ElementId, phase: Phase, from: f32, menu: gpui::Stateful<gpui::Div>) -> AnyElement {
    menu.relative()
        .with_animation(
            sub_id(id, phase.key()),
            motion::once(motion::FAST),
            move |el, t| {
                let v = phase.visibility(t);
                el.opacity(v).top(px(from * (1.0 - v)))
            },
        )
        .into_any_element()
}

// ---------------------------------------------------------------- IconButton

/// A round button with one icon that grows on hover, with an optional count badge.
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: SharedString,
    variant: ButtonVariant,
    tone: Tone,
    size: Size,
    badge: Option<usize>,
    disabled: bool,
    on_click: Option<Handler>,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, icon: impl Into<SharedString>) -> Self {
        IconButton {
            id: id.into(),
            icon: icon.into(),
            variant: ButtonVariant::Ghost,
            tone: Tone::Neutral,
            size: Size::Md,
            badge: None,
            disabled: false,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// A small count in the corner; zero hides it.
    pub fn badge(mut self, count: usize) -> Self {
        self.badge = Some(count);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (hovered, over) = hover_state(&self.id, window, cx);
        let over = over && !self.disabled;
        let (height, _, text) = self.size.metrics();
        let (fill, on_fill) = solid(&t, self.tone);
        let clear = t.surface.opacity(0.0);
        let (rest, hot, ink) = match self.variant {
            ButtonVariant::Primary => (fill, motion::mix(fill, t.fg, 0.14), on_fill),
            ButtonVariant::Secondary => (t.surface_raised, motion::mix(t.surface_raised, t.fg, 0.1), t.fg),
            ButtonVariant::Outline | ButtonVariant::Ghost => (clear, t.surface_raised, fill),
            ButtonVariant::Soft => (fill.opacity(0.14), fill.opacity(0.26), fill),
        };
        let name = self.icon;
        let icon_size = text + 4.0;
        let badge = self.badge.filter(|n| *n > 0);

        let glyph = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(height))
            .with_spring(
                sub_id(&self.id, "pop"),
                motion::spring(motion::BOUNCY, flag(over)),
                move |el, v| el.child(Icon::new(name).size(icon_size * (1.0 + 0.18 * v)).color(ink)),
            );

        let face = div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .size(px(height))
            .rounded_full()
            .when(self.variant == ButtonVariant::Outline, |d| {
                d.border_1().border_color(t.border_strong)
            })
            .when(self.disabled, |d| d.opacity(0.45))
            .when(!self.disabled, |d| d.cursor_pointer().active(|s| s.opacity(0.75)))
            .child(glyph)
            .when_some(badge, |d, n| {
                let text = if n > 99 { "99+".to_string() } else { n.to_string() };
                d.child(
                    div()
                        .absolute()
                        .top(px(-3.0))
                        .right(px(-5.0))
                        .min_w(px(16.0))
                        .h(px(16.0))
                        .px(px(4.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(t.danger)
                        .text_color(t.accent_fg)
                        .text_size(px(10.0))
                        .font_weight(FontWeight::BOLD)
                        .child(text),
                )
            })
            .on_hover(move |v, _, cx| {
                let v = *v;
                update(&hovered, cx, |h| *h = v);
            })
            .when_some(self.on_click.filter(|_| !self.disabled), |d, click| {
                d.on_click(move |_, window, cx| click(window, cx))
            });

        face.with_spring(
            sub_id(&self.id, "fill"),
            motion::spring(motion::SNAPPY, flag(over)),
            move |face, v| face.bg(motion::mix(rest, hot, v)),
        )
    }
}

// ------------------------------------------------------- ButtonGroup, toggles

/// One cell of a joined group.
struct Cell {
    icon: Option<SharedString>,
    label: Option<SharedString>,
    on: bool,
}

/// Cells joined in one frame. The end cells carry the rounded corners.
fn joined(
    id: &ElementId,
    cells: Vec<Cell>,
    size: Size,
    on_cell: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Div {
    let t = cx.theme().clone();
    let (height, pad, text) = size.metrics();
    let radius = t.radius - 2.0;
    let count = cells.len();
    let mut frame = div()
        .flex()
        .flex_none()
        .rounded(px(radius))
        .border_1()
        .border_color(t.border_strong)
        .bg(t.surface);
    for (ix, cell) in cells.into_iter().enumerate() {
        let cell_id = sub_id(id, ix);
        let (hovered, over) = hover_state(&cell_id, window, cx);
        let ink = if cell.on { t.accent } else { t.fg };
        let target = flag(cell.on);
        let rest = if over {
            t.surface_raised
        } else {
            t.surface_raised.opacity(0.0)
        };
        let lit = t.soft(Tone::Accent);
        let icon_only = cell.label.is_none();
        let on_cell = on_cell.clone();
        let inner = radius - 1.0;
        let face = div()
            .id(cell_id.clone())
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .h(px(height - 2.0))
            .map(|d| if icon_only { d.w(px(height)) } else { d.px(px(pad)) })
            .when(ix > 0, |d| d.border_l_1().border_color(t.border))
            .when(ix == 0, |d| d.rounded_l(px(inner)))
            .when(ix + 1 == count, |d| d.rounded_r(px(inner)))
            .cursor_pointer()
            .active(|s| s.opacity(0.7))
            .text_size(px(text))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .when_some(cell.icon, |d, name| {
                d.child(Icon::new(name).size(text + 2.0).color(ink))
            })
            .when_some(cell.label, |d, label| d.child(label))
            .on_hover(move |v, _, cx| {
                let v = *v;
                update(&hovered, cx, |h| *h = v);
            })
            .when_some(on_cell, |d, f| d.on_click(move |_, window, cx| f(ix, window, cx)));
        frame = frame.child(face.with_spring(
            sub_id(&cell_id, "fill"),
            motion::spring(motion::SNAPPY, target),
            move |face, v| face.bg(motion::mix(rest, lit, v)),
        ));
    }
    frame
}

/// Related actions joined into one bar. `on_click` gets the index of the item.
#[derive(IntoElement)]
pub struct ButtonGroup {
    id: ElementId,
    items: Vec<(Option<SharedString>, Option<SharedString>)>,
    size: Size,
    on_click: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
}

impl ButtonGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ButtonGroup {
            id: id.into(),
            items: Vec::new(),
            size: Size::Md,
            on_click: None,
        }
    }

    pub fn item(mut self, label: impl Into<SharedString>) -> Self {
        self.items.push((None, Some(label.into())));
        self
    }

    pub fn icon_item(mut self, icon: impl Into<SharedString>) -> Self {
        self.items.push((Some(icon.into()), None));
        self
    }

    pub fn labeled_item(mut self, icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.items.push((Some(icon.into()), Some(label.into())));
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn on_click(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cells = self
            .items
            .into_iter()
            .map(|(icon, label)| Cell {
                icon,
                label,
                on: false,
            })
            .collect();
        joined(&self.id, cells, self.size, self.on_click, window, cx)
    }
}

/// A button that stays pressed.
#[derive(IntoElement)]
pub struct ToggleButton {
    id: ElementId,
    pressed: bool,
    icon: Option<SharedString>,
    label: Option<SharedString>,
    size: Size,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(&bool, &mut Window, &mut App)>>,
}

impl ToggleButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ToggleButton {
            id: id.into(),
            pressed: false,
            icon: None,
            label: None,
            size: Size::Md,
            disabled: false,
            on_change: None,
        }
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for ToggleButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (hovered, over) = hover_state(&self.id, window, cx);
        let (height, pad, text) = self.size.metrics();
        let pressed = self.pressed;
        let ink = if pressed { t.accent } else { t.fg_muted };
        let rest = if over && !self.disabled {
            t.surface_raised
        } else {
            t.surface_raised.opacity(0.0)
        };
        let lit = t.soft(Tone::Accent);
        let line = t.border_strong;
        let line_on = t.accent;
        let icon_only = self.label.is_none();
        let face = div()
            .id(self.id.clone())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .h(px(height))
            .map(|d| if icon_only { d.w(px(height)) } else { d.px(px(pad)) })
            .rounded(px(t.radius - 2.0))
            .border_1()
            .text_size(px(text))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .when(self.disabled, |d| d.opacity(0.45))
            .when(!self.disabled, |d| {
                tabbable(d, &t).cursor_pointer().active(|s| s.opacity(0.7))
            })
            .when_some(self.icon, |d, name| {
                d.child(Icon::new(name).size(text + 2.0).color(ink))
            })
            .when_some(self.label, |d, label| d.child(label))
            .on_hover(move |v, _, cx| {
                let v = *v;
                update(&hovered, cx, |h| *h = v);
            })
            .when_some(self.on_change.filter(|_| !self.disabled), |d, f| {
                d.on_click(move |_, window, cx| f(&!pressed, window, cx))
            });
        face.with_spring(
            sub_id(&self.id, "fill"),
            motion::spring(motion::SNAPPY, flag(pressed)),
            move |face, v| {
                face.bg(motion::mix(rest, lit, v))
                    .border_color(motion::mix(line, line_on, v))
            },
        )
    }
}

/// Joined toggles. One choice by default, any number with `multiple`.
#[derive(IntoElement)]
pub struct ToggleGroup {
    id: ElementId,
    items: Vec<(Option<SharedString>, Option<SharedString>)>,
    selected: Vec<usize>,
    multiple: bool,
    size: Size,
    on_change: Option<Rc<dyn Fn(&Vec<usize>, &mut Window, &mut App)>>,
}

impl ToggleGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ToggleGroup {
            id: id.into(),
            items: Vec::new(),
            selected: Vec::new(),
            multiple: false,
            size: Size::Md,
            on_change: None,
        }
    }

    pub fn item(mut self, label: impl Into<SharedString>) -> Self {
        self.items.push((None, Some(label.into())));
        self
    }

    pub fn icon_item(mut self, icon: impl Into<SharedString>) -> Self {
        self.items.push((Some(icon.into()), None));
        self
    }

    pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self {
        self.selected = selected.into_iter().collect();
        self
    }

    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for ToggleGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cells = self
            .items
            .into_iter()
            .enumerate()
            .map(|(ix, (icon, label))| Cell {
                icon,
                label,
                on: self.selected.contains(&ix),
            })
            .collect();
        let selected = self.selected;
        let multiple = self.multiple;
        let on_cell = self.on_change.map(|f| {
            Rc::new(move |ix: usize, window: &mut Window, cx: &mut App| {
                let mut next = selected.clone();
                if multiple {
                    match next.iter().position(|s| *s == ix) {
                        Some(at) => {
                            next.remove(at);
                        }
                        None => next.push(ix),
                    }
                } else {
                    next = vec![ix];
                }
                f(&next, window, cx)
            }) as Rc<dyn Fn(usize, &mut Window, &mut App)>
        });
        joined(&self.id, cells, self.size, on_cell, window, cx)
    }
}

// --------------------------------------------------------------- SplitButton

/// A main action with a chevron that opens the other choices.
#[derive(IntoElement)]
pub struct SplitButton {
    id: ElementId,
    label: SharedString,
    icon: Option<SharedString>,
    options: Vec<SharedString>,
    tone: Tone,
    size: Size,
    on_click: Option<Handler>,
    on_select: Option<Rc<dyn Fn(&usize, &mut Window, &mut App)>>,
}

impl SplitButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        SplitButton {
            id: id.into(),
            label: label.into(),
            icon: None,
            options: Vec::new(),
            tone: Tone::Accent,
            size: Size::Md,
            on_click: None,
            on_select: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push(label.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }

    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for SplitButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let open = keyed(sub_id(&self.id, "open"), window, cx, || false);
        let is_open = *open.read(cx);
        let trigger = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let bounds = trigger.read(cx).0;
        let (height, pad, text) = self.size.metrics();
        let radius = t.radius - 2.0;
        let (fill, ink) = solid(&t, self.tone);
        let hot = motion::mix(fill, t.fg, 0.14);
        let on_click = self.on_click;

        let main = div()
            .id(sub_id(&self.id, "main"))
            .flex()
            .items_center()
            .gap(px(6.0))
            .h(px(height))
            .px(px(pad))
            .rounded_l(px(radius))
            .bg(fill)
            .hover(move |s| s.bg(hot))
            .active(|s| s.opacity(0.8))
            .cursor_pointer()
            .when_some(self.icon, |d, name| {
                d.child(Icon::new(name).size(text + 2.0).color(ink))
            })
            .child(self.label)
            .when_some(on_click, |d, f| d.on_click(move |_, window, cx| f(window, cx)));

        let toggle = open.clone();
        let turn = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(16.0))
            .with_spring(
                sub_id(&self.id, "turn"),
                motion::spring(motion::SNAPPY, flag(is_open)),
                move |el, v| el.child(Icon::new("chevron-down").size(14.0).color(ink).rotate(v * 0.5)),
            );
        let chevron = div()
            .id(sub_id(&self.id, "more"))
            .flex()
            .items_center()
            .justify_center()
            .h(px(height))
            .w(px(height - 4.0))
            .rounded_r(px(radius))
            .border_l_1()
            .border_color(ink.opacity(0.3))
            .bg(fill)
            .hover(move |s| s.bg(hot))
            .cursor_pointer()
            .child(turn)
            .on_click(move |_, _, cx| update(&toggle, cx, |o| *o = !*o));

        let phase = presence(
            sub_id(&self.id, "presence"),
            is_open,
            Duration::from_millis(motion::FAST),
            window,
            cx,
        );
        let menu = phase.map(|phase| {
            let mut list = div()
                .id(sub_id(&self.id, "menu"))
                .flex()
                .flex_col()
                .min_w(px(190.0))
                .p(px(4.0))
                .rounded(px(t.radius))
                .border_1()
                .border_color(t.border)
                .bg(t.surface_raised)
                .shadow(t.shadow_lg())
                .text_color(t.fg)
                .text_size(px(text));
            for (ix, option) in self.options.into_iter().enumerate() {
                let open = open.clone();
                let select = self.on_select.clone();
                let wash = t.soft(Tone::Accent);
                list = list.child(
                    div()
                        .id(sub_id(&self.id, ix))
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(radius - 2.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(wash))
                        .child(option)
                        .on_click(move |_, window, cx| {
                            update(&open, cx, |o| *o = false);
                            if let Some(select) = &select {
                                select(&ix, window, cx);
                            }
                        }),
                );
            }
            let close = open.clone();
            let list = list.on_mouse_down_out(move |event, _, cx| {
                if !bounds.contains(&event.position) {
                    update(&close, cx, |o| *o = false);
                }
            });
            floating(
                bounds,
                Anchor::TopRight,
                Anchor::BottomRight,
                6.0,
                menu_motion(&self.id, phase, -8.0, list),
            )
        });

        div()
            .relative()
            .flex()
            .flex_none()
            .text_size(px(text))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .child(probe(&trigger))
            .child(main)
            .child(chevron)
            .children(menu)
    }
}

// ------------------------------------------------------ FloatingActionButton

/// A round button that fans out more actions above it (speed dial).
#[derive(IntoElement)]
pub struct FloatingActionButton {
    id: ElementId,
    icon: SharedString,
    actions: Vec<(SharedString, SharedString)>,
    tone: Tone,
    on_click: Option<Handler>,
    on_select: Option<Rc<dyn Fn(&usize, &mut Window, &mut App)>>,
}

impl FloatingActionButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        FloatingActionButton {
            id: id.into(),
            icon: "plus".into(),
            actions: Vec::new(),
            tone: Tone::Accent,
            on_click: None,
            on_select: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn action(mut self, icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.actions.push((icon.into(), label.into()));
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Used when there are no actions to fan out.
    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }

    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for FloatingActionButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const SIZE: f32 = 52.0;
        let t = cx.theme().clone();
        let open = keyed(sub_id(&self.id, "open"), window, cx, || false);
        let is_open = *open.read(cx);
        let trigger = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let bounds = trigger.read(cx).0;
        let (hovered, over) = hover_state(&self.id, window, cx);
        let (fill, ink) = solid(&t, self.tone);
        let hot = motion::mix(fill, t.fg, 0.14);
        let name = self.icon;
        let has_actions = !self.actions.is_empty();
        let toggle = open.clone();
        let on_click = self.on_click;

        let glyph = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(SIZE))
            .with_spring(
                sub_id(&self.id, "turn"),
                motion::spring(motion::BOUNCY, flag(is_open)),
                move |el, v| el.child(Icon::new(name).size(22.0).color(ink).rotate(v * 0.125)),
            );
        let button = div()
            .id(self.id.clone())
            .size(px(SIZE))
            .rounded_full()
            .shadow(t.shadow_md())
            .cursor_pointer()
            .active(|s| s.opacity(0.85))
            .child(glyph)
            .on_hover(move |v, _, cx| {
                let v = *v;
                update(&hovered, cx, |h| *h = v);
            })
            .on_click(move |_, window, cx| {
                if has_actions {
                    update(&toggle, cx, |o| *o = !*o);
                } else if let Some(f) = &on_click {
                    f(window, cx);
                }
            })
            .with_spring(
                sub_id(&self.id, "fill"),
                motion::spring(motion::SNAPPY, flag(over)),
                move |el, v| el.bg(motion::mix(fill, hot, v)),
            );

        let phase = presence(
            sub_id(&self.id, "presence"),
            is_open,
            Duration::from_millis(motion::BASE),
            window,
            cx,
        );
        let fan = phase.map(|phase| {
            let count = self.actions.len();
            let mut list = div()
                .id(sub_id(&self.id, "fan"))
                .flex()
                .flex_col()
                .items_end()
                .gap(px(10.0))
                .pr(px(6.0))
                .text_color(t.fg)
                .text_size(px(12.0));
            for (ix, (icon, label)) in self.actions.into_iter().enumerate() {
                let open = open.clone();
                let select = self.on_select.clone();
                let wash = t.surface_raised;
                let row = div()
                    .id(sub_id(&self.id, ix))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .cursor_pointer()
                    .child(
                        div()
                            .px(px(8.0))
                            .py(px(4.0))
                            .rounded(px(6.0))
                            .bg(t.surface)
                            .border_1()
                            .border_color(t.border)
                            .shadow(t.shadow_sm())
                            .child(label),
                    )
                    .child(
                        div()
                            .id(sub_id(&self.id, format!("dot-{ix}")))
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(40.0))
                            .rounded_full()
                            .bg(t.surface)
                            .border_1()
                            .border_color(t.border)
                            .shadow(t.shadow_md())
                            .hover(move |s| s.bg(wash))
                            .child(Icon::new(icon).size(17.0)),
                    )
                    .on_click(move |_, window, cx| {
                        update(&open, cx, |o| *o = false);
                        if let Some(select) = &select {
                            select(&ix, window, cx);
                        }
                    });
                // The item nearest the button leads.
                let order = count - 1 - ix;
                list = list.child(div().relative().child(row).with_animation(
                    sub_id(&self.id, format!("item-{ix}-{}", phase.key())),
                    motion::linear(motion::BASE),
                    move |el, p| {
                        let v = match phase {
                            Phase::Entering => motion::stagger(p, order, count),
                            Phase::Exiting => 1.0 - p,
                        };
                        el.opacity(v).top(px(14.0 * (1.0 - v)))
                    },
                ));
            }
            let close = open.clone();
            let list = list.on_mouse_down_out(move |event, _, cx| {
                if !bounds.contains(&event.position) {
                    update(&close, cx, |o| *o = false);
                }
            });
            floating(bounds, Anchor::BottomRight, Anchor::TopRight, -12.0, list)
        });

        div()
            .relative()
            .flex_none()
            .size(px(SIZE))
            .child(probe(&trigger))
            .child(button)
            .children(fan)
    }
}

// ---------------------------------------------------------------- CopyButton

#[derive(Default)]
struct Flash {
    on: bool,
    generation: u64,
}

/// Turn `state.on` off again after `ms`, unless it was flashed again meanwhile.
fn flash(state: &Entity<Flash>, ms: u64, window: &mut Window, cx: &mut App) {
    let generation = state.update(cx, |s, cx| {
        s.on = true;
        s.generation += 1;
        cx.notify();
        s.generation
    });
    let weak = state.downgrade();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(Duration::from_millis(ms)).await;
            cx.update(|_, cx| {
                weak.update(cx, |s, cx| {
                    if s.generation == generation {
                        s.on = false;
                        cx.notify();
                    }
                })
                .ok();
            })
            .ok();
        })
        .detach();
}

/// Copies its text and answers with a tick for a moment.
#[derive(IntoElement)]
pub struct CopyButton {
    id: ElementId,
    text: SharedString,
    label: Option<SharedString>,
}

impl CopyButton {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        CopyButton {
            id: id.into(),
            text: text.into(),
            label: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for CopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let state = keyed(sub_id(&self.id, "copied"), window, cx, Flash::default);
        let copied = state.read(cx).on;
        let ink = if copied { t.success } else { t.fg_muted };
        let text = self.text;
        let name = if copied { "check" } else { "copy" };
        // A new id on each change replays the pop.
        let glyph = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(18.0))
            .with_animation(
                sub_id(&self.id, name),
                Animation::new(Duration::from_millis(motion::BASE)).with_easing(motion::ease_out_back),
                move |el, v| el.child(Icon::new(name).size((15.0 * (0.4 + 0.6 * v)).max(1.0)).color(ink)),
            );
        let wash = t.surface_raised;
        let labelled = self.label.is_some();
        div()
            .id(self.id.clone())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .h(px(30.0))
            .map(|d| if labelled { d.px(px(10.0)) } else { d.w(px(30.0)) })
            .rounded(px(t.radius - 2.0))
            .border_1()
            .border_color(t.border)
            .text_size(px(12.0))
            .text_color(ink)
            .cursor_pointer()
            .hover(move |s| s.bg(wash))
            .active(|s| s.opacity(0.7))
            .child(glyph)
            .when_some(self.label, |d, label| {
                d.child(if copied { "Copied".into() } else { label })
            })
            .on_click(move |_, window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                flash(&state, 1500, window, cx);
            })
    }
}

// -------------------------------------------------------------- RippleButton

const RIPPLE: Duration = Duration::from_millis(650);

/// A wave spreads from where the mouse went down.
#[derive(IntoElement)]
pub struct RippleButton {
    id: ElementId,
    label: SharedString,
    tone: Tone,
    size: Size,
    pill: bool,
    on_click: Option<Handler>,
}

impl RippleButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        RippleButton {
            id: id.into(),
            label: label.into(),
            tone: Tone::Accent,
            size: Size::Md,
            pill: false,
            on_click: None,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn pill(mut self) -> Self {
        self.pill = true;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for RippleButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let waves = keyed(sub_id(&self.id, "waves"), window, cx, || {
            Vec::<(Point<Pixels>, Instant)>::new()
        });
        let live: Vec<_> = waves
            .read(cx)
            .iter()
            .filter(|(_, start)| start.elapsed() < RIPPLE)
            .copied()
            .collect();
        if !live.is_empty() {
            window.request_animation_frame();
        }
        let trigger = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let bounds = trigger.read(cx).0;
        let (height, pad, text) = self.size.metrics();
        let radius = if self.pill { height / 2.0 } else { t.radius - 2.0 };
        let (fill, ink) = solid(&t, self.tone);
        let paint = canvas(
            |_, _, _| {},
            move |area, _, window, _| {
                let w = f32::from(area.size.width);
                let h = f32::from(area.size.height);
                for (at, start) in &live {
                    let p = (start.elapsed().as_secs_f32() / RIPPLE.as_secs_f32()).min(1.0);
                    let ox = f32::from(at.x).clamp(1.0, (w - 1.0).max(1.0));
                    let oy = f32::from(at.y).clamp(1.0, (h - 1.0).max(1.0));
                    let reach = motion::ease_out_cubic(p) * (w * w + h * h).sqrt();
                    let points: Vec<_> = (0..64)
                        .map(|i| {
                            let a = i as f32 / 64.0 * std::f32::consts::TAU;
                            let (sin, cos) = a.sin_cos();
                            // Shorten the ray until it stays inside the button.
                            let fits = |r: f32| inside_pill(ox + cos * r, oy + sin * r, w, h, radius);
                            let mut r = reach;
                            if !fits(r) {
                                let (mut low, mut high) = (0.0, reach);
                                for _ in 0..12 {
                                    let mid = (low + high) / 2.0;
                                    if fits(mid) {
                                        low = mid;
                                    } else {
                                        high = mid;
                                    }
                                }
                                r = low;
                            }
                            point(area.origin.x + px(ox + cos * r), area.origin.y + px(oy + sin * r))
                        })
                        .collect();
                    paint_polygon(window, &points, hsla(0.0, 0.0, 1.0, 0.35 * (1.0 - p)));
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let on_click = self.on_click;
        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(px(height))
            .px(px(pad))
            .rounded(px(radius))
            .bg(fill)
            .text_color(ink)
            .text_size(px(text))
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .child(probe(&trigger))
            .child(paint)
            .child(self.label)
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                let at = point(
                    event.position.x - bounds.origin.x,
                    event.position.y - bounds.origin.y,
                );
                update(&waves, cx, |w| {
                    w.retain(|(_, start)| start.elapsed() < RIPPLE);
                    w.push((at, Instant::now()));
                });
            })
            .when_some(on_click, |d, f| d.on_click(move |_, window, cx| f(window, cx)))
    }
}

// ------------------------------------------------------------- ShimmerButton

const SHIMMER: f32 = 2.4;

/// A band of light sweeps across again and again.
#[derive(IntoElement)]
pub struct ShimmerButton {
    id: ElementId,
    label: SharedString,
    icon: Option<SharedString>,
    tone: Tone,
    size: Size,
    on_click: Option<Handler>,
}

impl ShimmerButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        ShimmerButton {
            id: id.into(),
            label: label.into(),
            icon: None,
            tone: Tone::Accent,
            size: Size::Lg,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for ShimmerButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let epoch = keyed(sub_id(&self.id, "epoch"), window, cx, Instant::now);
        let phase = (epoch.read(cx).elapsed().as_secs_f32() / SHIMMER).fract();
        let still = cx.reduce_motion();
        if !still {
            window.request_animation_frame();
        }
        let (height, pad, text) = self.size.metrics();
        let radius = height / 2.0;
        let (fill, ink) = solid(&t, self.tone);
        let paint = canvas(
            |_, _, _| {},
            move |area, _, window, _| {
                if still {
                    return;
                }
                let w = f32::from(area.size.width);
                let h = f32::from(area.size.height);
                let band = 60.0;
                // Sweep in the first part of the cycle, then rest.
                let centre = -band / 2.0 + (phase / 0.6) * (w + band);
                let mut x = (centre - band / 2.0).max(0.0);
                while x < (centre + band / 2.0).min(w) {
                    let near = 1.0 - ((x + 1.0 - centre).abs() / (band / 2.0)).min(1.0);
                    let inset = pill_inset(x + 1.0, w, radius.min(h / 2.0));
                    window.paint_quad(gpui::fill(
                        Bounds::new(
                            point(area.origin.x + px(x), area.origin.y + px(inset)),
                            size(px(2.0), px(h - inset * 2.0)),
                        ),
                        hsla(0.0, 0.0, 1.0, 0.4 * near * near),
                    ));
                    x += 2.0;
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let on_click = self.on_click;
        let hot = motion::mix(fill, t.fg, 0.1);
        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .h(px(height))
            .px(px(pad + 6.0))
            .rounded_full()
            .bg(fill)
            .hover(move |s| s.bg(hot))
            .active(|s| s.opacity(0.85))
            .shadow(t.shadow_md())
            .text_color(ink)
            .text_size(px(text))
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .child(paint)
            .when_some(self.icon, |d, name| {
                d.child(Icon::new(name).size(text + 2.0).color(ink))
            })
            .child(self.label)
            .when_some(on_click, |d, f| d.on_click(move |_, window, cx| f(window, cx)))
    }
}

// ---------------------------------------------------------------- GlowButton

/// A halo that breathes, and burns brighter under the mouse.
#[derive(IntoElement)]
pub struct GlowButton {
    id: ElementId,
    label: SharedString,
    icon: Option<SharedString>,
    tone: Tone,
    size: Size,
    on_click: Option<Handler>,
}

impl GlowButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        GlowButton {
            id: id.into(),
            label: label.into(),
            icon: None,
            tone: Tone::Accent,
            size: Size::Lg,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for GlowButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (hovered, over) = hover_state(&self.id, window, cx);
        let (height, pad, text) = self.size.metrics();
        let (fill, ink) = solid(&t, self.tone);
        let on_click = self.on_click;
        let theme = t.clone();
        div()
            .id(self.id.clone())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .h(px(height))
            .px(px(pad))
            .rounded(px(t.radius))
            .bg(fill)
            .text_color(ink)
            .text_size(px(text))
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .active(|s| s.opacity(0.85))
            .when_some(self.icon, |d, name| {
                d.child(Icon::new(name).size(text + 2.0).color(ink))
            })
            .child(self.label)
            .on_hover(move |v, _, cx| {
                let v = *v;
                update(&hovered, cx, |h| *h = v);
            })
            .when_some(on_click, |d, f| d.on_click(move |_, window, cx| f(window, cx)))
            .with_animation(
                sub_id(&self.id, "breathe"),
                motion::looping(2400),
                move |el, p| {
                    let breath = 0.5 - 0.5 * (p * std::f32::consts::TAU).cos();
                    let strength = if over { 1.0 } else { 0.25 + 0.55 * breath };
                    el.shadow(theme.glow(fill, strength))
                },
            )
    }
}

// ------------------------------------------------------- HoldToConfirmButton

#[derive(Default)]
struct Hold {
    since: Option<Instant>,
    let_go: Option<(Instant, f32)>,
    done: bool,
    generation: u64,
}

/// Fire only after the button has been held down long enough.
#[derive(IntoElement)]
pub struct HoldToConfirmButton {
    id: ElementId,
    label: SharedString,
    done_label: SharedString,
    icon: SharedString,
    tone: Tone,
    size: Size,
    duration: Duration,
    on_confirm: Option<Handler>,
}

impl HoldToConfirmButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        HoldToConfirmButton {
            id: id.into(),
            label: label.into(),
            done_label: "Done".into(),
            icon: "trash".into(),
            tone: Tone::Danger,
            size: Size::Lg,
            duration: Duration::from_millis(1200),
            on_confirm: None,
        }
    }

    pub fn done_label(mut self, label: impl Into<SharedString>) -> Self {
        self.done_label = label.into();
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    pub fn on_confirm(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(f));
        self
    }
}

fn release(hold: &Entity<Hold>, duration: Duration, cx: &mut App) {
    if hold.read(cx).since.is_none() {
        return;
    }
    update(hold, cx, |h| {
        if let Some(since) = h.since.take() {
            let reached = (since.elapsed().as_secs_f32() / duration.as_secs_f32()).min(1.0);
            h.let_go = Some((Instant::now(), reached));
            h.generation += 1;
        }
    });
}

impl RenderOnce for HoldToConfirmButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const BACK: f32 = 0.25;
        let t = cx.theme().clone();
        let hold = keyed(sub_id(&self.id, "hold"), window, cx, Hold::default);
        let duration = self.duration;
        let (progress, moving, done) = {
            let h = hold.read(cx);
            if h.done {
                (1.0, false, true)
            } else if let Some(since) = h.since {
                let p = since.elapsed().as_secs_f32() / duration.as_secs_f32();
                (p.min(1.0), true, false)
            } else if let Some((at, from)) = h.let_go {
                let p = at.elapsed().as_secs_f32() / BACK;
                (from * (1.0 - motion::ease_out_cubic(p)), p < 1.0, false)
            } else {
                (0.0, false, false)
            }
        };
        if moving {
            window.request_animation_frame();
        }
        let (height, pad, text) = self.size.metrics();
        let radius = t.radius;
        let tone = t.tone(self.tone);
        let ink = if progress > 0.5 { t.accent_fg } else { tone };
        let wash = t.soft(self.tone);
        let paint = canvas(
            |_, _, _| {},
            move |area, _, window, _| {
                let until = f32::from(area.size.width) * progress;
                paint_progress(window, area, radius, until, tone);
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let on_confirm = self.on_confirm;
        let press = hold.clone();
        let up = hold.clone();
        let up_out = hold.clone();
        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(px(height))
            .min_w(px(170.0))
            .px(px(pad))
            .rounded(px(radius))
            .bg(wash)
            .text_color(ink)
            .text_size(px(text))
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .child(paint)
            .child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        Icon::new(if done { "check".into() } else { self.icon })
                            .size(text + 2.0)
                            .color(ink),
                    )
                    .child(if done { self.done_label } else { self.label }),
            )
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if press.read(cx).done {
                    return;
                }
                let generation = press.update(cx, |h, cx| {
                    h.since = Some(Instant::now());
                    h.let_go = None;
                    h.generation += 1;
                    cx.notify();
                    h.generation
                });
                let state = press.clone();
                let confirm = on_confirm.clone();
                window
                    .spawn(cx, async move |cx| {
                        cx.background_executor().timer(duration).await;
                        let held = cx
                            .update(|window, cx| {
                                if state.read(cx).generation != generation {
                                    return false;
                                }
                                update(&state, cx, |h| {
                                    h.since = None;
                                    h.done = true;
                                });
                                if let Some(confirm) = &confirm {
                                    confirm(window, cx);
                                }
                                true
                            })
                            .unwrap_or(false);
                        if !held {
                            return;
                        }
                        cx.background_executor().timer(Duration::from_millis(1400)).await;
                        cx.update(|_, cx| {
                            update(&state, cx, |h| {
                                h.done = false;
                                h.let_go = None;
                            });
                        })
                        .ok();
                    })
                    .detach();
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| release(&up, duration, cx))
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| release(&up_out, duration, cx))
    }
}

// ------------------------------------------------------------ SlideToConfirm

#[derive(Clone)]
struct KnobDrag(ElementId);

impl Render for KnobDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

#[derive(Default)]
struct Slide {
    at: f32,
    dragging: bool,
    done: bool,
}

/// Drag the knob to the far end to confirm.
#[derive(IntoElement)]
pub struct SlideToConfirm {
    id: ElementId,
    label: SharedString,
    done_label: SharedString,
    tone: Tone,
    width: f32,
    on_confirm: Option<Handler>,
}

impl SlideToConfirm {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        SlideToConfirm {
            id: id.into(),
            label: label.into(),
            done_label: "Confirmed".into(),
            tone: Tone::Accent,
            width: 280.0,
            on_confirm: None,
        }
    }

    pub fn done_label(mut self, label: impl Into<SharedString>) -> Self {
        self.done_label = label.into();
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn on_confirm(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for SlideToConfirm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const HEIGHT: f32 = 48.0;
        const KNOB: f32 = 40.0;
        const PAD: f32 = 4.0;
        let t = cx.theme().clone();
        let state = keyed(sub_id(&self.id, "slide"), window, cx, Slide::default);

        // The drag ended since the last frame: confirm or fall back.
        if state.read(cx).dragging && !cx.has_active_drag() {
            let reached = state.read(cx).at >= 0.95;
            state.update(cx, |s, _| {
                s.dragging = false;
                s.done = reached;
                s.at = if reached { 1.0 } else { 0.0 };
            });
            if reached {
                if let Some(confirm) = self.on_confirm.clone() {
                    window.defer(cx, move |window, cx| confirm(window, cx));
                }
                let weak = state.downgrade();
                window
                    .spawn(cx, async move |cx| {
                        cx.background_executor().timer(Duration::from_millis(1800)).await;
                        cx.update(|_, cx| {
                            weak.update(cx, |s, cx| {
                                *s = Slide::default();
                                cx.notify();
                            })
                            .ok();
                        })
                        .ok();
                    })
                    .detach();
            }
        }

        let (at, done) = {
            let s = state.read(cx);
            (s.at, s.done)
        };
        let travel = (self.width - KNOB - PAD * 2.0).max(1.0);
        let (fill, ink) = solid(&t, self.tone);
        let wash = t.soft(self.tone);
        let marker = KnobDrag(self.id.clone());
        let id = self.id.clone();
        let knob_id = sub_id(&self.id, "knob");
        let label = if done { self.done_label } else { self.label };
        let text_ink = if done { ink } else { t.fg_muted };
        let shadow = t.shadow_md();
        let move_state = state.clone();

        let knob = div().absolute().top_0().left_0().size_full().with_spring(
            sub_id(&self.id, "spring"),
            motion::spring(motion::SNAPPY, at),
            move |el, v| {
                let v = v.clamp(0.0, 1.0);
                el.child(
                    div()
                        .absolute()
                        .top(px(PAD))
                        .left(px(PAD))
                        .h(px(KNOB))
                        .w(px(KNOB + travel * v))
                        .rounded_full()
                        .bg(fill.opacity(if done { 1.0 } else { 0.35 * v })),
                )
                .child(
                    div()
                        .id(knob_id)
                        .absolute()
                        .top(px(PAD))
                        .left(px(PAD + travel * v))
                        .size(px(KNOB))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(fill)
                        .shadow(shadow)
                        .cursor_grab()
                        .child(
                            Icon::new(if done { "check" } else { "arrow-right" })
                                .size(18.0)
                                .color(ink),
                        )
                        .when(!done, |d| d.on_drag(marker, |m, _, _, cx| cx.new(|_| m.clone()))),
                )
            },
        );

        div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .w(px(self.width))
            .h(px(HEIGHT))
            .rounded_full()
            .bg(wash)
            .child(knob)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(13.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(text_ink)
                    .opacity(if done { 1.0 } else { 1.0 - at * 0.8 })
                    .child(label),
            )
            .on_drag_move::<KnobDrag>(move |e, _, cx| {
                if e.drag(cx).0 != id {
                    return;
                }
                let x = f32::from(e.event.position.x - e.bounds.origin.x);
                let at = ((x - PAD - KNOB / 2.0) / travel).clamp(0.0, 1.0);
                update(&move_state, cx, |s| {
                    s.at = at;
                    s.dragging = true;
                });
            })
    }
}

// ------------------------------------------------------------ StatefulButton

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ButtonStatus {
    #[default]
    Idle,
    Loading,
    Done,
}

/// One button for idle, working and finished; the content rolls between them.
#[derive(IntoElement)]
pub struct StatefulButton {
    id: ElementId,
    status: ButtonStatus,
    labels: [SharedString; 3],
    icon: SharedString,
    width: f32,
    on_click: Option<Handler>,
}

impl StatefulButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        StatefulButton {
            id: id.into(),
            status: ButtonStatus::Idle,
            labels: [label.into(), "Working".into(), "Done".into()],
            icon: "send".into(),
            width: 150.0,
            on_click: None,
        }
    }

    pub fn status(mut self, status: ButtonStatus) -> Self {
        self.status = status;
        self
    }

    pub fn loading_label(mut self, label: impl Into<SharedString>) -> Self {
        self.labels[1] = label.into();
        self
    }

    pub fn done_label(mut self, label: impl Into<SharedString>) -> Self {
        self.labels[2] = label.into();
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for StatefulButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        const HEIGHT: f32 = 38.0;
        let t = cx.theme().clone();
        let (ix, key) = match self.status {
            ButtonStatus::Idle => (0, "idle"),
            ButtonStatus::Loading => (1, "loading"),
            ButtonStatus::Done => (2, "done"),
        };
        let ink = t.accent_fg;
        let icon = match self.status {
            ButtonStatus::Idle => Icon::new(self.icon),
            ButtonStatus::Loading => Icon::new("loader-circle").spin(),
            ButtonStatus::Done => Icon::new("check"),
        };
        let label = self.labels[ix].clone();
        let idle = self.status == ButtonStatus::Idle;
        let accent = t.accent;
        let success = t.success;
        let content = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .size_full()
            .child(icon.size(15.0).color(ink))
            .child(label)
            .with_animation(
                sub_id(&self.id, key),
                Animation::new(Duration::from_millis(280)).with_easing(motion::ease_out_back),
                |el, v| el.top(px(HEIGHT * (1.0 - v))).opacity(v.clamp(0.0, 1.0)),
            );
        let on_click = self.on_click;
        let face = div()
            .id(self.id.clone())
            .flex_none()
            .w(px(self.width))
            .h(px(HEIGHT))
            .overflow_hidden()
            .rounded(px(t.radius - 2.0))
            .text_color(ink)
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .when(idle, |d| d.cursor_pointer().active(|s| s.opacity(0.8)))
            .child(content)
            .when_some(on_click.filter(|_| idle), |d, f| {
                d.on_click(move |_, window, cx| f(window, cx))
            });
        face.with_spring(
            sub_id(&self.id, "fill"),
            motion::spring(motion::SMOOTH, flag(self.status == ButtonStatus::Done)),
            move |face, v| face.bg(motion::mix(accent, success, v)),
        )
    }
}

// ---------------------------------------------------------------------- Link

/// Text that draws its underline on hover. With `href` it opens the browser.
#[derive(IntoElement)]
pub struct Link {
    id: ElementId,
    label: SharedString,
    href: Option<SharedString>,
    external: bool,
    tone: Tone,
    on_click: Option<Handler>,
}

impl Link {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Link {
            id: id.into(),
            label: label.into(),
            href: None,
            external: false,
            tone: Tone::Accent,
            on_click: None,
        }
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Show the arrow that says it leaves the app.
    pub fn external(mut self) -> Self {
        self.external = true;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Link {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (hovered, over) = hover_state(&self.id, window, cx);
        let ink = t.tone(self.tone);
        let href = self.href;
        let on_click = self.on_click;
        let line = div()
            .absolute()
            .left_0()
            .bottom_0()
            .w_full()
            .h(px(1.0))
            .with_spring(
                sub_id(&self.id, "line"),
                motion::spring(motion::SMOOTH, flag(over)),
                move |el, v| el.child(div().h_full().w(relative(v.clamp(0.0, 1.0))).bg(ink)),
            );
        let external = self.external;
        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(3.0))
            .pb(px(2.0))
            .text_color(ink)
            .cursor_pointer()
            .active(|s| s.opacity(0.7))
            .child(self.label)
            .when(external, |d| {
                d.child(Icon::new("external-link").size(12.0).color(ink))
            })
            .child(line)
            .on_hover(move |v, _, cx| {
                let v = *v;
                update(&hovered, cx, |h| *h = v);
            })
            .on_click(move |_, window, cx| {
                if let Some(href) = &href {
                    cx.open_url(href);
                }
                if let Some(f) = &on_click {
                    f(window, cx);
                }
            })
    }
}
