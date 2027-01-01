//! Switches, checks, radios, sliders, ratings, steppers and chips.

use std::{rc::Rc, time::Duration};

use gpui::{
    AnimationExt as _, Empty, KeyDownEvent, PathBuilder, Render, SpringConfig, Stateful, prelude::*, quad,
};

use crate::components::button::Size;
use crate::overlay::{probe, trigger_bounds};
use crate::prelude::*;
use crate::state::{keyed, sub_id, update};

/// What a slider drag carries, so other sliders can ignore it.
#[derive(Clone)]
struct Grab(ElementId);

impl Render for Grab {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

/// Make a control a tab stop with a ring that shows when the keyboard moved there.
/// Enter and space then work like a click.
pub(crate) fn tabbable<E: InteractiveElement>(element: E, t: &Theme) -> E {
    let ring = t.focus_ring();
    element
        .tab_index(0)
        .focus_visible(move |s| s.shadow(ring.into_iter().collect()))
}

/// A label with an optional line of small text under it.
fn caption_of(
    t: &Theme,
    label: Option<SharedString>,
    description: Option<SharedString>,
) -> Option<gpui::Div> {
    (label.is_some() || description.is_some()).then(|| {
        div()
            .flex()
            .flex_col()
            .when_some(label, |d, label| d.child(label))
            .when_some(description, |d, text| {
                d.child(div().text_size(px(11.0)).text_color(t.fg_muted).child(text))
            })
    })
}

/// The mark and its text in either order, as one row.
fn marked(
    row: Stateful<gpui::Div>,
    mark: impl IntoElement,
    text: Option<gpui::Div>,
    left: bool,
) -> Stateful<gpui::Div> {
    if left {
        row.children(text).child(mark)
    } else {
        row.child(mark).children(text)
    }
}

fn flag(on: bool) -> f32 {
    if on { 1.0 } else { 0.0 }
}

fn hover_state(id: &ElementId, window: &mut Window, cx: &mut App) -> (Entity<bool>, bool) {
    let state = keyed(sub_id(id, "hover"), window, cx, || false);
    let value = *state.read(cx);
    (state, value)
}

fn solid(t: &Theme, tone: Tone) -> (Hsla, Hsla) {
    match tone {
        Tone::Neutral => (t.fg, t.bg),
        other => (t.tone(other), t.accent_fg),
    }
}

// -------------------------------------------------------------------- Switch

/// On and off; the knob stretches while it travels.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    label: Option<SharedString>,
    size: Size,
    tone: Tone,
    disabled: bool,
    description: Option<SharedString>,
    label_left: bool,
    on_change: Option<Rc<dyn Fn(&bool, &mut Window, &mut App)>>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Switch {
            id: id.into(),
            checked: false,
            label: None,
            size: Size::Md,
            tone: Tone::Accent,
            disabled: false,
            description: None,
            label_left: false,
            on_change: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Small text under the label.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// The label comes before the switch.
    pub fn label_left(mut self) -> Self {
        self.label_left = true;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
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

impl RenderOnce for Switch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (width, height) = match self.size {
            Size::Sm => (32.0, 18.0),
            Size::Md => (42.0, 24.0),
            Size::Lg => (54.0, 30.0),
        };
        let knob = height - 6.0;
        let checked = self.checked;
        let (fill, _) = solid(&t, self.tone);
        let off = t.border_strong;
        let white = if self.tone == Tone::Neutral && checked {
            t.bg
        } else {
            t.accent_fg
        };
        let shadow = t.shadow_sm();
        let track = div()
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .with_spring(
                sub_id(&self.id, "knob"),
                motion::spring(motion::SNAPPY, flag(checked)),
                move |el, v| {
                    let at = v.clamp(0.0, 1.0);
                    let stretch = (at * std::f32::consts::PI).sin() * knob * 0.35;
                    let travel = width - knob - 6.0;
                    el.child(div().size_full().rounded_full().bg(motion::mix(off, fill, at)))
                        .child(
                            div()
                                .absolute()
                                .top(px(3.0))
                                .left(px(3.0 + at * (travel - stretch)))
                                .w(px(knob + stretch))
                                .h(px(knob))
                                .rounded_full()
                                .bg(white)
                                .shadow(shadow),
                        )
                },
            );
        let row = div()
            .id(self.id.clone())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.0))
            .rounded(px(6.0))
            .when(self.disabled, |d| d.opacity(0.45))
            .when(!self.disabled, |d| tabbable(d, &t).cursor_pointer());
        let text = caption_of(&t, self.label, self.description);
        marked(row, track, text, self.label_left)
            .when_some(self.on_change.filter(|_| !self.disabled), |d, f| {
                d.on_click(move |_, window, cx| f(&!checked, window, cx))
            })
    }
}

/// A switch with an icon in the knob, sun and moon unless told otherwise.
#[derive(IntoElement)]
pub struct IconSwitch {
    id: ElementId,
    checked: bool,
    off_icon: SharedString,
    on_icon: SharedString,
    on_change: Option<Rc<dyn Fn(&bool, &mut Window, &mut App)>>,
}

impl IconSwitch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        IconSwitch {
            id: id.into(),
            checked: false,
            off_icon: "sun".into(),
            on_icon: "moon".into(),
            on_change: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn icons(mut self, off: impl Into<SharedString>, on: impl Into<SharedString>) -> Self {
        self.off_icon = off.into();
        self.on_icon = on.into();
        self
    }

    pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for IconSwitch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        const WIDTH: f32 = 60.0;
        const HEIGHT: f32 = 30.0;
        const KNOB: f32 = 24.0;
        let t = cx.theme().clone();
        let checked = self.checked;
        let (off_icon, on_icon) = (self.off_icon, self.on_icon);
        let track_off = t.surface_raised;
        let track_on = t.soft(Tone::Accent);
        let knob_off = t.warning;
        let knob_on = t.accent;
        let ink = t.accent_fg;
        let line = t.border;
        let body = div()
            .relative()
            .flex_none()
            .w(px(WIDTH))
            .h(px(HEIGHT))
            .with_spring(
                sub_id(&self.id, "knob"),
                motion::spring(motion::SMOOTH, flag(checked)),
                move |el, v| {
                    let at = v.clamp(0.0, 1.0);
                    // The old icon turns away and shrinks, the new one turns in.
                    let (name, shown) = if at < 0.5 {
                        (off_icon, 1.0 - at * 2.0)
                    } else {
                        (on_icon, at * 2.0 - 1.0)
                    };
                    el.child(
                        div()
                            .size_full()
                            .rounded_full()
                            .border_1()
                            .border_color(line)
                            .bg(motion::mix(track_off, track_on, at)),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(3.0))
                            .left(px(3.0 + at * (WIDTH - KNOB - 6.0)))
                            .size(px(KNOB))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(motion::mix(knob_off, knob_on, at))
                            .child(
                                Icon::new(name)
                                    .size((14.0 * shown).max(1.0))
                                    .color(ink)
                                    .rotate((1.0 - shown) * 0.5),
                            ),
                    )
                },
            );
        div()
            .id(self.id.clone())
            .flex_none()
            .cursor_pointer()
            .child(body)
            .when_some(self.on_change, |d, f| {
                d.on_click(move |_, window, cx| f(&!checked, window, cx))
            })
    }
}

// ------------------------------------------------------------------ Checkbox

/// The box of a checkbox, its tick drawn stroke by stroke.
fn check_box(id: &ElementId, checked: bool, mixed: bool, t: &Theme) -> impl IntoElement + use<> {
    const SIDE: f32 = 18.0;
    let on = checked || mixed;
    let accent = t.accent;
    let ink = t.accent_fg;
    let off_line = t.border_strong;
    let surface = t.surface;
    div().flex_none().size(px(SIDE)).with_spring(
        sub_id(id, "tick"),
        motion::spring(motion::SNAPPY, flag(on)),
        move |el, v| {
            let at = v.clamp(0.0, 1.0);
            let paint = canvas(
                |_, _, _| {},
                move |area, _, window, _| {
                    let spot =
                        |x: f32, y: f32| point(area.origin.x + px(x * SIDE), area.origin.y + px(y * SIDE));
                    let mut path = PathBuilder::stroke(px(2.0));
                    if mixed {
                        path.move_to(spot(0.5 - 0.25 * at, 0.5));
                        path.line_to(spot(0.5 + 0.25 * at, 0.5));
                    } else if at > 0.05 {
                        let (a, b, c) = ((0.24, 0.52), (0.43, 0.70), (0.77, 0.32));
                        path.move_to(spot(a.0, a.1));
                        let first = (at / 0.4).min(1.0);
                        path.line_to(spot(lerp(a.0, b.0, first), lerp(a.1, b.1, first)));
                        if at > 0.4 {
                            let rest = (at - 0.4) / 0.6;
                            path.line_to(spot(lerp(b.0, c.0, rest), lerp(b.1, c.1, rest)));
                        }
                    } else {
                        return;
                    }
                    if let Ok(path) = path.build() {
                        window.paint_path(path, ink);
                    }
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full();
            el.child(
                div()
                    .relative()
                    .size_full()
                    .rounded(px(5.0))
                    .border_2()
                    .border_color(motion::mix(off_line, accent, at))
                    .bg(motion::mix(surface, accent, at)),
            )
            .child(paint)
        },
    )
}

#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: bool,
    indeterminate: bool,
    label: Option<SharedString>,
    description: Option<SharedString>,
    disabled: bool,
    label_left: bool,
    on_change: Option<Rc<dyn Fn(&bool, &mut Window, &mut App)>>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Checkbox {
            id: id.into(),
            checked: false,
            indeterminate: false,
            label: None,
            description: None,
            disabled: false,
            label_left: false,
            on_change: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// The label comes before the box.
    pub fn label_left(mut self) -> Self {
        self.label_left = true;
        self
    }

    /// Some but not all: a dash instead of a tick.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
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

impl RenderOnce for Checkbox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        // A mixed box becomes checked on click.
        let next = self.indeterminate || !self.checked;
        let mark = check_box(&self.id, self.checked, self.indeterminate, &t);
        let row = div()
            .id(self.id.clone())
            .flex()
            .flex_none()
            .items_start()
            .gap(px(9.0))
            .rounded(px(6.0))
            .when(self.disabled, |d| d.opacity(0.45))
            .when(!self.disabled, |d| {
                tabbable(d, &t).cursor_pointer().active(|s| s.opacity(0.75))
            });
        let text = caption_of(&t, self.label, self.description);
        marked(row, mark, text, self.label_left)
            .when_some(self.on_change.filter(|_| !self.disabled), |d, f| {
                d.on_click(move |_, window, cx| f(&next, window, cx))
            })
    }
}

/// One line of a checkbox or radio group.
struct Choice {
    label: SharedString,
    description: Option<SharedString>,
    disabled: bool,
}

impl Choice {
    fn new(label: impl Into<SharedString>) -> Self {
        Choice {
            label: label.into(),
            description: None,
            disabled: false,
        }
    }
}

/// A list of checkboxes, with an optional "select all" on top.
#[derive(IntoElement)]
pub struct CheckboxGroup {
    id: ElementId,
    options: Vec<Choice>,
    disabled: bool,
    label_left: bool,
    selected: Vec<usize>,
    select_all: Option<SharedString>,
    on_change: Option<Rc<dyn Fn(&Vec<usize>, &mut Window, &mut App)>>,
}

impl CheckboxGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        CheckboxGroup {
            id: id.into(),
            disabled: false,
            label_left: false,
            options: Vec::new(),
            selected: Vec::new(),
            select_all: None,
            on_change: None,
        }
    }

    pub fn option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push(Choice::new(label));
        self
    }

    /// An option with a line of small text under it.
    pub fn option_with(
        mut self,
        label: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        let mut choice = Choice::new(label);
        choice.description = Some(description.into());
        self.options.push(choice);
        self
    }

    /// An option that cannot be changed; "select all" leaves it as it is.
    pub fn disabled_option(mut self, label: impl Into<SharedString>) -> Self {
        let mut choice = Choice::new(label);
        choice.disabled = true;
        self.options.push(choice);
        self
    }

    /// Greys out the whole group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Labels come before the boxes.
    pub fn label_left(mut self) -> Self {
        self.label_left = true;
        self
    }

    pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self {
        self.selected = selected.into_iter().collect();
        self
    }

    pub fn select_all(mut self, label: impl Into<SharedString>) -> Self {
        self.select_all = Some(label.into());
        self
    }

    pub fn on_change(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for CheckboxGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let free: Vec<usize> = (0..self.options.len())
            .filter(|i| !self.options[*i].disabled)
            .collect();
        let picked = free.iter().filter(|i| self.selected.contains(i)).count();
        let count = free.len();
        let nested = self.select_all.is_some();
        let (disabled, left) = (self.disabled, self.label_left);
        let mut list = div().flex().flex_col().gap(px(10.0));
        if let Some(label) = self.select_all {
            let change = self.on_change.clone();
            // What is locked stays as the app set it.
            let locked: Vec<usize> = self
                .selected
                .iter()
                .copied()
                .filter(|i| !free.contains(i))
                .collect();
            let mut all = Checkbox::new(sub_id(&self.id, "all"))
                .label(label)
                .disabled(disabled)
                .checked(picked == count && count > 0)
                .indeterminate(picked > 0 && picked < count)
                .on_change(move |on, window, cx| {
                    let mut next = locked.clone();
                    if *on {
                        next.extend(&free);
                        next.sort_unstable();
                    }
                    if let Some(f) = &change {
                        f(&next, window, cx);
                    }
                });
            all.label_left = left;
            list = list.child(all);
        }
        for (ix, option) in self.options.into_iter().enumerate() {
            let change = self.on_change.clone();
            let selected = self.selected.clone();
            let mut item = Checkbox::new(sub_id(&self.id, ix))
                .label(option.label)
                .disabled(disabled || option.disabled)
                .checked(self.selected.contains(&ix))
                .on_change(move |on, window, cx| {
                    let mut next = selected.clone();
                    next.retain(|s| *s != ix);
                    if *on {
                        next.push(ix);
                        next.sort_unstable();
                    }
                    if let Some(f) = &change {
                        f(&next, window, cx);
                    }
                });
            item.description = option.description;
            item.label_left = left;
            list = list.child(div().when(nested, |d| d.pl(px(26.0))).child(item));
        }
        list
    }
}

// -------------------------------------------------------------------- Radios

/// The ring and dot of a radio.
fn radio_mark(id: &ElementId, on: bool, t: &Theme) -> impl IntoElement + use<> {
    let accent = t.accent;
    let off = t.border_strong;
    div().flex_none().size(px(18.0)).with_spring(
        sub_id(id, "dot"),
        motion::spring(motion::BOUNCY, flag(on)),
        move |el, v| {
            let dot = (9.0 * v).max(0.0);
            el.child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .border_2()
                    .border_color(motion::mix(off, accent, v))
                    .child(div().size(px(dot)).rounded_full().bg(accent)),
            )
        },
    )
}

#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    options: Vec<Choice>,
    selected: Option<usize>,
    horizontal: bool,
    disabled: bool,
    label_left: bool,
    on_change: Option<Rc<dyn Fn(&usize, &mut Window, &mut App)>>,
}

impl RadioGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        RadioGroup {
            id: id.into(),
            options: Vec::new(),
            selected: None,
            horizontal: false,
            disabled: false,
            label_left: false,
            on_change: None,
        }
    }

    pub fn option(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push(Choice::new(label));
        self
    }

    /// An option with a line of small text under it.
    pub fn option_with(
        mut self,
        label: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        let mut choice = Choice::new(label);
        choice.description = Some(description.into());
        self.options.push(choice);
        self
    }

    /// An option that cannot be picked.
    pub fn disabled_option(mut self, label: impl Into<SharedString>) -> Self {
        let mut choice = Choice::new(label);
        choice.disabled = true;
        self.options.push(choice);
        self
    }

    /// Greys out the whole group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Labels come before the dots.
    pub fn label_left(mut self) -> Self {
        self.label_left = true;
        self
    }

    pub fn selected(mut self, ix: usize) -> Self {
        self.selected = Some(ix);
        self
    }

    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let mut list = div().flex().gap(px(10.0));
        list = if self.horizontal {
            list.flex_wrap().gap(px(18.0))
        } else {
            list.flex_col()
        };
        let free: Rc<Vec<bool>> = Rc::new(
            self.options
                .iter()
                .map(|o| !self.disabled && !o.disabled)
                .collect(),
        );
        // Tab enters the group at the chosen dot; arrows move from there.
        let stop = self
            .selected
            .filter(|&i| free.get(i) == Some(&true))
            .or_else(|| free.iter().position(|f| *f));
        let handles: Rc<Vec<FocusHandle>> = Rc::new(
            (0..self.options.len())
                .map(|ix| {
                    window
                        .use_keyed_state(sub_id(&self.id, format!("focus-{ix}")), cx, |_, cx| {
                            cx.focus_handle()
                        })
                        .read(cx)
                        .clone()
                        .tab_index(0)
                        .tab_stop(stop == Some(ix))
                })
                .collect(),
        );
        for (ix, option) in self.options.into_iter().enumerate() {
            let id = sub_id(&self.id, ix);
            let mark = radio_mark(&id, self.selected == Some(ix), &t);
            let change = self.on_change.clone();
            let enabled = free[ix];
            let ring = t.focus_ring();
            let text = caption_of(&t, Some(option.label), option.description);
            let row = div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(9.0))
                .rounded(px(6.0))
                .when(!enabled, |d| d.opacity(0.45))
                .when(enabled, |d| {
                    d.cursor_pointer()
                        .active(|s| s.opacity(0.75))
                        .track_focus(&handles[ix])
                        .focus_visible(move |s| s.shadow(ring.into_iter().collect()))
                });
            let row = marked(row, mark, text, self.label_left).when_some(
                change.filter(|_| enabled),
                |d, f| {
                    let (free, handles, key) = (free.clone(), handles.clone(), f.clone());
                    d.on_click(move |_, window, cx| f(&ix, window, cx))
                        .on_key_down(move |e: &KeyDownEvent, window, cx| {
                            let step = match e.keystroke.key.as_str() {
                                "down" | "right" => 1,
                                "up" | "left" => free.len() - 1,
                                _ => return,
                            };
                            cx.stop_propagation();
                            let next = (1..=free.len())
                                .map(|n| (ix + n * step) % free.len())
                                .find(|&i| free[i]);
                            if let Some(next) = next.filter(|&i| i != ix) {
                                window.focus(&handles[next], cx);
                                key(&next, window, cx);
                            }
                        })
                },
            );
            list = list.child(row);
        }
        list
    }
}

struct RadioCard {
    title: SharedString,
    description: SharedString,
    icon: SharedString,
}

/// Radios as cards with an icon, a title and a line of text.
#[derive(IntoElement)]
pub struct RadioCards {
    id: ElementId,
    cards: Vec<RadioCard>,
    selected: Option<usize>,
    card_width: f32,
    on_change: Option<Rc<dyn Fn(&usize, &mut Window, &mut App)>>,
}

impl RadioCards {
    pub fn new(id: impl Into<ElementId>) -> Self {
        RadioCards {
            id: id.into(),
            cards: Vec::new(),
            selected: None,
            card_width: 190.0,
            on_change: None,
        }
    }

    pub fn card(
        mut self,
        icon: impl Into<SharedString>,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
    ) -> Self {
        self.cards.push(RadioCard {
            title: title.into(),
            description: description.into(),
            icon: icon.into(),
        });
        self
    }

    pub fn selected(mut self, ix: usize) -> Self {
        self.selected = Some(ix);
        self
    }

    pub fn card_width(mut self, width: f32) -> Self {
        self.card_width = width;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for RadioCards {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let mut row = div().flex().flex_wrap().gap(px(12.0));
        for (ix, card) in self.cards.into_iter().enumerate() {
            let id = sub_id(&self.id, ix);
            let on = self.selected == Some(ix);
            let (hovered, over) = hover_state(&id, window, cx);
            let mark = radio_mark(&id, on, &t);
            let change = self.on_change.clone();
            let rest = if over { t.border_strong } else { t.border };
            let accent = t.accent;
            let surface = t.surface;
            let lit = motion::mix(t.surface, t.accent, 0.1);
            let shadow = t.glow(t.accent, 0.6);
            let face = div()
                .id(id.clone())
                .relative()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .w(px(self.card_width))
                .p(px(14.0))
                .rounded(px(t.radius))
                .border_1()
                .cursor_pointer()
                .active(|s| s.opacity(0.85))
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .items_center()
                        .child(
                            Icon::new(card.icon)
                                .size(20.0)
                                .color(if on { t.accent } else { t.fg_muted }),
                        )
                        .child(mark),
                )
                .child(div().font_weight(FontWeight::SEMIBOLD).child(card.title))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(t.fg_muted)
                        .child(card.description),
                )
                .on_hover(move |v, _, cx| {
                    let v = *v;
                    update(&hovered, cx, |h| *h = v);
                })
                .when_some(change, |d, f| d.on_click(move |_, window, cx| f(&ix, window, cx)));
            row = row.child(face.with_spring(
                sub_id(&id, "card"),
                motion::spring(motion::SMOOTH, flag(on)),
                move |face, v| {
                    let v = v.clamp(0.0, 1.0);
                    face.border_color(motion::mix(rest, accent, v))
                        .bg(motion::mix(surface, lit, v))
                        .when(v > 0.01, |d| {
                            d.shadow(
                                shadow
                                    .into_iter()
                                    .map(|mut s| {
                                        s.color = s.color.opacity(v);
                                        s
                                    })
                                    .collect(),
                            )
                        })
                },
            ));
        }
        row
    }
}

// ---------------------------------------------------------- SegmentedControl

const GLIDE: SpringConfig = SpringConfig::new(360.0, 28.0, 1.0);

/// Equal tabs in a track, with a highlight that glides to the chosen one.
#[derive(IntoElement)]
pub struct SegmentedControl {
    id: ElementId,
    items: Vec<(Option<SharedString>, SharedString)>,
    selected: usize,
    item_width: f32,
    pill: bool,
    on_change: Option<Rc<dyn Fn(&usize, &mut Window, &mut App)>>,
}

impl SegmentedControl {
    pub fn new(id: impl Into<ElementId>) -> Self {
        SegmentedControl {
            id: id.into(),
            items: Vec::new(),
            selected: 0,
            item_width: 108.0,
            pill: false,
            on_change: None,
        }
    }

    pub fn item(mut self, label: impl Into<SharedString>) -> Self {
        self.items.push((None, label.into()));
        self
    }

    pub fn icon_item(mut self, icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.items.push((Some(icon.into()), label.into()));
        self
    }

    pub fn selected(mut self, ix: usize) -> Self {
        self.selected = ix;
        self
    }

    pub fn item_width(mut self, width: f32) -> Self {
        self.item_width = width;
        self
    }

    pub fn pill(mut self) -> Self {
        self.pill = true;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for SegmentedControl {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        const PAD: f32 = 4.0;
        const HEIGHT: f32 = 30.0;
        let t = cx.theme().clone();
        let width = self.item_width;
        let count = self.items.len().max(1);
        let (outer, inner) = if self.pill {
            (HEIGHT / 2.0 + PAD, HEIGHT / 2.0)
        } else {
            (t.radius, t.radius - 3.0)
        };
        let accent = t.accent;
        let shadow = t.shadow_sm();
        let selected = self.selected.min(self.items.len().saturating_sub(1));
        // The segments share the width equally, so the highlight moves by fractions. When the
        // control is given less room than `item_width` allows, every segment shrinks and its
        // label ends in "…" rather than being cut.
        let light = div()
            .absolute()
            .top(px(PAD))
            .bottom(px(PAD))
            .left(px(PAD))
            .right(px(PAD))
            .with_spring(
                sub_id(&self.id, "light"),
                motion::spring(GLIDE, selected as f32),
                move |el, v| {
                    el.child(
                        div()
                            .absolute()
                            .top_0()
                            .h_full()
                            .left(gpui::relative(v / count as f32))
                            .w(gpui::relative(1.0 / count as f32))
                            .rounded(px(inner))
                            .bg(accent)
                            .shadow(shadow.clone()),
                    )
                },
            );
        let mut row = div()
            .relative()
            .flex()
            .flex_shrink(1.0)
            .min_w_0()
            .max_w_full()
            .w(px(width * count as f32 + 2.0 * PAD + 2.0))
            .p(px(PAD))
            .rounded(px(outer))
            .border_1()
            .border_color(t.border)
            .bg(t.surface_sunken)
            .child(light);
        for (ix, (icon, label)) in self.items.into_iter().enumerate() {
            let ink = if ix == selected { t.accent_fg } else { t.fg_muted };
            let change = self.on_change.clone();
            row = row.child(
                div()
                    .id(sub_id(&self.id, ix))
                    .relative()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .justify_center()
                    .gap(px(6.0))
                    .px(px(6.0))
                    .h(px(HEIGHT))
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(ink)
                    .cursor_pointer()
                    .active(|s| s.opacity(0.7))
                    .when_some(icon, |d, name| d.child(Icon::new(name).size(14.0).color(ink)))
                    .child(div().min_w_0().truncate().child(label))
                    .when_some(change, |d, f| d.on_click(move |_, window, cx| f(&ix, window, cx))),
            );
        }
        row
    }
}

// ------------------------------------------------------------------- Sliders

/// Where `value` sits between `min` and `max`, 0 to 1.
fn fraction(value: f32, min: f32, max: f32) -> f32 {
    if max <= min {
        0.0
    } else {
        ((value - min) / (max - min)).clamp(0.0, 1.0)
    }
}

/// The value at fraction `f`, rounded to the step.
fn snap(f: f32, min: f32, max: f32, step: f32) -> f32 {
    let raw = f.clamp(0.0, 1.0) * (max - min);
    let stepped = if step > 0.0 {
        (raw / step).round() * step
    } else {
        raw
    };
    (min + stepped).clamp(min, max)
}

fn pointer_fraction(x: Pixels, track: Bounds<Pixels>) -> f32 {
    let width = f32::from(track.size.width).max(1.0);
    (f32::from(x - track.origin.x) / width).clamp(0.0, 1.0)
}

fn format_value(value: f32) -> String {
    if value.fract().abs() < 0.001 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}

const THUMB: f32 = 18.0;

/// A round handle centred on `at` (0 to 1), which grows while active.
fn thumb(id: ElementId, at: f32, active: bool, ring: Hsla, t: &Theme) -> impl IntoElement + use<> {
    handle(id, at, active, ring, t, false)
}

/// [`thumb`] for a track that runs across or up.
fn handle(
    id: ElementId,
    at: f32,
    active: bool,
    ring: Hsla,
    t: &Theme,
    vertical: bool,
) -> impl IntoElement + use<> {
    let fill = t.accent_fg;
    let shadow = t.shadow_md();
    div()
        .absolute()
        .map(|d| {
            if vertical {
                d.left_0().top(relative(1.0 - at)).mt(px(-12.0))
            } else {
                d.top_0().left(relative(at)).ml(px(-12.0))
            }
        })
        .size(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .with_spring(id, motion::spring(motion::BOUNCY, flag(active)), move |el, v| {
            el.child(
                div()
                    .size(px(THUMB + 5.0 * v))
                    .rounded_full()
                    .bg(fill)
                    .border_2()
                    .border_color(ring)
                    .shadow(shadow),
            )
        })
}

/// The value shown above a thumb.
fn bubble(at: f32, value: f32, t: &Theme) -> gpui::Div {
    div()
        .absolute()
        .top(px(-24.0))
        .left(relative(at))
        .ml(px(-22.0))
        .w(px(44.0))
        .flex()
        .justify_center()
        .child(
            div()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(6.0))
                .bg(t.fg)
                .text_color(t.bg)
                .text_size(px(11.0))
                .font_weight(FontWeight::BOLD)
                .child(format_value(value)),
        )
}

#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    width: f32,
    tone: Tone,
    disabled: bool,
    vertical: bool,
    log: bool,
    on_change: Option<Rc<dyn Fn(&f32, &mut Window, &mut App)>>,
    on_release: Option<Rc<dyn Fn(&f32, &mut Window, &mut App)>>,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Slider {
            id: id.into(),
            value: 0.0,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            width: 240.0,
            tone: Tone::Accent,
            disabled: false,
            vertical: false,
            log: false,
            on_change: None,
            on_release: None,
        }
    }

    /// Runs up and down, the top being the maximum; [`Self::width`] is then its height.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Equal distances multiply the value, for ranges such as 20 to 20000.
    /// The minimum must be above zero.
    pub fn logarithmic(mut self) -> Self {
        self.log = true;
        self
    }

    /// The pointer let go, or a key moved the value: the moment to apply it.
    pub fn on_release(mut self, f: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_release = Some(Rc::new(f));
        self
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// Zero for no steps.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

/// Maps values to places on a slider's track and back.
#[derive(Clone, Copy)]
struct Scale {
    min: f32,
    max: f32,
    step: f32,
    log: bool,
}

impl Scale {
    fn at(self, value: f32) -> f32 {
        if self.log && self.min > 0.0 && self.max > self.min {
            ((value / self.min).ln() / (self.max / self.min).ln()).clamp(0.0, 1.0)
        } else {
            fraction(value, self.min, self.max)
        }
    }

    fn value(self, at: f32) -> f32 {
        if self.log && self.min > 0.0 && self.max > self.min {
            let raw = self.min * (self.max / self.min).powf(at.clamp(0.0, 1.0));
            snap(fraction(raw, self.min, self.max), self.min, self.max, self.step)
        } else {
            snap(at, self.min, self.max, self.step)
        }
    }

    /// The value a key moves to from `value`, if it is a slider key.
    fn key(self, value: f32, key: &str) -> Option<f32> {
        let by = match key {
            "right" | "up" => 1.0,
            "left" | "down" => -1.0,
            "pageup" => 10.0,
            "pagedown" => -10.0,
            "home" => return Some(self.min),
            "end" => return Some(self.max),
            _ => return None,
        };
        if self.log || self.step <= 0.0 {
            let next = self.value(self.at(value) + by * 0.01);
            // A step wider than a hundredth of the track still has to move.
            if next != value || self.step <= 0.0 {
                return Some(next);
            }
        }
        Some((value + by * self.step).clamp(self.min, self.max))
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        // The value last sent while the pointer is held, for `on_release`.
        let dragging = keyed(sub_id(&self.id, "drag"), window, cx, || None::<f32>);
        let (hovered, over) = hover_state(&self.id, window, cx);
        let track = trigger_bounds(sub_id(&self.id, "track"), window, cx);
        let bounds = track.read(cx).0;
        let active = !self.disabled && (over || dragging.read(cx).is_some());
        let vertical = self.vertical;
        let scale = Scale {
            min: self.min,
            max: self.max,
            step: self.step,
            log: self.log,
        };
        let value = self.value.clamp(scale.min, scale.max.max(scale.min));
        let (fill, _) = solid(&t, self.tone);
        let rail = t.surface_raised;
        let theme = t.clone();
        let thumb_id = sub_id(&self.id, "thumb");

        let body = div().absolute().top_0().left_0().size_full().with_spring(
            sub_id(&self.id, "at"),
            motion::spring(motion::SNAPPY, scale.at(value)),
            move |el, v| {
                let v = v.clamp(0.0, 1.0);
                let groove = div().absolute().rounded_full().bg(rail);
                let filled = div().absolute().rounded_full().bg(fill);
                let (groove, filled) = if vertical {
                    (
                        groove.left(px(9.0)).top_0().h_full().w(px(6.0)),
                        filled.left_0().bottom_0().w_full().h(relative(v)),
                    )
                } else {
                    (
                        groove.top(px(9.0)).left_0().w_full().h(px(6.0)),
                        filled.left_0().top_0().h_full().w(relative(v)),
                    )
                };
                el.child(groove.child(filled))
                    .child(handle(thumb_id, v, active, fill, &theme, vertical))
                    .when(active, |d| {
                        d.child(if vertical {
                            div()
                                .absolute()
                                .left(px(28.0))
                                .top(relative(1.0 - v))
                                .mt(px(-9.0))
                                .px(px(6.0))
                                .rounded(px(6.0))
                                .bg(theme.fg)
                                .text_color(theme.bg)
                                .text_size(px(11.0))
                                .font_weight(FontWeight::BOLD)
                                .whitespace_nowrap()
                                .child(format_value(value))
                        } else {
                            bubble(v, value, &theme)
                        })
                    })
            },
        );

        let enabled = !self.disabled;
        let on_change = self.on_change.filter(|_| enabled);
        let on_release = self.on_release.filter(|_| enabled);
        let change: Rc<dyn Fn(Point<Pixels>, &mut Window, &mut App)> = {
            let (dragging, on_change) = (dragging.clone(), on_change.clone());
            Rc::new(move |at: Point<Pixels>, window: &mut Window, cx: &mut App| {
                let f = if vertical {
                    let height = f32::from(bounds.size.height).max(1.0);
                    1.0 - (f32::from(at.y - bounds.origin.y) / height).clamp(0.0, 1.0)
                } else {
                    pointer_fraction(at.x, bounds)
                };
                let next = scale.value(f);
                update(&dragging, cx, |d| *d = Some(next));
                if let Some(f) = &on_change {
                    f(&next, window, cx);
                }
            })
        };
        let release: Rc<dyn Fn(&mut Window, &mut App)> = {
            let (dragging, on_release) = (dragging.clone(), on_release.clone());
            Rc::new(move |window: &mut Window, cx: &mut App| {
                let Some(last) = *dragging.read(cx) else {
                    return;
                };
                update(&dragging, cx, |d| *d = None);
                if let Some(f) = &on_release {
                    f(&last, window, cx);
                }
            })
        };
        let marker = Grab(self.id.clone());
        let id = self.id.clone();
        let down = change.clone();
        let (up, up_out) = (release.clone(), release);
        div()
            .id(self.id.clone())
            .flex_none()
            .rounded(px(8.0))
            .map(|d| {
                if vertical {
                    d.w(px(24.0)).py(px(12.0))
                } else {
                    d.w(px(self.width)).px(px(12.0))
                }
            })
            .when(self.disabled, |d| d.opacity(0.45))
            .when(enabled, |d| {
                tabbable(d, &t).cursor_pointer().on_key_down(move |e: &KeyDownEvent, window, cx| {
                    let Some(next) = scale.key(value, e.keystroke.key.as_str()) else {
                        return;
                    };
                    cx.stop_propagation();
                    if next == value {
                        return;
                    }
                    for f in [&on_change, &on_release].into_iter().flatten() {
                        f(&next, window, cx);
                    }
                })
            })
            .child(
                div()
                    .relative()
                    .map(|d| {
                        if vertical {
                            d.w(px(24.0)).h(px((self.width - 24.0).max(24.0)))
                        } else {
                            d.w_full().h(px(24.0))
                        }
                    })
                    .child(probe(&track))
                    .child(body),
            )
            .on_hover(move |v, _, cx| {
                let v = *v;
                update(&hovered, cx, |h| *h = v);
            })
            .when(enabled, |d| {
                d.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    down(event.position, window, cx)
                })
            })
            .on_mouse_up(MouseButton::Left, move |_, window, cx| up(window, cx))
            .on_mouse_up_out(MouseButton::Left, move |_, window, cx| up_out(window, cx))
            .on_drag(marker, |m, _, _, cx| cx.new(|_| m.clone()))
            .on_drag_move::<Grab>(move |e, window, cx| {
                if enabled && e.drag(cx).0 == id {
                    change(e.event.position, window, cx);
                }
            })
    }
}

/// Two handles picking a low and a high value.
#[derive(IntoElement)]
pub struct RangeSlider {
    id: ElementId,
    value: (f32, f32),
    min: f32,
    max: f32,
    step: f32,
    width: f32,
    on_change: Option<Rc<dyn Fn(&(f32, f32), &mut Window, &mut App)>>,
}

impl RangeSlider {
    pub fn new(id: impl Into<ElementId>) -> Self {
        RangeSlider {
            id: id.into(),
            value: (25.0, 75.0),
            min: 0.0,
            max: 100.0,
            step: 1.0,
            width: 240.0,
            on_change: None,
        }
    }

    pub fn value(mut self, low: f32, high: f32) -> Self {
        self.value = (low, high);
        self
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&(f32, f32), &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for RangeSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        // Which handle is being dragged: 0 low, 1 high.
        let held = keyed(sub_id(&self.id, "held"), window, cx, || None::<usize>);
        let track = trigger_bounds(sub_id(&self.id, "track"), window, cx);
        let bounds = track.read(cx).0;
        let active = *held.read(cx);
        let (min, max, step) = (self.min, self.max, self.step);
        let (low, high) = self.value;
        let (a, b) = (fraction(low, min, max), fraction(high, min, max));
        let accent = t.accent;

        let body = div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(
                div()
                    .absolute()
                    .top(px(9.0))
                    .left_0()
                    .w_full()
                    .h(px(6.0))
                    .rounded_full()
                    .bg(t.surface_raised),
            )
            .child(
                div()
                    .absolute()
                    .top(px(9.0))
                    .left(relative(a))
                    .w(relative((b - a).max(0.0)))
                    .h(px(6.0))
                    .bg(accent),
            )
            .child(thumb(sub_id(&self.id, "low"), a, active == Some(0), accent, &t))
            .child(thumb(sub_id(&self.id, "high"), b, active == Some(1), accent, &t))
            .when(active == Some(0), |d| d.child(bubble(a, low, &t)))
            .when(active == Some(1), |d| d.child(bubble(b, high, &t)));

        let change = self.on_change;
        let moved = change.map(|f| {
            Rc::new(move |which: usize, at: f32, window: &mut Window, cx: &mut App| {
                let v = snap(at, min, max, step);
                let next = if which == 0 {
                    (v.min(high), high)
                } else {
                    (low, v.max(low))
                };
                f(&next, window, cx)
            }) as Rc<dyn Fn(usize, f32, &mut Window, &mut App)>
        });

        let marker = Grab(self.id.clone());
        let id = self.id.clone();
        let down = moved.clone();
        let press = held.clone();
        let drag = held.clone();
        let up = held.clone();
        let up_out = held.clone();
        div()
            .id(self.id.clone())
            .flex_none()
            .w(px(self.width))
            .px(px(12.0))
            .cursor_pointer()
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(24.0))
                    .child(probe(&track))
                    .child(body),
            )
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                let at = pointer_fraction(event.position.x, bounds);
                let which = if (at - a).abs() < (at - b).abs() || at < a {
                    0
                } else {
                    1
                };
                update(&press, cx, |h| *h = Some(which));
                if let Some(f) = &down {
                    f(which, at, window, cx);
                }
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| update(&up, cx, |h| *h = None))
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                update(&up_out, cx, |h| *h = None)
            })
            .on_drag(marker, |m, _, _, cx| cx.new(|_| m.clone()))
            .on_drag_move::<Grab>(move |e, window, cx| {
                if e.drag(cx).0 != id {
                    return;
                }
                let Some(which) = *drag.read(cx) else {
                    return;
                };
                if let Some(f) = &moved {
                    f(which, pointer_fraction(e.event.position.x, bounds), window, cx);
                }
            })
    }
}

#[derive(Default)]
struct Pull {
    /// Pixels the pointer is past an end: negative left, positive right.
    amount: f32,
    dragging: bool,
}

/// A slider that stretches like rubber when dragged past its ends.
#[derive(IntoElement)]
pub struct ElasticSlider {
    id: ElementId,
    value: f32,
    min: f32,
    max: f32,
    width: f32,
    icons: (SharedString, SharedString),
    on_change: Option<Rc<dyn Fn(&f32, &mut Window, &mut App)>>,
}

impl ElasticSlider {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ElasticSlider {
            id: id.into(),
            value: 0.0,
            min: 0.0,
            max: 100.0,
            width: 260.0,
            icons: ("volume-1".into(), "volume-2".into()),
            on_change: None,
        }
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn icons(mut self, low: impl Into<SharedString>, high: impl Into<SharedString>) -> Self {
        self.icons = (low.into(), high.into());
        self
    }

    pub fn on_change(mut self, f: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for ElasticSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        /// Room kept on each side for the icons and the stretch.
        const ROOM: f32 = 52.0;
        let t = cx.theme().clone();
        let pull = keyed(sub_id(&self.id, "pull"), window, cx, Pull::default);
        let track = trigger_bounds(sub_id(&self.id, "track"), window, cx);
        let bounds = track.read(cx).0;
        let (amount, dragging) = {
            let p = pull.read(cx);
            (p.amount, p.dragging)
        };
        let (min, max) = (self.min, self.max);
        let at = fraction(self.value, min, max);
        let (low_icon, high_icon) = self.icons;
        let rail = t.surface_raised;
        let fill = t.accent;
        let muted = t.fg_muted;
        // Follow the pointer closely while held, bounce back when let go.
        let config = if dragging { motion::SNAPPY } else { motion::BOUNCY };
        let value_id = sub_id(&self.id, "value");

        let body =
            div().absolute().top_0().left_0().size_full().with_spring(
                sub_id(&self.id, "stretch"),
                motion::spring(config, amount),
                move |el, v| {
                    let left = (-v).max(0.0);
                    let right = v.max(0.0);
                    let height = (if dragging { 12.0 } else { 8.0 }) - v.abs() * 0.12;
                    let height = height.max(4.0);
                    el.child(
                        div()
                            .absolute()
                            .top(px(16.0 - height / 2.0))
                            .left(px(-left))
                            .right(px(-right))
                            .h(px(height))
                            .with_spring(value_id, motion::spring(motion::SNAPPY, at), move |bar, f| {
                                bar.rounded_full().bg(rail).child(
                                    div()
                                        .h_full()
                                        .w(relative(f.clamp(0.0, 1.0)))
                                        .rounded_full()
                                        .bg(fill),
                                )
                            }),
                    )
                    .child(div().absolute().top(px(16.0 - 9.0)).left(px(-30.0 - left)).child(
                        Icon::new(low_icon).size(18.0 + left * 0.25).color(if left > 1.0 {
                            fill
                        } else {
                            muted
                        }),
                    ))
                    .child(
                        div()
                            .absolute()
                            .top(px(16.0 - 9.0))
                            .right(px(-30.0 - right))
                            .child(
                                Icon::new(high_icon)
                                    .size(18.0 + right * 0.25)
                                    .color(if right > 1.0 { fill } else { muted }),
                            ),
                    )
                },
            );

        let change = self.on_change;
        let apply = {
            let pull = pull.clone();
            Rc::new(move |x: Pixels, window: &mut Window, cx: &mut App| {
                let past = if x < bounds.left() {
                    f32::from(x - bounds.left())
                } else if x > bounds.right() {
                    f32::from(x - bounds.right())
                } else {
                    0.0
                };
                // The further out, the harder it gets.
                let eased = past.signum() * 24.0 * (1.0 - (-past.abs() / 80.0).exp());
                update(&pull, cx, |p| {
                    p.amount = eased;
                    p.dragging = true;
                });
                if let Some(f) = &change {
                    f(&snap(pointer_fraction(x, bounds), min, max, 1.0), window, cx);
                }
            })
        };

        let marker = Grab(self.id.clone());
        let id = self.id.clone();
        let down = apply.clone();
        let up = pull.clone();
        let up_out = pull.clone();
        div()
            .id(self.id.clone())
            .flex_none()
            .w(px(self.width))
            .px(px(ROOM))
            .cursor_pointer()
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(32.0))
                    .child(probe(&track))
                    .child(body),
            )
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                down(event.position.x, window, cx)
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                update(&up, cx, |p| *p = Pull::default())
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                update(&up_out, cx, |p| *p = Pull::default())
            })
            .on_drag(marker, |m, _, _, cx| cx.new(|_| m.clone()))
            .on_drag_move::<Grab>(move |e, window, cx| {
                if e.drag(cx).0 == id {
                    apply(e.event.position.x, window, cx);
                }
            })
    }
}

// ----------------------------------------------------------------- AngleDial

/// Degrees from the top, clockwise, of `p` seen from the middle of `area`.
fn angle_of(p: Point<Pixels>, area: Bounds<Pixels>) -> f32 {
    let centre = area.center();
    let dx = f32::from(p.x - centre.x);
    let dy = f32::from(p.y - centre.y);
    dx.atan2(-dy).to_degrees().rem_euclid(360.0)
}

/// Turn the knob round to pick an angle.
#[derive(IntoElement)]
pub struct AngleDial {
    id: ElementId,
    value: f32,
    size: f32,
    step: f32,
    on_change: Option<Rc<dyn Fn(&f32, &mut Window, &mut App)>>,
}

impl AngleDial {
    pub fn new(id: impl Into<ElementId>) -> Self {
        AngleDial {
            id: id.into(),
            value: 0.0,
            size: 96.0,
            step: 1.0,
            on_change: None,
        }
    }

    /// Degrees, 0 at the top, clockwise.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for AngleDial {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (hovered, over) = hover_state(&self.id, window, cx);
        let track = trigger_bounds(sub_id(&self.id, "area"), window, cx);
        let bounds = track.read(cx).0;
        let value = self.value.clamp(0.0, 360.0);
        let step = self.step;
        let side = self.size;
        let rail = t.surface_raised;
        let accent = t.accent;
        let white = t.accent_fg;

        let art = div().absolute().top_0().left_0().size_full().with_spring(
            sub_id(&self.id, "grow"),
            motion::spring(motion::BOUNCY, flag(over)),
            move |el, grow| {
                el.child(
                    canvas(
                        |_, _, _| {},
                        move |area, _, window, _| {
                            let centre = area.center();
                            let radius = side / 2.0 - 10.0;
                            let spot = |deg: f32| {
                                let (sin, cos) = deg.to_radians().sin_cos();
                                point(centre.x + px(sin * radius), centre.y - px(cos * radius))
                            };
                            for (until, color) in [(360.0, rail), (value, accent)] {
                                if until < 0.5 {
                                    continue;
                                }
                                let steps = (until / 5.0).ceil() as usize;
                                let mut path = PathBuilder::stroke(px(6.0));
                                path.move_to(spot(0.0));
                                for i in 1..=steps {
                                    path.line_to(spot(until * i as f32 / steps as f32));
                                }
                                if let Ok(path) = path.build() {
                                    window.paint_path(path, color);
                                }
                            }
                            let knob = 14.0 + 4.0 * grow;
                            let at = spot(value);
                            window.paint_quad(quad(
                                Bounds::new(
                                    point(at.x - px(knob / 2.0), at.y - px(knob / 2.0)),
                                    gpui::size(px(knob), px(knob)),
                                ),
                                px(knob / 2.0),
                                white,
                                px(2.0),
                                accent,
                                Default::default(),
                            ));
                        },
                    )
                    .size_full(),
                )
            },
        );

        let change = self.on_change;
        let apply = change.map(|f| {
            Rc::new(move |p: Point<Pixels>, window: &mut Window, cx: &mut App| {
                let mut deg = angle_of(p, bounds);
                if step > 0.0 {
                    deg = ((deg / step).round() * step).rem_euclid(360.0);
                }
                f(&deg, window, cx)
            }) as Rc<dyn Fn(Point<Pixels>, &mut Window, &mut App)>
        });
        let marker = Grab(self.id.clone());
        let id = self.id.clone();
        let down = apply.clone();
        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(side))
            .cursor_pointer()
            .child(probe(&track))
            .child(art)
            .child(
                div()
                    .text_size(px(15.0))
                    .font_weight(FontWeight::BOLD)
                    .child(format!("{value:.0}°")),
            )
            .on_hover(move |v, _, cx| {
                let v = *v;
                update(&hovered, cx, |h| *h = v);
            })
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                if let Some(f) = &down {
                    f(event.position, window, cx);
                }
            })
            .on_drag(marker, |m, _, _, cx| cx.new(|_| m.clone()))
            .on_drag_move::<Grab>(move |e, window, cx| {
                if e.drag(cx).0 != id {
                    return;
                }
                if let Some(f) = &apply {
                    f(e.event.position, window, cx);
                }
            })
    }
}

// ------------------------------------------------------------------- Ratings

/// Stars. Hover to preview, click to set, click the same star to clear.
#[derive(IntoElement)]
pub struct Rating {
    id: ElementId,
    value: f32,
    max: usize,
    size: f32,
    disabled: bool,
    on_change: Option<Rc<dyn Fn(&f32, &mut Window, &mut App)>>,
}

impl Rating {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Rating {
            id: id.into(),
            value: 0.0,
            max: 5,
            size: 22.0,
            disabled: false,
            on_change: None,
        }
    }

    /// Fractions show as partly filled stars.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Greyed out and not clickable.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Without this the stars are read only.
    pub fn on_change(mut self, f: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Rating {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let preview = keyed(sub_id(&self.id, "preview"), window, cx, || None::<usize>);
        let hover = *preview.read(cx);
        let value = self.value;
        let side = self.size;
        let on_change = self.on_change.filter(|_| !self.disabled);
        let interactive = on_change.is_some();
        let shown = hover.filter(|_| interactive).map_or(value, |i| i as f32 + 1.0);
        let gold = t.warning;
        let empty = t.fg_subtle;
        let max = self.max;
        let mut row = div()
            .id(self.id.clone())
            .flex()
            .flex_none()
            .gap(px(3.0))
            .rounded(px(8.0))
            .when(self.disabled, |d| d.opacity(0.45))
            .when_some(on_change.clone(), |d, f| {
                tabbable(d, &t).on_key_down(move |e: &KeyDownEvent, window, cx| {
                    let next = match e.keystroke.key.as_str() {
                        "right" | "up" => (value.floor() + 1.0).min(max as f32),
                        "left" | "down" => (value.ceil() - 1.0).max(0.0),
                        "home" => 0.0,
                        "end" => max as f32,
                        _ => return,
                    };
                    cx.stop_propagation();
                    if next != value {
                        f(&next, window, cx);
                    }
                })
            });
        for ix in 0..self.max {
            let part = (shown - ix as f32).clamp(0.0, 1.0);
            let id = sub_id(&self.id, ix);
            let lifted = hover == Some(ix) && interactive;
            let change = on_change.clone();
            let preview = preview.clone();
            let star = div()
                .size(px(side + 6.0))
                .flex()
                .items_center()
                .justify_center()
                .with_spring(
                    sub_id(&id, "lift"),
                    motion::spring(motion::BOUNCY, flag(lifted)),
                    move |el, v| {
                        let s = side * (1.0 + 0.22 * v);
                        el.child(
                            div()
                                .relative()
                                .size(px(s))
                                .child(
                                    Icon::new("star")
                                        .size(s)
                                        .color(if part > 0.0 { gold } else { empty }),
                                )
                                .child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .h(px(s))
                                        .w(px(s * part))
                                        .overflow_hidden()
                                        .child(Icon::new("star-fill").size(s).color(gold)),
                                ),
                        )
                    },
                );
            row = row.child(
                div()
                    .id(id)
                    .child(star)
                    .when(interactive, |d| d.cursor_pointer())
                    .when_some(change, |d, f| {
                        d.on_hover(move |over, _, cx| {
                            let over = *over;
                            update(&preview, cx, |p| {
                                if over {
                                    *p = Some(ix);
                                } else if *p == Some(ix) {
                                    *p = None;
                                }
                            });
                        })
                        .on_click(move |_, window, cx| {
                            let next = ix as f32 + 1.0;
                            let next = if next == value { 0.0 } else { next };
                            f(&next, window, cx)
                        })
                    }),
            );
        }
        row
    }
}

const FACES: [(&str, &str); 5] = [
    ("face-angry", "Terrible"),
    ("face-slightly-frowning", "Bad"),
    ("face-neutral", "Okay"),
    ("face-slightly-smiling", "Good"),
    ("face-grinning", "Great"),
];

/// Five faces from angry to delighted; the value is 1 to 5.
#[derive(IntoElement)]
pub struct EmojiRating {
    id: ElementId,
    value: Option<usize>,
    on_change: Option<Rc<dyn Fn(&usize, &mut Window, &mut App)>>,
}

impl EmojiRating {
    pub fn new(id: impl Into<ElementId>) -> Self {
        EmojiRating {
            id: id.into(),
            value: None,
            on_change: None,
        }
    }

    pub fn value(mut self, value: usize) -> Self {
        self.value = Some(value).filter(|v| (1..=5).contains(v));
        self
    }

    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for EmojiRating {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let preview = keyed(sub_id(&self.id, "preview"), window, cx, || None::<usize>);
        let hover = *preview.read(cx);
        let value = self.value;
        let colors = [t.danger, t.warning, t.info, t.success, t.accent];
        let mut row = div().flex().gap(px(6.0));
        for (ix, (icon, _)) in FACES.into_iter().enumerate() {
            let id = sub_id(&self.id, ix);
            let score = ix + 1;
            let on = value == Some(score);
            let target = if on {
                1.0
            } else if hover == Some(score) {
                0.6
            } else {
                0.0
            };
            let color = colors[ix];
            let ink = if target > 0.0 { color } else { t.fg_subtle };
            let change = self.on_change.clone();
            let preview = preview.clone();
            let face = div()
                .size(px(40.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .with_spring(
                    sub_id(&id, "grow"),
                    motion::spring(motion::BOUNCY, target),
                    move |el, v| {
                        el.bg(color.opacity((0.18 * v).clamp(0.0, 1.0)))
                            .child(Icon::new(icon).size(24.0 + 9.0 * v).color(ink))
                    },
                );
            row = row.child(
                div()
                    .id(id)
                    .cursor_pointer()
                    .child(face)
                    .on_hover(move |over, _, cx| {
                        let over = *over;
                        update(&preview, cx, |p| {
                            if over {
                                *p = Some(score);
                            } else if *p == Some(score) {
                                *p = None;
                            }
                        });
                    })
                    .when_some(change, |d, f| {
                        d.on_click(move |_, window, cx| f(&score, window, cx))
                    }),
            );
        }
        let named = hover.or(value);
        let caption = named.map_or("How was it?", |score| FACES[score - 1].1);
        let tint = named.map_or(t.fg_muted, |score| colors[score - 1]);
        div()
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .gap(px(4.0))
            .child(row)
            .child(
                div()
                    .relative()
                    .h(px(18.0))
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tint)
                    .child(motion::enter(
                        sub_id(&self.id, caption),
                        (0.0, 6.0),
                        motion::BASE,
                        caption,
                    )),
            )
    }
}

// ------------------------------------------------------------------- Stepper

#[derive(Default)]
struct Count {
    value: i64,
    /// 1 after counting up, -1 after counting down.
    way: i64,
    generation: u64,
}

/// A number with minus and plus. Hold a button to keep going.
#[derive(IntoElement)]
pub struct Stepper {
    id: ElementId,
    value: i64,
    min: i64,
    max: i64,
    step: i64,
    on_change: Option<Rc<dyn Fn(&i64, &mut Window, &mut App)>>,
}

impl Stepper {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Stepper {
            id: id.into(),
            value: 0,
            min: 0,
            max: 99,
            step: 1,
            on_change: None,
        }
    }

    pub fn value(mut self, value: i64) -> Self {
        self.value = value;
        self
    }

    pub fn range(mut self, min: i64, max: i64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn step(mut self, step: i64) -> Self {
        self.step = step;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&i64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

type Bump = Rc<dyn Fn(i64, &mut Window, &mut App) -> bool>;

/// Step once, then again and again while the button stays down.
fn hold_to_repeat(state: Entity<Count>, way: i64, bump: Bump, window: &mut Window, cx: &mut App) {
    let generation = state.update(cx, |s, _| {
        s.generation += 1;
        s.generation
    });
    bump(way, window, cx);
    window
        .spawn(cx, async move |cx| {
            let mut wait = 400;
            loop {
                cx.background_executor().timer(Duration::from_millis(wait)).await;
                wait = 70;
                let more = cx
                    .update(|window, cx| state.read(cx).generation == generation && bump(way, window, cx))
                    .unwrap_or(false);
                if !more {
                    break;
                }
            }
        })
        .detach();
}

impl RenderOnce for Stepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let value = self.value;
        let state = keyed(sub_id(&self.id, "count"), window, cx, || Count {
            value,
            way: 1,
            generation: 0,
        });
        if state.read(cx).value != value {
            state.update(cx, |s, _| {
                s.way = if value > s.value { 1 } else { -1 };
                s.value = value;
            });
        }
        let way = state.read(cx).way;
        let (min, max, step) = (self.min, self.max, self.step);

        let change = self.on_change;
        let count = state.clone();
        let bump: Bump = Rc::new(move |way, window, cx| {
            let now = count.read(cx).value;
            let next = (now + way * step).clamp(min, max.max(min));
            if next == now {
                return false;
            }
            update(&count, cx, |s| {
                s.value = next;
                s.way = way;
            });
            if let Some(f) = &change {
                f(&next, window, cx);
            }
            true
        });

        let button = |part: &'static str, icon: &'static str, way: i64, usable: bool| {
            let state = state.clone();
            let bump = bump.clone();
            let stop = state.clone();
            let stop_out = state.clone();
            let wash = t.surface_raised;
            let release = |s: &Entity<Count>, cx: &mut App| {
                s.update(cx, |s, _| s.generation += 1);
            };
            div()
                .id(sub_id(&self.id, part))
                .flex()
                .items_center()
                .justify_center()
                .size(px(32.0))
                .rounded(px(t.radius - 3.0))
                .when(!usable, |d| d.opacity(0.35))
                .when(usable, |d| {
                    d.cursor_pointer()
                        .hover(move |s| s.bg(wash))
                        .active(|s| s.opacity(0.6))
                })
                .child(Icon::new(icon).size(15.0))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    hold_to_repeat(state.clone(), way, bump.clone(), window, cx)
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| release(&stop, cx))
                .on_mouse_up_out(MouseButton::Left, move |_, _, cx| release(&stop_out, cx))
        };
        let less = button("less", "minus", -1, value > min);
        let more = button("more", "plus", 1, value < max);

        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.0))
            .p(px(3.0))
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border_strong)
            .bg(t.surface)
            .child(less)
            .child(
                div()
                    .w(px(48.0))
                    .h(px(24.0))
                    .overflow_hidden()
                    .flex()
                    .justify_center()
                    .items_center()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(motion::enter(
                        // A new id for each number replays the roll.
                        sub_id(&self.id, format!("n{value}")),
                        (0.0, 16.0 * way as f32),
                        motion::BASE,
                        value.to_string(),
                    )),
            )
            .child(more)
    }
}

// ---------------------------------------------------------------------- Chip

/// A small pill that can be picked, and removed.
#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    label: SharedString,
    icon: Option<SharedString>,
    selected: bool,
    check: bool,
    on_change: Option<Rc<dyn Fn(&bool, &mut Window, &mut App)>>,
    on_remove: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl Chip {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Chip {
            id: id.into(),
            label: label.into(),
            icon: None,
            selected: false,
            check: true,
            on_change: None,
            on_remove: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Whether a chosen chip grows a check mark (on by default). Without it the chip only
    /// changes colour, and keeps its size.
    pub fn check(mut self, check: bool) -> Self {
        self.check = check;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn on_remove(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Chip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (hovered, over) = hover_state(&self.id, window, cx);
        let selected = self.selected;
        let show_check = self.check;
        let ink = if selected { t.accent } else { t.fg };
        let rest = if over { t.surface_raised } else { t.surface };
        let lit = t.soft(Tone::Accent);
        let line = t.border_strong;
        let line_on = t.accent;
        let tick = div().flex_none().h(px(14.0)).with_spring(
            sub_id(&self.id, "tick"),
            motion::spring(motion::SNAPPY, flag(selected && show_check)),
            move |el, v| {
                let v = v.clamp(0.0, 1.0);
                el.child(
                    div()
                        .w(px(19.0 * v))
                        .h_full()
                        .overflow_hidden()
                        .child(Icon::new("check").size(14.0).color(ink).rotate(v - 1.0)),
                )
            },
        );
        let face = div()
            .id(self.id.clone())
            .flex()
            .flex_none()
            .items_center()
            .h(px(28.0))
            .px(px(12.0))
            .rounded_full()
            .border_1()
            .text_size(px(12.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .cursor_pointer()
            .active(|s| s.opacity(0.75))
            .child(tick)
            .when_some(self.icon, |d, name| {
                d.child(div().pr(px(5.0)).child(Icon::new(name).size(13.0).color(ink)))
            })
            .child(self.label)
            .when_some(self.on_remove, |d, f| {
                d.child(
                    div()
                        .id(sub_id(&self.id, "remove"))
                        .ml(px(5.0))
                        .mr(px(-5.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(16.0))
                        .rounded_full()
                        .hover(|s| s.opacity(0.6))
                        .child(Icon::new("x").size(12.0).color(ink))
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            f(window, cx)
                        }),
                )
            })
            .on_hover(move |v, _, cx| {
                let v = *v;
                update(&hovered, cx, |h| *h = v);
            })
            .when_some(self.on_change, |d, f| {
                d.on_click(move |_, window, cx| f(&!selected, window, cx))
            });
        face.with_spring(
            sub_id(&self.id, "fill"),
            motion::spring(motion::SNAPPY, flag(selected)),
            move |face, v| {
                face.bg(motion::mix(rest, lit, v))
                    .border_color(motion::mix(line, line_on, v))
            },
        )
    }
}
