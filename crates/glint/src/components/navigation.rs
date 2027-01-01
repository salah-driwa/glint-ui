//! Moving around an app: tabs, bars, menus and the markers that glide between choices.

use std::{collections::HashSet, rc::Rc, time::Duration};

use gpui::{AnimationExt as _, Div, KeyDownEvent, MouseMoveEvent, PathBuilder, ScrollHandle};

use crate::components::button::{Button, ButtonVariant, focus_ring};
use crate::components::overlays::{
    DropdownMenu, MenuAnchor, MenuItem, Placement, SideHandler, Tooltip, measure, menu, reveal,
};
use crate::overlay::trigger_bounds;
use crate::prelude::*;
use crate::presence::presence;
use crate::state::{keyed, sub_id, update};
use web_time::Instant;

// ---------------------------------------------------------------------------------------------
// Shared pieces
// ---------------------------------------------------------------------------------------------

/// A shape that springs to `x` and `width`. It appears in place the first time.
fn glider(id: &ElementId, x: f32, width: f32, y: f32, height: f32, shape: Div) -> AnyElement {
    let shape = shape.h_full().with_spring(
        sub_id(id, "width"),
        motion::spring(motion::SMOOTH, width),
        |d, v| d.w(px(v.max(0.0))),
    );
    div()
        .absolute()
        .top(px(y))
        .h(px(height))
        .child(shape)
        .with_spring(sub_id(id, "x"), motion::spring(motion::SMOOTH, x), |d, v| {
            d.left(px(v))
        })
        .into_any_element()
}

/// A count in a small pill.
fn count_badge(t: &Theme, text: SharedString) -> Div {
    div()
        .px(px(6.0))
        .h(px(16.0))
        .flex()
        .flex_none()
        .items_center()
        .rounded(px(8.0))
        .bg(t.soft(Tone::Accent))
        .text_color(t.accent)
        .text_size(px(10.0))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}

// ---------------------------------------------------------------------------------------------
// Tabs
// ---------------------------------------------------------------------------------------------

#[derive(Clone)]
pub struct Tab {
    label: SharedString,
    icon: Option<SharedString>,
    badge: Option<SharedString>,
    disabled: bool,
    closable: bool,
}

impl Tab {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Tab {
            label: label.into(),
            icon: None,
            badge: None,
            disabled: false,
            closable: true,
        }
    }

    /// Greyed out; it cannot be chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether this tab gets a close button when the row has `on_close`. On by default.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn badge(mut self, text: impl Into<SharedString>) -> Self {
        self.badge = Some(text.into());
        self
    }
}

impl From<&'static str> for Tab {
    fn from(label: &'static str) -> Self {
        Tab::new(label)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TabsVariant {
    #[default]
    Underline,
    Pill,
    /// A rounded bar with the chosen tab as a solid dark pill that glides along: a top navigation.
    Solid,
}

/// A row of choices with a marker that slides to the chosen one. Draw the panel yourself.
/// With the keyboard on a tab, the arrows, Home and End move along the row.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    tabs: Vec<Tab>,
    selected: usize,
    variant: TabsVariant,
    plain: bool,
    scrollable: bool,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
    on_change: Option<ValueHandler<usize>>,
    on_close: Option<ValueHandler<usize>>,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Tabs {
            id: id.into(),
            tabs: Vec::new(),
            selected: 0,
            variant: TabsVariant::Underline,
            plain: false,
            scrollable: false,
            prefix: None,
            suffix: None,
            on_change: None,
            on_close: None,
        }
    }

    pub fn tab(mut self, tab: impl Into<Tab>) -> Self {
        self.tabs.push(tab.into());
        self
    }

    pub fn selected(mut self, ix: usize) -> Self {
        self.selected = ix;
        self
    }

    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    /// No line under the whole row.
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    /// When the tabs do not fit, the row scrolls sideways and keeps the chosen one in view.
    pub fn scrollable(mut self) -> Self {
        self.scrollable = true;
        self
    }

    /// Something before the tabs that stays put.
    pub fn prefix(mut self, element: impl IntoElement) -> Self {
        self.prefix = Some(element.into_any_element());
        self
    }

    /// Something after the tabs that stays put, such as an "add tab" button.
    pub fn suffix(mut self, element: impl IntoElement) -> Self {
        self.suffix = Some(element.into_any_element());
        self
    }

    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Puts a close button on each tab; you remove the tab.
    pub fn on_close(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

/// The tab to move to for `key`, skipping disabled ones.
fn tab_step(key: &str, from: usize, enabled: &[bool]) -> Option<usize> {
    let count = enabled.len();
    let ok = |&i: &usize| enabled[i];
    match key {
        "left" => (1..count).map(|n| (from + count - n) % count).find(ok),
        "right" => (1..count).map(|n| (from + n) % count).find(ok),
        "home" => (0..count).find(ok),
        "end" => (0..count).rev().find(ok),
        _ => None,
    }
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let solid = self.variant == TabsVariant::Solid;
        let pill = self.variant == TabsVariant::Pill || solid;
        let track = trigger_bounds(sub_id(&self.id, "track"), window, cx);
        let bounds: Vec<_> = (0..self.tabs.len())
            .map(|i| trigger_bounds(sub_id(&self.id, format!("tab-{i}")), window, cx))
            .collect();
        let handles: Vec<FocusHandle> = (0..self.tabs.len())
            .map(|i| {
                window
                    .use_keyed_state(sub_id(&self.id, format!("focus-{i}")), cx, |_, cx| {
                        cx.focus_handle()
                    })
                    .read(cx)
                    .clone()
            })
            .collect();
        let enabled: Rc<Vec<bool>> = Rc::new(self.tabs.iter().map(|t| !t.disabled).collect());

        // Scroll the chosen tab into view when it changes.
        let scroll = keyed(sub_id(&self.id, "scroll"), window, cx, ScrollHandle::new)
            .read(cx)
            .clone();
        let seen = keyed(sub_id(&self.id, "seen"), window, cx, || None::<usize>);
        if self.scrollable && *seen.read(cx) != Some(self.selected) {
            let item = bounds.get(self.selected).map(|b| b.read(cx).0);
            let view = scroll.bounds();
            match item {
                Some(item) if item.size.width > px(0.0) && view.size.width > px(0.0) => {
                    let mut offset = scroll.offset();
                    if item.right() > view.right() {
                        offset.x -= item.right() - view.right();
                    } else if item.left() < view.left() {
                        offset.x += view.left() - item.left();
                    }
                    scroll.set_offset(offset);
                    seen.update(cx, |s, _| *s = Some(self.selected));
                }
                _ => window.request_animation_frame(),
            }
        }

        let marker = bounds.get(self.selected).and_then(|b| {
            let (item, track) = (b.read(cx).0, track.read(cx).0);
            let width = f32::from(item.size.width);
            if width <= 0.0 {
                return None;
            }
            let x = f32::from(item.origin.x - track.origin.x);
            let y = f32::from(item.origin.y - track.origin.y);
            let height = f32::from(item.size.height);
            let id = sub_id(&self.id, "marker");
            Some(if pill {
                let shape = if solid {
                    div().bg(t.fg).rounded_full().shadow(t.shadow_sm())
                } else {
                    div()
                        .bg(t.surface)
                        .rounded(px(t.radius - 2.0))
                        .shadow(t.shadow_sm())
                };
                glider(&id, x, width, y, height, shape)
            } else {
                let shape = div().bg(t.accent).rounded(px(2.0));
                glider(&id, x, width, y + height - 2.0, 2.0, shape)
            })
        });

        let mut row = div()
            .relative()
            .flex()
            .flex_none()
            .gap(px(if pill { 2.0 } else { 4.0 }))
            .when(pill && !solid, |d| d.p(px(3.0)).rounded(px(t.radius)).bg(t.surface_sunken))
            .when(solid, |d| {
                d.p(px(4.0))
                    .rounded_full()
                    .bg(t.surface)
                    .border_1()
                    .border_color(t.border)
                    .shadow(t.shadow_sm())
            })
            .when(!pill && !self.plain, |d| d.border_b_1().border_color(t.border))
            .child(measure(&track))
            .children(marker);
        for (i, tab) in self.tabs.into_iter().enumerate() {
            let on = i == self.selected;
            let off = tab.disabled;
            let ink = if on && solid { t.bg } else if on { t.fg } else { t.fg_muted };
            let change = self.on_change.clone();
            let ring = focus_ring(&t);
            let close = self.on_close.clone().filter(|_| tab.closable && !off);
            let (keys_change, handles, enabled) = (change.clone(), handles.clone(), enabled.clone());
            row = row.child(
                div()
                    .id(sub_id(&self.id, format!("item-{i}")))
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(6.0))
                    .h(px(if pill { 30.0 } else { 36.0 }))
                    .px(px(if solid { 16.0 } else { 12.0 }))
                    .when(solid, |d| d.rounded_full())
                    .when(!solid, |d| d.rounded(px(t.radius - 2.0)))
                    .text_size(px(13.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(ink)
                    .when(off, |d| d.opacity(0.4))
                    .when(!off, |d| {
                        // Only the chosen tab is a Tab stop; the arrows do the rest.
                        d.cursor_pointer()
                            .when(!solid || !on, |d| d.hover(|s| s.text_color(t.fg)))
                            .track_focus(&handles[i].clone().tab_index(0).tab_stop(on))
                            .focus_visible(move |s| s.shadow(ring))
                            .on_key_down(move |e: &KeyDownEvent, window, cx| {
                                let key = e.keystroke.key.as_str();
                                if let Some(to) = tab_step(key, i, &enabled) {
                                    handles[to].focus(window, cx);
                                    if let Some(change) = &keys_change {
                                        change(&to, window, cx);
                                    }
                                    cx.stop_propagation();
                                }
                            })
                    })
                    .child(measure(&bounds[i]))
                    .when_some(tab.icon, |d, name| d.child(Icon::new(name).size(15.0).color(ink)))
                    .child(tab.label)
                    .when_some(tab.badge, |d, text| d.child(count_badge(&t, text)))
                    .when_some(close, |d, close| {
                        d.child(
                            div()
                                .id(sub_id(&self.id, format!("close-{i}")))
                                .size(px(16.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.0))
                                .hover(|s| s.bg(t.border))
                                .child(Icon::new("x").size(12.0).color(t.fg_muted))
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    close(&i, window, cx);
                                }),
                        )
                    })
                    .when_some(change.filter(|_| !off), |d, change| {
                        d.on_click(move |_, window, cx| change(&i, window, cx))
                    }),
            );
        }
        let strip = if self.scrollable {
            div()
                .id(sub_id(&self.id, "strip"))
                .flex()
                .flex_1()
                .min_w_0()
                .overflow_x_scroll()
                .track_scroll(&scroll)
                .child(row)
                .into_any_element()
        } else {
            row.into_any_element()
        };
        // The outer box keeps the row from stretching across its parent.
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .when(self.scrollable, |d| d.w_full())
            .children(self.prefix)
            .child(strip)
            .children(self.suffix)
    }
}

// ---------------------------------------------------------------------------------------------
// Breadcrumbs
// ---------------------------------------------------------------------------------------------

/// The path to here. Long paths fold their middle into a menu.
#[derive(IntoElement)]
pub struct Breadcrumbs {
    id: ElementId,
    items: Vec<SharedString>,
    max: usize,
    on_select: Option<ValueHandler<usize>>,
}

impl Breadcrumbs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Breadcrumbs {
            id: id.into(),
            items: Vec::new(),
            max: 4,
            on_select: None,
        }
    }

    pub fn item(mut self, label: impl Into<SharedString>) -> Self {
        self.items.push(label.into());
        self
    }

    /// Fold when there are more than this many.
    pub fn max(mut self, max: usize) -> Self {
        self.max = max.max(3);
        self
    }

    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Breadcrumbs {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let count = self.items.len();
        // Indexes of the folded items.
        let folded = if count > self.max {
            1..count - (self.max - 2)
        } else {
            0..0
        };
        let mut row = div().flex().items_center().gap(px(2.0)).text_size(px(13.0));
        for (i, label) in self.items.iter().cloned().enumerate() {
            if folded.contains(&i) && i != folded.start {
                continue;
            }
            if i > 0 {
                row = row.child(Icon::new("chevron-right").size(13.0).color(t.fg_subtle));
            }
            if folded.contains(&i) {
                let menu_items = folded
                    .clone()
                    .map(|j| {
                        let select = self.on_select.clone();
                        MenuItem::new(self.items[j].clone()).on_select(move |window, cx| {
                            if let Some(select) = &select {
                                select(&j, window, cx);
                            }
                        })
                    })
                    .collect();
                row = row.child(
                    DropdownMenu::new(sub_id(&self.id, "more"))
                        .items(menu_items)
                        .trigger(
                            div()
                                .px(px(6.0))
                                .py(px(4.0))
                                .rounded(px(6.0))
                                .cursor_pointer()
                                .hover(|s| s.bg(t.surface_raised))
                                .child(Icon::new("ellipsis").size(15.0).color(t.fg_muted)),
                        ),
                );
                continue;
            }
            let last = i + 1 == count;
            let select = self.on_select.clone();
            row = row.child(
                div()
                    .id(sub_id(&self.id, format!("crumb-{i}")))
                    .px(px(6.0))
                    .py(px(3.0))
                    .rounded(px(6.0))
                    .text_color(if last { t.fg } else { t.fg_muted })
                    .when(last, |d| d.font_weight(FontWeight::SEMIBOLD))
                    .when(!last, |d| {
                        d.cursor_pointer()
                            .hover(|s| s.bg(t.surface_raised).text_color(t.fg))
                            .when_some(select, |d, select| {
                                d.on_click(move |_, window, cx| select(&i, window, cx))
                            })
                    })
                    .child(label),
            );
        }
        row
    }
}

// ---------------------------------------------------------------------------------------------
// Pagination
// ---------------------------------------------------------------------------------------------

/// The page numbers to show; `None` is a gap. The length stays the same while paging.
fn page_slots(page: usize, total: usize, siblings: usize) -> Vec<Option<usize>> {
    if total <= siblings * 2 + 5 {
        return (1..=total).map(Some).collect();
    }
    let edge = siblings * 2 + 3;
    let mut slots = Vec::new();
    if page <= siblings + 3 {
        slots.extend((1..=edge).map(Some));
        slots.extend([None, Some(total)]);
    } else if page + siblings + 2 >= total {
        slots.extend([Some(1), None]);
        slots.extend((total + 1 - edge..=total).map(Some));
    } else {
        slots.extend([Some(1), None]);
        slots.extend((page - siblings..=page + siblings).map(Some));
        slots.extend([None, Some(total)]);
    }
    slots
}

/// Page numbers, counted from 1, with a pill that slides to the current one.
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    page: usize,
    total: usize,
    siblings: usize,
    on_change: Option<ValueHandler<usize>>,
    compact: bool,
    disabled: bool,
}

impl Pagination {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Pagination {
            id: id.into(),
            page: 1,
            total: 1,
            siblings: 1,
            on_change: None,
            compact: false,
            disabled: false,
        }
    }

    /// Only the arrows and "page / total", for narrow places.
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// Greyed out; nothing can be clicked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn page(mut self, page: usize) -> Self {
        self.page = page;
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }

    /// Numbers shown on each side of the current one.
    pub fn siblings(mut self, siblings: usize) -> Self {
        self.siblings = siblings;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Pagination {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        const CELL: f32 = 32.0;
        const GAP: f32 = 4.0;
        let t = cx.theme().clone();
        let total = self.total.max(1);
        let page = self.page.clamp(1, total);
        let slots = page_slots(page, total, self.siblings);
        let at = slots.iter().position(|s| *s == Some(page)).unwrap_or(0);
        let arrow = |name: &'static str, icon: &'static str, to: usize, off: bool| {
            let change = self.on_change.clone();
            let off = off || self.disabled;
            Button::new(sub_id(&self.id, name))
                .icon(icon)
                .variant(ButtonVariant::Ghost)
                .tone(Tone::Neutral)
                .disabled(off)
                .when_some_handler(change, to)
        };
        let marker = glider(
            &sub_id(&self.id, "marker"),
            at as f32 * (CELL + GAP),
            CELL,
            0.0,
            CELL,
            div().bg(t.accent).rounded(px(t.radius - 2.0)),
        );
        let mut numbers = div().relative().flex().gap(px(GAP)).child(marker);
        for (slot, number) in slots.into_iter().enumerate() {
            let cell = div()
                .id(sub_id(&self.id, format!("slot-{slot}")))
                .relative()
                .size(px(CELL))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(t.radius - 2.0))
                .text_size(px(13.0));
            numbers = numbers.child(match number {
                None => cell.text_color(t.fg_subtle).child("…"),
                Some(n) => {
                    let change = self.on_change.clone().filter(|_| !self.disabled);
                    let on = n == page;
                    let ring = focus_ring(&t);
                    cell.cursor_pointer()
                        .when(!self.disabled, |d| {
                            d.tab_index(0).focus_visible(move |s| s.shadow(ring))
                        })
                        .text_color(if on { t.accent_fg } else { t.fg })
                        .when(!on, |d| d.hover(|s| s.bg(t.surface_raised)))
                        .child(n.to_string())
                        .when_some(change, |d, change| {
                            d.on_click(move |_, window, cx| change(&n, window, cx))
                        })
                }
            });
        }
        let middle = if self.compact {
            div()
                .px(px(8.0))
                .text_size(px(13.0))
                .text_color(t.fg_muted)
                .child(format!("{page} / {total}"))
        } else {
            numbers
        };
        div()
            .flex()
            .items_center()
            .gap(px(GAP))
            .when(self.disabled, |d| d.opacity(0.55))
            .child(arrow(
                "previous",
                "chevron-left",
                page.saturating_sub(1).max(1),
                page == 1,
            ))
            .child(middle)
            .child(arrow(
                "next",
                "chevron-right",
                (page + 1).min(total),
                page == total,
            ))
    }
}

trait PageClick {
    fn when_some_handler(self, change: Option<ValueHandler<usize>>, page: usize) -> Self;
}

impl PageClick for Button {
    fn when_some_handler(self, change: Option<ValueHandler<usize>>, page: usize) -> Self {
        match change {
            Some(change) => self.on_click(move |_, window, cx| change(&page, window, cx)),
            None => self,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Steps
// ---------------------------------------------------------------------------------------------

/// One stage of [`Steps`], when it needs more than a title.
#[derive(Clone)]
pub struct Step {
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<SharedString>,
    disabled: bool,
}

impl Step {
    /// A stage with this title.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Step {
            title: title.into(),
            description: None,
            icon: None,
            disabled: false,
        }
    }

    /// A line under the title.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Shown in the circle in place of the number.
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Greyed out; it cannot be clicked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Progress through numbered stages; the line between them fills as you go.
#[derive(IntoElement)]
pub struct Steps {
    id: ElementId,
    steps: Vec<Step>,
    current: usize,
    vertical: bool,
    on_change: Option<ValueHandler<usize>>,
}

impl Steps {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Steps {
            id: id.into(),
            steps: Vec::new(),
            current: 0,
            vertical: false,
            on_change: None,
        }
    }

    pub fn step(mut self, title: impl Into<SharedString>) -> Self {
        self.steps.push(Step::new(title));
        self
    }

    /// Add a stage with an icon or one that is disabled.
    pub fn item(mut self, step: Step) -> Self {
        self.steps.push(step);
        self
    }

    pub fn step_with(mut self, title: impl Into<SharedString>, description: impl Into<SharedString>) -> Self {
        self.steps.push(Step::new(title).description(description));
        self
    }

    /// The step being worked on; a value past the end means all are done.
    pub fn current(mut self, current: usize) -> Self {
        self.current = current;
        self
    }

    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Lets the user click a step.
    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Steps {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let count = self.steps.len();
        let vertical = self.vertical;
        let mut list = div()
            .flex()
            .w_full()
            .when(vertical, |d| d.flex_col())
            .when(!vertical, |d| d.items_start());
        for (i, step) in self.steps.into_iter().enumerate() {
            let Step {
                title,
                description,
                icon,
                disabled,
            } = step;
            let done = i < self.current;
            let on = i == self.current;
            let change = self.on_change.clone().filter(|_| !disabled);
            let ring = focus_ring(&t);
            let dot = div()
                .size(px(28.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(14.0))
                .border_2()
                .border_color(if done || on { t.accent } else { t.border_strong })
                .when(done, |d| d.bg(t.accent))
                .when(on, |d| d.shadow(t.glow(t.accent, 0.5)))
                .text_size(px(12.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if on { t.accent } else { t.fg_subtle })
                .map(|d| {
                    if done {
                        d.child(Icon::new("check").size(14.0).color(t.accent_fg))
                    } else if let Some(name) = icon {
                        let ink = if on { t.accent } else { t.fg_subtle };
                        d.child(Icon::new(name).size(14.0).color(ink))
                    } else {
                        d.child((i + 1).to_string())
                    }
                });
            let text = div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if done || on { t.fg } else { t.fg_muted })
                        .child(title),
                )
                .when_some(description, |d, text| {
                    d.child(div().text_size(px(11.0)).text_color(t.fg_subtle).child(text))
                });
            let head = div()
                .id(sub_id(&self.id, format!("step-{i}")))
                .flex()
                .flex_none()
                .items_center()
                .gap(px(8.0))
                .rounded(px(14.0))
                .when(disabled, |d| d.opacity(0.4))
                .child(dot)
                .child(text)
                .when_some(change, |d, change| {
                    d.cursor_pointer()
                        .tab_index(0)
                        .focus_visible(move |s| s.shadow(ring))
                        .on_click(move |_, window, cx| change(&i, window, cx))
                });

            let last = i + 1 == count;
            let line_id = sub_id(&self.id, format!("line-{i}"));
            let fill = div().rounded(px(1.0)).bg(t.accent).with_spring(
                line_id,
                motion::spring(motion::GENTLE, if done { 1.0 } else { 0.0 }),
                move |d, v| {
                    let v = v.clamp(0.0, 1.0);
                    if vertical {
                        d.w_full().h(relative(v))
                    } else {
                        d.h_full().w(relative(v))
                    }
                },
            );
            let line = (!last).then(|| {
                div()
                    .rounded(px(1.0))
                    .bg(t.border)
                    .map(|d| {
                        if vertical {
                            d.ml(px(13.0)).my(px(4.0)).w(px(2.0)).h(px(28.0))
                        } else {
                            d.flex_1().mx(px(10.0)).mt(px(13.0)).h(px(2.0))
                        }
                    })
                    .child(fill)
            });
            list = list.child(
                div()
                    .flex()
                    .when(vertical, |d| d.flex_col())
                    .when(!vertical && !last, |d| d.flex_1().items_start())
                    .child(head)
                    .children(line),
            );
        }
        list
    }
}

// ---------------------------------------------------------------------------------------------
// Sidebar
// ---------------------------------------------------------------------------------------------

type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// One row of a [`Sidebar`].
#[derive(Clone)]
pub struct NavItem {
    label: SharedString,
    icon: SharedString,
    badge: Option<SharedString>,
    section: Option<SharedString>,
    children: Vec<NavItem>,
    suffix: Option<Draw>,
    disabled: bool,
    closed: bool,
    avatar: Option<SharedString>,
    unread: bool,
    limit: Option<usize>,
}

impl NavItem {
    pub fn new(icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        NavItem {
            label: label.into(),
            icon: icon.into(),
            badge: None,
            section: None,
            children: Vec::new(),
            suffix: None,
            disabled: false,
            closed: false,
            avatar: None,
            unread: false,
            limit: None,
        }
    }

    pub fn badge(mut self, text: impl Into<SharedString>) -> Self {
        self.badge = Some(text.into());
        self
    }

    /// Put a heading above this item.
    pub fn section(mut self, title: impl Into<SharedString>) -> Self {
        self.section = Some(title.into());
        self
    }

    /// Nest an item under this one. Clicking the parent folds and unfolds them.
    pub fn child(mut self, item: NavItem) -> Self {
        self.children.push(item);
        self
    }

    /// Start with the nested items folded away.
    pub fn closed(mut self) -> Self {
        self.closed = true;
        self
    }

    /// A picture from this address in place of the icon, such as a channel or a person
    /// (used by `SideNav`).
    pub fn avatar(mut self, url: impl Into<SharedString>) -> Self {
        self.avatar = Some(url.into());
        self
    }

    /// A small dot at the end of the row for something new (used by `SideNav`).
    pub fn unread(mut self, unread: bool) -> Self {
        self.unread = unread;
        self
    }

    /// Show only the first `n` nested items, then a "Show more" row (used by `SideNav`).
    pub fn show_first(mut self, n: usize) -> Self {
        self.limit = Some(n);
        self
    }

    /// Picture, unread dot, folded at the start, and the limit of nested items shown.
    pub(crate) fn extras(&self) -> (Option<&SharedString>, bool, bool, Option<usize>) {
        (self.avatar.as_ref(), self.unread, self.closed, self.limit)
    }

    /// What a row needs: icon, label, badge and nested items.
    pub(crate) fn parts(&self) -> (&SharedString, &SharedString, Option<&SharedString>, &[NavItem]) {
        (&self.icon, &self.label, self.badge.as_ref(), &self.children)
    }

    /// Something at the right end of the row, drawn each frame.
    pub fn suffix(mut self, draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.suffix = Some(Rc::new(draw));
        self
    }

    /// Greyed out; it cannot be chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A row as it is shown: its place counting every item, and how deep it is nested.
struct NavRow {
    index: usize,
    depth: usize,
    open: bool,
    parent: bool,
    item: NavItem,
}

/// The rows to show. Every item keeps its number whether it is shown or not. Also gives the
/// row to highlight: the chosen one, or the folded parent that holds it.
fn nav_rows(
    items: Vec<NavItem>,
    toggled: &HashSet<usize>,
    narrow: bool,
    selected: usize,
) -> (Vec<NavRow>, Option<usize>) {
    fn walk(
        items: Vec<NavItem>,
        depth: usize,
        shown: bool,
        next: &mut usize,
        rows: &mut Vec<NavRow>,
        mark: &mut Option<usize>,
        toggled: &HashSet<usize>,
        narrow: bool,
        selected: usize,
    ) {
        for mut item in items {
            let index = *next;
            *next += 1;
            let children = std::mem::take(&mut item.children);
            let open = item.closed == toggled.contains(&index);
            let has_children = !children.is_empty();
            if shown {
                if index == selected {
                    *mark = Some(rows.len());
                }
                rows.push(NavRow {
                    index,
                    depth,
                    open: has_children && open,
                    parent: has_children,
                    item,
                });
            }
            let inner = shown && open && !narrow;
            let before = *next;
            let holder = shown.then(|| rows.len() - 1);
            walk(
                children, depth + 1, inner, next, rows, mark, toggled, narrow, selected,
            );
            if !inner && holder.is_some() && (before..*next).contains(&selected) {
                *mark = holder;
            }
        }
    }
    let (mut next, mut rows, mut mark) = (0, Vec::new(), None);
    walk(
        items, 0, true, &mut next, &mut rows, &mut mark, toggled, narrow, selected,
    );
    (rows, mark)
}

/// How much of a [`Sidebar`] shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SidebarMode {
    /// Icons and names.
    #[default]
    Expanded,
    /// A narrow column of icons, flush with the edge.
    Rail,
    /// A rounded bar of icons that floats away from the edges, like a dock.
    Floating,
    /// Slid away; it takes no room.
    Hidden,
}

impl SidebarMode {
    pub const ALL: [SidebarMode; 4] = [
        SidebarMode::Expanded,
        SidebarMode::Rail,
        SidebarMode::Floating,
        SidebarMode::Hidden,
    ];

    pub fn name(self) -> &'static str {
        match self {
            SidebarMode::Expanded => "Expanded",
            SidebarMode::Rail => "Rail",
            SidebarMode::Floating => "Floating",
            SidebarMode::Hidden => "Hidden",
        }
    }
}

/// Which edge a sidebar sits at.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Side {
    #[default]
    Left,
    Right,
}

/// A side menu that narrows to icons. Give it a parent with a height. Items are numbered in
/// the order they are added, nested ones right after their parent.
#[derive(IntoElement)]
pub struct Sidebar {
    id: ElementId,
    title: Option<SharedString>,
    items: Vec<NavItem>,
    selected: usize,
    collapsed: bool,
    mode: Option<SidebarMode>,
    side: Side,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    on_select: Option<ValueHandler<usize>>,
    on_toggle: Option<ValueHandler<bool>>,
}

impl Sidebar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Sidebar {
            id: id.into(),
            title: None,
            items: Vec::new(),
            selected: 0,
            collapsed: false,
            mode: None,
            side: Side::Left,
            header: None,
            footer: None,
            on_select: None,
            on_toggle: None,
        }
    }

    /// Expanded, rail, floating or hidden; the app can change it at any time and the bar glides
    /// between them. Overrides `collapsed`.
    pub fn mode(mut self, mode: SidebarMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// The edge it sits at, which decides where its border and shadow fall.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn item(mut self, item: NavItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn selected(mut self, ix: usize) -> Self {
        self.selected = ix;
        self
    }

    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Something above the items that does not scroll, such as a search box. Hidden while
    /// collapsed.
    pub fn header(mut self, element: impl IntoElement) -> Self {
        self.header = Some(element.into_any_element());
        self
    }

    /// Something pinned to the bottom, such as the signed in user. Hidden while collapsed.
    pub fn footer(mut self, element: impl IntoElement) -> Self {
        self.footer = Some(element.into_any_element());
        self
    }

    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    /// Shows the collapse button.
    pub fn on_toggle(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Sidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const ROW: f32 = 36.0;
        const HEADING: f32 = 26.0;
        const GAP: f32 = 2.0;
        const WIDE: f32 = 220.0;
        // Icons sit 12px in from the row edge in both states, so they never shift: 2*8 + 2*12 + 17.
        const NARROW: f32 = 57.0;
        let t = cx.theme().clone();
        let mode = self.mode.unwrap_or(if self.collapsed {
            SidebarMode::Rail
        } else {
            SidebarMode::Expanded
        });
        let collapsed = mode != SidebarMode::Expanded;
        let floating = mode == SidebarMode::Floating;
        let hidden = mode == SidebarMode::Hidden;
        let side = self.side;
        let shown = if collapsed { 0.0 } else { 1.0 };
        let fade = |part: String, el: Div| {
            el.with_spring(
                sub_id(&self.id, part),
                motion::spring(motion::SMOOTH, shown),
                |d, v| d.opacity(v.clamp(0.0, 1.0)),
            )
        };

        // The parents that were clicked, each the other way from how it started.
        let toggled = keyed(
            sub_id(&self.id, "toggled"),
            window,
            cx,
            HashSet::<usize>::new,
        );
        let (rows, mark) = nav_rows(self.items, toggled.read(cx), collapsed, self.selected);
        let handles: Vec<FocusHandle> = rows
            .iter()
            .map(|row| {
                window
                    .use_keyed_state(
                        sub_id(&self.id, format!("focus-{}", row.index)),
                        cx,
                        |_, cx| cx.focus_handle(),
                    )
                    .read(cx)
                    .clone()
            })
            .collect();
        let enabled: Rc<Vec<bool>> = Rc::new(rows.iter().map(|r| !r.item.disabled).collect());

        // Where the chosen row sits, so the highlight can glide there.
        let mut y = 0.0;
        for (at, row) in rows.iter().enumerate() {
            if row.item.section.is_some() {
                y += HEADING + GAP;
            }
            if Some(at) == mark {
                break;
            }
            y += ROW + GAP;
        }
        let highlight = div()
            .absolute()
            .left_0()
            .w_full()
            .h(px(ROW))
            .rounded(px(8.0))
            .bg(t.soft(Tone::Accent))
            .with_spring(
                sub_id(&self.id, "highlight"),
                motion::spring(motion::SMOOTH, y),
                |d, v| d.top(px(v)),
            );

        let mut list = div()
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(GAP))
            .when(mark.is_some(), |d| d.child(highlight));
        for (at, row) in rows.into_iter().enumerate() {
            let NavRow {
                index: i,
                depth,
                open,
                parent,
                item,
            } = row;
            if let Some(section) = item.section {
                let heading = div()
                    .px(px(12.0))
                    .whitespace_nowrap()
                    .text_size(px(10.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.fg_subtle)
                    .child(section);
                list = list.child(
                    div()
                        .h(px(HEADING))
                        .flex()
                        .items_end()
                        .pb(px(4.0))
                        .child(fade(format!("section-{i}"), heading)),
                );
            }
            let on = Some(at) == mark;
            let off = item.disabled;
            let ink = if on { t.accent } else { t.fg_muted };
            let select = self.on_select.clone();
            let label = div().flex_1().min_w_0().truncate().child(item.label.clone());
            let suffix = item
                .suffix
                .filter(|_| !collapsed)
                .map(|draw| draw(window, cx));
            let ring = focus_ring(&t);
            let (handles, enabled, fold) = (handles.clone(), enabled.clone(), toggled.clone());
            let click = toggled.clone();
            let row = div()
                .id(sub_id(&self.id, format!("row-{i}")))
                .relative()
                .h(px(ROW))
                .w_full()
                // The floating pill is narrower than the rail, so its icons need less to sit centred.
                .px(px(if floating { (NARROW - 8.0 - 18.0 - 17.0) / 2.0 } else { 12.0 }))
                .when(!collapsed, |d| d.pl(px(12.0 + 18.0 * depth as f32)))
                .flex()
                .items_center()
                .gap(px(10.0))
                .rounded(px(8.0))
                .overflow_hidden()
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if on { t.fg } else { t.fg_muted })
                .when(off, |d| d.opacity(0.4))
                .when(!off, |d| {
                    d.cursor_pointer()
                        .when(!on, |d| d.hover(|s| s.bg(t.surface_raised)))
                        .track_focus(&handles[at].clone().tab_index(0).tab_stop(true))
                        .focus_visible(move |s| s.shadow(ring))
                        // Up and Down walk the rows, Right and Left unfold and fold.
                        .on_key_down(move |e: &KeyDownEvent, window, cx| {
                            let key = e.keystroke.key.as_str();
                            let to = match key {
                                "up" => (0..at).rev().find(|&n| enabled[n]),
                                "down" => (at + 1..enabled.len()).find(|&n| enabled[n]),
                                _ => None,
                            };
                            if let Some(to) = to {
                                handles[to].focus(window, cx);
                            } else if parent && (key == "right" && !open || key == "left" && open) {
                                update(&fold, cx, |f| {
                                    if !f.remove(&i) {
                                        f.insert(i);
                                    }
                                });
                            } else {
                                return;
                            }
                            cx.stop_propagation();
                        })
                        .on_click(move |_, window, cx| {
                            if parent && !collapsed {
                                update(&click, cx, |f| {
                                    if !f.remove(&i) {
                                        f.insert(i);
                                    }
                                });
                            }
                            if let Some(select) = &select {
                                select(&i, window, cx);
                            }
                        })
                })
                .child(Icon::new(item.icon).size(17.0).color(ink))
                .child(fade(format!("label-{i}"), label))
                .when_some(item.badge.filter(|_| !collapsed), |d, text| {
                    d.child(count_badge(&t, text))
                })
                .children(suffix)
                .when(parent && !collapsed, |d| {
                    let name = if open { "chevron-down" } else { "chevron-right" };
                    d.child(Icon::new(name).size(14.0).color(t.fg_subtle))
                });
            list = list.child(if collapsed {
                Tooltip::new(sub_id(&self.id, format!("tip-{i}")), item.label)
                    .placement(Placement::Right)
                    // The floating pill: its width less 8px padding and 1px border on each side.
                    .child(div().w(px(if floating { NARROW - 8.0 - 18.0 } else { NARROW - 16.0 })).child(row))
                    .into_any_element()
            } else {
                row.into_any_element()
            });
        }

        let has_header = self.on_toggle.is_some() || self.title.is_some();
        let toggle = self.on_toggle.map(|toggle| {
            Button::new(sub_id(&self.id, "toggle"))
                .icon(if collapsed {
                    "panel-left-open"
                } else {
                    "panel-left-close"
                })
                .variant(ButtonVariant::Ghost)
                .tone(Tone::Neutral)
                .on_click(move |_, window, cx| toggle(&!collapsed, window, cx))
        });
        let header = div()
            .h(px(40.0))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.0))
            .px(px(5.0))
            .children(toggle)
            .when_some(self.title, |d, title| {
                let title = div()
                    .whitespace_nowrap()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title);
                d.child(fade("title".to_string(), title))
            });
        let extra = |element: Option<AnyElement>| {
            element
                .filter(|_| !collapsed)
                .map(|el| div().flex().flex_col().flex_none().child(el))
        };

        let width = match mode {
            SidebarMode::Expanded => WIDE,
            SidebarMode::Rail => NARROW,
            SidebarMode::Floating => NARROW - 8.0,
            SidebarMode::Hidden => 0.0,
        };
        let frame = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(8.0))
            .p(px(if hidden { 0.0 } else { 8.0 }))
            .overflow_hidden()
            .bg(t.surface)
            .text_color(t.fg)
            .when(!floating, |d| d.h_full())
            .when(!floating && !hidden, |d| {
                if side == Side::Left {
                    d.border_r_1().border_color(t.border)
                } else {
                    d.border_l_1().border_color(t.border)
                }
            })
            .when(floating, |d| {
                d.rounded(px(28.0))
                    .border_1()
                    .border_color(t.border)
                    .shadow(t.shadow_lg())
            })
            .children(has_header.then_some(header))
            .children(extra(self.header))
            .child(
                div()
                    .id(sub_id(&self.id, "items"))
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(list),
            )
            .children(extra(self.footer))
            .with_spring(
                sub_id(&self.id, "width"),
                motion::spring(motion::SMOOTH, width),
                |d, v| d.w(px(v.max(0.0))),
            );
        // A floating bar sits inside a gutter, centred on the height, and glides in from its edge.
        let gutter = if floating { 12.0 } else { 0.0 };
        div()
            .h_full()
            .flex()
            .flex_col()
            .flex_none()
            .justify_center()
            .opacity(if hidden { 0.0 } else { 1.0 })
            .child(frame)
            .with_spring(
                sub_id(&self.id, "gutter"),
                motion::spring(motion::SMOOTH, gutter),
                |d, v| d.px(px(v.max(0.0))),
            )
    }
}

// ---------------------------------------------------------------------------------------------
// Navbar
// ---------------------------------------------------------------------------------------------

/// A top bar: brand, links with a sliding underline, and your actions on the right.
#[derive(IntoElement)]
pub struct Navbar {
    id: ElementId,
    brand: Option<SharedString>,
    brand_icon: SharedString,
    links: Vec<Tab>,
    selected: usize,
    on_change: Option<ValueHandler<usize>>,
    children: Vec<AnyElement>,
}

impl Navbar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Navbar {
            id: id.into(),
            brand: None,
            brand_icon: "sparkles".into(),
            links: Vec::new(),
            selected: 0,
            on_change: None,
            children: Vec::new(),
        }
    }

    pub fn brand(mut self, name: impl Into<SharedString>) -> Self {
        self.brand = Some(name.into());
        self
    }

    pub fn brand_icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.brand_icon = icon.into();
        self
    }

    pub fn link(mut self, link: impl Into<Tab>) -> Self {
        self.links.push(link.into());
        self
    }

    pub fn selected(mut self, ix: usize) -> Self {
        self.selected = ix;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl ParentElement for Navbar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Navbar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let mut links = Tabs::new(sub_id(&self.id, "links"))
            .plain()
            .selected(self.selected);
        for link in self.links {
            links = links.tab(link);
        }
        if let Some(change) = self.on_change {
            links = links.on_change(move |i, window, cx| change(i, window, cx));
        }
        div()
            .w_full()
            .h(px(52.0))
            .flex()
            .items_center()
            .gap(px(18.0))
            .px(px(16.0))
            .rounded(px(t.radius))
            .bg(t.surface)
            .border_1()
            .border_color(t.border)
            .text_color(t.fg)
            .when_some(self.brand, |d, brand| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(Icon::new(self.brand_icon).size(18.0).color(t.accent))
                        .child(div().font_weight(FontWeight::BOLD).child(brand)),
                )
            })
            .child(links)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .justify_end()
                    .items_center()
                    .gap(px(8.0))
                    .children(self.children),
            )
    }
}

// ---------------------------------------------------------------------------------------------
// FloatingDock
// ---------------------------------------------------------------------------------------------

struct DockItem {
    icon: SharedString,
    label: SharedString,
    on_click: Option<Handler>,
}

/// An icon bar whose icons swell as the pointer passes.
#[derive(IntoElement)]
pub struct FloatingDock {
    id: ElementId,
    items: Vec<DockItem>,
}

impl FloatingDock {
    pub fn new(id: impl Into<ElementId>) -> Self {
        FloatingDock {
            id: id.into(),
            items: Vec::new(),
        }
    }

    pub fn item(mut self, icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.items.push(DockItem {
            icon: icon.into(),
            label: label.into(),
            on_click: None,
        });
        self
    }

    pub fn action(
        mut self,
        icon: impl Into<SharedString>,
        label: impl Into<SharedString>,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.items.push(DockItem {
            icon: icon.into(),
            label: label.into(),
            on_click: Some(Rc::new(f)),
        });
        self
    }
}

impl RenderOnce for FloatingDock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const BASE: f32 = 40.0;
        const BIG: f32 = 64.0;
        const REACH: f32 = 120.0;
        let t = cx.theme().clone();
        let pointer = keyed(sub_id(&self.id, "pointer"), window, cx, || None::<f32>);
        let x = *pointer.read(cx);
        let moved = pointer.clone();
        let mut row = div()
            .id(sub_id(&self.id, "row"))
            .relative()
            .flex()
            .flex_none()
            .items_end()
            .gap(px(8.0))
            .h(px(BIG + 16.0))
            .px(px(10.0))
            .pb(px(8.0))
            // The shelf is shorter than the row, so grown icons rise above it.
            .child(
                div()
                    .absolute()
                    .left_0()
                    .bottom_0()
                    .w_full()
                    .h(px(BASE + 16.0))
                    .rounded(px(18.0))
                    .bg(t.surface)
                    .border_1()
                    .border_color(t.border)
                    .shadow(t.shadow_lg()),
            )
            .on_mouse_move(move |e: &MouseMoveEvent, _, cx| {
                let x = f32::from(e.position.x);
                update(&moved, cx, |p| *p = Some(x));
            })
            .on_hover(move |over, _, cx| {
                if !*over {
                    update(&pointer, cx, |p| *p = None);
                }
            });
        for (i, item) in self.items.into_iter().enumerate() {
            let bounds = trigger_bounds(sub_id(&self.id, format!("item-{i}")), window, cx);
            let b = bounds.read(cx).0;
            let width = f32::from(b.size.width);
            let distance = x
                .filter(|_| width > 0.0)
                .map(|x| (x - f32::from(b.origin.x) - width / 2.0).abs());
            let pull = distance.map_or(0.0, |d| {
                let near = (d / REACH).min(1.0);
                (near * std::f32::consts::FRAC_PI_2).cos().powi(2)
            });
            let nearest = distance.is_some_and(|d| d <= width / 2.0 + 4.0);
            let size = BASE + (BIG - BASE) * pull;
            let click = item.on_click;
            let icon = item.icon;
            let label = item.label;
            let t2 = t.clone();
            row = row.child(
                div()
                    .id(sub_id(&self.id, format!("button-{i}")))
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(px(12.0))
                    .bg(t.surface_raised)
                    .cursor_pointer()
                    .child(measure(&bounds))
                    .when_some(click, |d, click| {
                        d.on_click(move |_, window, cx| click(window, cx))
                    })
                    .with_spring(
                        sub_id(&self.id, format!("size-{i}")),
                        motion::spring(motion::SNAPPY, size),
                        move |d, v| {
                            d.size(px(v))
                                .child(Icon::new(icon).size(v * 0.48).color(t2.fg))
                                .when(nearest, |d| {
                                    d.child(
                                        div()
                                            .absolute()
                                            .bottom(px(v + 8.0))
                                            .left(px(v / 2.0 - 70.0))
                                            .w(px(140.0))
                                            .flex()
                                            .justify_center()
                                            .child(
                                                div()
                                                    .px(px(8.0))
                                                    .py(px(3.0))
                                                    .rounded(px(6.0))
                                                    .bg(t2.fg)
                                                    .text_color(t2.bg)
                                                    .text_size(px(11.0))
                                                    .whitespace_nowrap()
                                                    .child(label),
                                            ),
                                    )
                                })
                        },
                    ),
            );
        }
        div().flex().child(row)
    }
}

// ---------------------------------------------------------------------------------------------
// Menubar
// ---------------------------------------------------------------------------------------------

/// File, Edit, View: once one menu is open, pointing at another switches to it.
#[derive(IntoElement)]
pub struct Menubar {
    id: ElementId,
    menus: Vec<(SharedString, Vec<MenuItem>)>,
}

impl Menubar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Menubar {
            id: id.into(),
            menus: Vec::new(),
        }
    }

    pub fn menu(mut self, title: impl Into<SharedString>, items: Vec<MenuItem>) -> Self {
        self.menus.push((title.into(), items));
        self
    }
}

impl RenderOnce for Menubar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let state = keyed(sub_id(&self.id, "open"), window, cx, || None::<usize>);
        let open = *state.read(cx);
        let bar = trigger_bounds(sub_id(&self.id, "bar"), window, cx);
        let keep_out = bar.read(cx).0;
        let count = self.menus.len();
        let mut row = div()
            .relative()
            .flex()
            .flex_none()
            .gap(px(2.0))
            .p(px(3.0))
            .rounded(px(t.radius))
            .bg(t.surface)
            .border_1()
            .border_color(t.border)
            .child(measure(&bar));
        let mut popups = Vec::new();
        for (i, (title, items)) in self.menus.into_iter().enumerate() {
            let bounds = trigger_bounds(sub_id(&self.id, format!("title-{i}")), window, cx);
            let on = open == Some(i);
            let (click, hover) = (state.clone(), state.clone());
            row = row.child(
                div()
                    .id(sub_id(&self.id, format!("button-{i}")))
                    .relative()
                    .px(px(12.0))
                    .py(px(4.0))
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .text_size(px(13.0))
                    .text_color(t.fg)
                    .when(on, |d| d.bg(t.surface_raised))
                    .hover(|s| s.bg(t.surface_raised))
                    .child(measure(&bounds))
                    .child(title)
                    .on_click(move |_, _, cx| {
                        update(&click, cx, |o| *o = if *o == Some(i) { None } else { Some(i) })
                    })
                    .on_hover(move |over, _, cx| {
                        if *over && hover.read(cx).is_some_and(|o| o != i) {
                            update(&hover, cx, |o| *o = Some(i));
                        }
                    }),
            );
            let close: Handler = {
                let state = state.clone();
                Rc::new(move |_, cx| update(&state, cx, |o| *o = None))
            };
            let side: SideHandler = {
                let state = state.clone();
                Rc::new(move |delta, _, cx| {
                    let next = (i as i32 + delta).rem_euclid(count as i32) as usize;
                    update(&state, cx, |o| *o = Some(next));
                })
            };
            let at = bounds.read(cx).0;
            popups.extend(menu(
                &sub_id(&self.id, format!("menu-{i}")),
                on,
                MenuAnchor::Below(at, Placement::BottomStart),
                keep_out,
                Rc::new(items),
                close,
                Some(side),
                window,
                cx,
            ));
        }
        div().flex().child(row).children(popups)
    }
}

// ---------------------------------------------------------------------------------------------
// TableOfContents
// ---------------------------------------------------------------------------------------------

/// Headings of a page, with a bar that slides to the one being read.
#[derive(IntoElement)]
pub struct TableOfContents {
    id: ElementId,
    entries: Vec<(SharedString, usize)>,
    active: usize,
    on_select: Option<ValueHandler<usize>>,
}

impl TableOfContents {
    pub fn new(id: impl Into<ElementId>) -> Self {
        TableOfContents {
            id: id.into(),
            entries: Vec::new(),
            active: 0,
            on_select: None,
        }
    }

    /// `level` 0 is a top heading, 1 is under it, and so on.
    pub fn entry(mut self, label: impl Into<SharedString>, level: usize) -> Self {
        self.entries.push((label.into(), level));
        self
    }

    pub fn active(mut self, ix: usize) -> Self {
        self.active = ix;
        self
    }

    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for TableOfContents {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        const ROW: f32 = 28.0;
        let t = cx.theme().clone();
        let marker = div()
            .absolute()
            .left_0()
            .w(px(2.0))
            .h(px(ROW))
            .bg(t.accent)
            .with_spring(
                sub_id(&self.id, "marker"),
                motion::spring(motion::SMOOTH, self.active as f32 * ROW),
                |d, v| d.top(px(v)),
            );
        let mut list = div()
            .relative()
            .flex()
            .flex_col()
            .child(div().absolute().left_0().top_0().w(px(2.0)).h_full().bg(t.border))
            .when(self.active < self.entries.len(), |d| d.child(marker));
        for (i, (label, level)) in self.entries.into_iter().enumerate() {
            let on = i == self.active;
            let select = self.on_select.clone();
            list = list.child(
                div()
                    .id(sub_id(&self.id, format!("entry-{i}")))
                    .h(px(ROW))
                    .flex()
                    .items_center()
                    .pl(px(14.0 + 12.0 * level as f32))
                    .pr(px(8.0))
                    .cursor_pointer()
                    .text_size(px(13.0))
                    .text_color(if on { t.accent } else { t.fg_muted })
                    .hover(|s| s.text_color(t.fg))
                    .child(label)
                    .when_some(select, |d, select| {
                        d.on_click(move |_, window, cx| select(&i, window, cx))
                    }),
            );
        }
        list
    }
}

// ---------------------------------------------------------------------------------------------
// BottomNav
// ---------------------------------------------------------------------------------------------

/// The tab bar at the bottom of a phone screen.
#[derive(IntoElement)]
pub struct BottomNav {
    id: ElementId,
    items: Vec<NavItem>,
    selected: usize,
    on_change: Option<ValueHandler<usize>>,
}

impl BottomNav {
    pub fn new(id: impl Into<ElementId>) -> Self {
        BottomNav {
            id: id.into(),
            items: Vec::new(),
            selected: 0,
            on_change: None,
        }
    }

    pub fn item(mut self, item: NavItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn selected(mut self, ix: usize) -> Self {
        self.selected = ix;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for BottomNav {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const PILL: f32 = 56.0;
        let t = cx.theme().clone();
        let track = trigger_bounds(sub_id(&self.id, "track"), window, cx);
        let bounds: Vec<_> = (0..self.items.len())
            .map(|i| trigger_bounds(sub_id(&self.id, format!("item-{i}")), window, cx))
            .collect();
        let marker = bounds.get(self.selected).and_then(|b| {
            let (item, track) = (b.read(cx).0, track.read(cx).0);
            let width = f32::from(item.size.width);
            if width <= 0.0 {
                return None;
            }
            let x = f32::from(item.origin.x - track.origin.x) + (width - PILL) / 2.0;
            let shape = div().bg(t.soft(Tone::Accent)).rounded(px(14.0));
            Some(glider(&sub_id(&self.id, "marker"), x, PILL, 8.0, 28.0, shape))
        });
        let mut bar = div()
            .relative()
            .w_full()
            .h(px(62.0))
            .flex()
            .bg(t.surface)
            .border_t_1()
            .border_color(t.border)
            .child(measure(&track))
            .children(marker);
        for (i, item) in self.items.into_iter().enumerate() {
            let on = i == self.selected;
            let ink = if on { t.accent } else { t.fg_subtle };
            let change = self.on_change.clone();
            let icon = div()
                .h(px(28.0))
                .flex()
                .items_center()
                .child(Icon::new(item.icon).size(19.0).color(ink));
            // The chosen icon hops up a little.
            let icon = icon.relative().with_spring(
                sub_id(&self.id, format!("hop-{i}")),
                motion::spring(motion::BOUNCY, if on { 1.0 } else { 0.0 }),
                |d, v| d.top(px(-2.0 * v)),
            );
            bar = bar.child(
                div()
                    .id(sub_id(&self.id, format!("button-{i}")))
                    .relative()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .pt(px(8.0))
                    .gap(px(2.0))
                    .cursor_pointer()
                    .child(measure(&bounds[i]))
                    .child(icon)
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(if on { t.fg } else { t.fg_subtle })
                            .child(item.label),
                    )
                    .when_some(item.badge, |d, text| {
                        d.child(
                            div()
                                .absolute()
                                .top(px(4.0))
                                .right(px(10.0))
                                .child(count_badge(&t, text)),
                        )
                    })
                    .when_some(change, |d, change| {
                        d.on_click(move |_, window, cx| change(&i, window, cx))
                    }),
            );
        }
        bar
    }
}

// ---------------------------------------------------------------------------------------------
// Burger
// ---------------------------------------------------------------------------------------------

/// Three lines that turn into a cross.
#[derive(IntoElement)]
pub struct Burger {
    id: ElementId,
    open: bool,
    on_toggle: Option<ValueHandler<bool>>,
}

impl Burger {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Burger {
            id: id.into(),
            open: false,
            on_toggle: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Burger {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.fg;
        let open = self.open;
        let toggle = self.on_toggle;
        div()
            .id(self.id.clone())
            .size(px(36.0))
            .rounded(px(8.0))
            .cursor_pointer()
            .hover(|s| s.bg(t.surface_raised))
            .when_some(toggle, |d, toggle| {
                d.on_click(move |_, window, cx| toggle(&!open, window, cx))
            })
            .with_spring(
                sub_id(&self.id, "morph"),
                motion::spring(motion::SNAPPY, if open { 1.0 } else { 0.0 }),
                move |d, v| {
                    d.child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _| {
                                let c = bounds.center();
                                // From flat lines (x, y pairs) to the two strokes of a cross.
                                let lines = [
                                    ([-9.0, -6.0, 9.0, -6.0], [-6.0, -6.0, 6.0, 6.0], 1.0),
                                    ([-9.0, 0.0, 9.0, 0.0], [0.0, 0.0, 0.0, 0.0], 1.0 - v),
                                    ([-9.0, 6.0, 9.0, 6.0], [-6.0, 6.0, 6.0, -6.0], 1.0),
                                ];
                                for (flat, cross, alpha) in lines {
                                    let at = |i: usize| px(lerp(flat[i], cross[i], v));
                                    let mut path = PathBuilder::stroke(px(2.0));
                                    path.move_to(point(c.x + at(0), c.y + at(1)));
                                    path.line_to(point(c.x + at(2), c.y + at(3)));
                                    if let Ok(path) = path.build() {
                                        window.paint_path(path, color.opacity(alpha.clamp(0.0, 1.0)));
                                    }
                                }
                            },
                        )
                        .size_full(),
                    )
                },
            )
    }
}

// ---------------------------------------------------------------------------------------------
// BackToTop
// ---------------------------------------------------------------------------------------------

/// Appears once a list is scrolled down and glides it back up. Place it as a sibling of the
/// scrolling element, inside a `.relative()` box.
#[derive(IntoElement)]
pub struct BackToTop {
    id: ElementId,
    scroll: ScrollHandle,
    threshold: f32,
}

impl BackToTop {
    pub fn new(id: impl Into<ElementId>, scroll: &ScrollHandle) -> Self {
        BackToTop {
            id: id.into(),
            scroll: scroll.clone(),
            threshold: 200.0,
        }
    }

    pub fn threshold(mut self, pixels: f32) -> Self {
        self.threshold = pixels;
        self
    }
}

impl RenderOnce for BackToTop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = -f32::from(self.scroll.offset().y) > self.threshold;
        let phase = presence(
            sub_id(&self.id, "presence"),
            shown,
            Duration::from_millis(240),
            window,
            cx,
        );
        let button = phase.map(|phase| {
            let scroll = self.scroll.clone();
            let button = Button::new(sub_id(&self.id, "button"))
                .icon("arrow-up")
                .pill()
                .on_click(move |_, window, cx| {
                    let scroll = scroll.clone();
                    let from = scroll.offset();
                    let start = Instant::now();
                    window
                        .spawn(cx, async move |cx| {
                            loop {
                                cx.background_executor().timer(Duration::from_millis(16)).await;
                                let t = (start.elapsed().as_secs_f32() / 0.35).min(1.0);
                                let left = 1.0 - motion::ease_out_cubic(t);
                                let alive = cx.update(|window, _| {
                                    scroll.set_offset(point(from.x, from.y * left));
                                    window.refresh();
                                });
                                if alive.is_err() || t >= 1.0 {
                                    break;
                                }
                            }
                        })
                        .detach();
                });
            reveal(
                sub_id(&self.id, "reveal"),
                phase,
                (0.0, 16.0),
                div().child(button),
            )
        });
        div().absolute().right(px(14.0)).bottom(px(14.0)).children(button)
    }
}
