//! Choosing from lists: dropdowns, comboboxes, trees, transfers and picture pickers.

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::Duration;

#[cfg(not(target_family = "wasm"))]
use gpui::AssetSource;
use gpui::{AnimationExt as _, ClickEvent, KeyDownEvent, ScrollHandle, Stateful, prelude::*};
use gpui_kit::component::input::{Enter, Escape, MoveDown, MoveUp};

use crate::components::button::{Button, ButtonVariant, Size};
use crate::components::inputs::{bridge, follow, frame, mini, put_text, read_line};
use crate::input::{Input, InputState};
use crate::motion::{SMOOTH, SNAPPY};
use crate::overlay::{TriggerBounds, floating, probe, trigger_bounds};
use crate::prelude::*;
use crate::presence::{Phase, presence};
use crate::state::{keyed, sub_id, update};

// ---------------------------------------------------------------------------
// Shared pieces
// ---------------------------------------------------------------------------

/// What every dropdown remembers.
#[derive(Default)]
struct Menu {
    open: bool,
    /// The row the arrow keys are on.
    highlight: Option<usize>,
    scroll: ScrollHandle,
}

const EXIT_MS: u64 = 130;

/// The floating panel under a trigger: slides open, fades out, closes on an outside click.
#[allow(clippy::too_many_arguments)]
fn dropdown(
    id: &ElementId,
    menu: &Entity<Menu>,
    area: &Entity<TriggerBounds>,
    width: f32,
    max_height: f32,
    window: &mut Window,
    cx: &mut App,
    content: impl FnOnce(&mut Window, &mut App) -> AnyElement,
) -> Option<AnyElement> {
    let open = menu.read(cx).open;
    let phase = presence(
        sub_id(id, "presence"),
        open,
        Duration::from_millis(EXIT_MS),
        window,
        cx,
    )?;
    let t = cx.theme().clone();
    let trigger = area.read(cx).0;
    let dismiss = menu.clone();
    let ms = if phase == Phase::Entering { 220 } else { EXIT_MS };
    let body = content(window, cx);
    let panel = div()
        .id(sub_id(id, "panel"))
        .w(px(width))
        .p(px(4.0))
        .rounded(px(t.radius))
        .border_1()
        .border_color(t.border_strong)
        .bg(t.surface_raised)
        .shadow(t.shadow_lg())
        .overflow_hidden()
        .text_size(px(13.0))
        .font_family(t.font_family.clone())
        .text_color(t.fg)
        .when(phase == Phase::Entering, |d| {
            d.on_mouse_down_out(move |e, _, cx| {
                // The trigger closes the panel itself.
                if !trigger.contains(&e.position) {
                    update(&dismiss, cx, |m| m.open = false);
                }
            })
        })
        .child(body)
        .with_animation(sub_id(id, phase.key()), motion::once(ms), move |el, progress| {
            let v = phase.visibility(progress);
            el.relative()
                .top(px(-8.0 * (1.0 - v)))
                .opacity(v)
                .max_h(px(max_height * v))
        });
    Some(floating(trigger, Anchor::TopLeft, Anchor::BottomLeft, 6.0, panel))
}

/// The scrolling part of a panel.
/// Pass a handle only when the arrow keys must scroll it: a new handle every frame
/// would lose the scroll position.
fn scroller(id: ElementId, max_height: f32, scroll: Option<&ScrollHandle>) -> Stateful<gpui::Div> {
    div()
        .id(id)
        .flex()
        .flex_col()
        .gap(px(2.0))
        .max_h(px(max_height))
        .overflow_y_scroll()
        .when_some(scroll, |d, handle| d.track_scroll(handle))
}

/// One selectable row. The chosen one is marked by its tint only.
fn option_row(id: ElementId, t: &Theme, selected: bool, highlighted: bool) -> Stateful<gpui::Div> {
    let plain = t.fg.opacity(0.07);
    let tint = t.soft(Tone::Accent);
    let tint_hover = t.accent.opacity(0.26);
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.0))
        .min_h(px(30.0))
        .px(px(9.0))
        .py(px(4.0))
        .rounded(px(t.radius - 4.0))
        .cursor_pointer()
        .when(highlighted, |d| d.bg(plain))
        .when(selected, |d| d.bg(if highlighted { tint_hover } else { tint }))
        .hover(move |s| s.bg(if selected { tint_hover } else { plain }))
}

fn chevron(id: ElementId, t: &Theme, open: bool) -> impl IntoElement + use<> {
    let color = t.fg_muted;
    div().flex_none().with_spring(
        id,
        motion::spring(SNAPPY, if open { 1.0 } else { 0.0 }),
        move |el, v| el.child(Icon::new("chevron-down").size(15.0).color(color).rotate(0.5 * v)),
    )
}

fn empty_row(t: &Theme, text: impl Into<SharedString>) -> gpui::Div {
    div()
        .px(px(9.0))
        .py(px(8.0))
        .text_color(t.fg_subtle)
        .child(text.into())
}

/// The options whose label contains `query`, which is already lower case.
fn matching(options: &[SelectOption], query: &str) -> Vec<usize> {
    options
        .iter()
        .enumerate()
        .filter(|(_, o)| query.is_empty() || o.label.to_lowercase().contains(query))
        .map(|(i, _)| i)
        .collect()
}

/// The group heading above the row at `at`, when a new group starts there.
fn heading(options: &[SelectOption], shown: &[usize], at: usize) -> Option<SharedString> {
    let group = options[shown[at]].group.clone()?;
    (at == 0 || options[shown[at - 1]].group.as_ref() != Some(&group)).then_some(group)
}

/// Where the row at `at` sits among the children of its list, headings included.
fn child_of(options: &[SelectOption], shown: &[usize], at: usize) -> usize {
    at + (0..=at).filter(|&i| heading(options, shown, i).is_some()).count()
}

fn group_row(t: &Theme, name: SharedString) -> gpui::Div {
    div()
        .flex_none()
        .px(px(9.0))
        .pt(px(8.0))
        .pb(px(3.0))
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.fg_subtle)
        .child(name)
}

/// The search box at the top of a panel: its state and the lower case query.
fn search_box(
    id: &ElementId,
    menu: &Entity<Menu>,
    window: &mut Window,
    cx: &mut App,
) -> (Entity<InputState>, String) {
    let state = crate::input::text_state(sub_id(id, "search"), "Search...", window, cx);
    let events = bridge(sub_id(id, "search-events"), &state, read_line, window, cx);
    let typed: ValueHandler<SharedString> = {
        let menu = menu.clone();
        Rc::new(move |_, _, cx| {
            update(&menu, cx, |m| {
                m.highlight = None;
                m.scroll.scroll_to_item(0);
            })
        })
    };
    events.update(cx, |b, _| b.change = Some(typed));
    let query = state.read(cx).value().to_lowercase();
    (state, query)
}

/// Empty the search box and put the cursor in it, as a panel opens.
fn start_search(state: &Entity<InputState>, window: &mut Window, cx: &mut App) {
    state.update(cx, |s, cx| {
        s.set_value("", window, cx);
        s.focus(window, cx);
    });
}

fn search_row(t: &Theme, state: &Entity<InputState>) -> gpui::Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .px(px(9.0))
        .h(px(34.0))
        .mb(px(4.0))
        .border_b_1()
        .border_color(t.border)
        .child(Icon::new("search").size(14.0).color(t.fg_subtle))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(Input::new(state).appearance(false).bordered(false)),
        )
}

/// Move the highlight by one row, wrapping and skipping disabled rows.
fn step(
    current: Option<usize>,
    delta: isize,
    count: usize,
    enabled: impl Fn(usize) -> bool,
) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let count_i = count as isize;
    let start = match current {
        Some(i) => i as isize,
        None if delta > 0 => -1,
        None => 0,
    };
    (1..=count_i)
        .map(|n| (start + delta * n).rem_euclid(count_i) as usize)
        .find(|i| enabled(*i))
}

fn focus_of(id: ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

fn caption(t: &Theme, text: SharedString) -> gpui::Div {
    div()
        .text_size(px(12.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.fg_muted)
        .child(text)
}

// ---------------------------------------------------------------------------
// Options
// ---------------------------------------------------------------------------

/// One choice of a select, combobox or list.
#[derive(Clone, Debug)]
pub struct SelectOption {
    pub label: SharedString,
    pub icon: Option<SharedString>,
    pub detail: Option<SharedString>,
    pub disabled: bool,
    /// The heading this option is listed under.
    pub group: Option<SharedString>,
}

impl SelectOption {
    pub fn new(label: impl Into<SharedString>) -> Self {
        SelectOption {
            label: label.into(),
            icon: None,
            detail: None,
            disabled: false,
            group: None,
        }
    }

    /// Put under a heading. Keep the options of one group next to each other.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Small text at the right end of the row.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

impl From<&'static str> for SelectOption {
    fn from(label: &'static str) -> Self {
        SelectOption::new(label)
    }
}

impl From<SharedString> for SelectOption {
    fn from(label: SharedString) -> Self {
        SelectOption::new(label)
    }
}

fn into_options<O: Into<SelectOption>>(options: impl IntoIterator<Item = O>) -> Rc<Vec<SelectOption>> {
    Rc::new(options.into_iter().map(Into::into).collect())
}

fn option_content(t: &Theme, option: &SelectOption) -> [Option<AnyElement>; 3] {
    [
        option
            .icon
            .clone()
            .map(|icon| Icon::new(icon).size(14.0).color(t.fg_muted).into_any_element()),
        Some(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(option.label.clone())
                .into_any_element(),
        ),
        option.detail.clone().map(|detail| {
            div()
                .text_size(px(11.0))
                .text_color(t.fg_subtle)
                .child(detail)
                .into_any_element()
        }),
    ]
}

// ---------------------------------------------------------------------------
// Select
// ---------------------------------------------------------------------------

/// A dropdown. Arrows move, enter picks, escape closes.
#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    options: Rc<Vec<SelectOption>>,
    selected: Option<usize>,
    label: Option<SharedString>,
    placeholder: SharedString,
    width: f32,
    disabled: bool,
    searchable: bool,
    clearable: bool,
    empty_text: Option<SharedString>,
    on_change: Option<ValueHandler<usize>>,
    on_clear: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl Select {
    pub fn new<O: Into<SelectOption>>(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = O>,
    ) -> Self {
        Select {
            id: id.into(),
            options: into_options(options),
            selected: None,
            label: None,
            placeholder: "Select...".into(),
            width: 220.0,
            disabled: false,
            searchable: false,
            clearable: false,
            empty_text: None,
            on_change: None,
            on_clear: None,
        }
    }

    /// Greyed out; it does not open.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A search box at the top of the panel that filters the options.
    pub fn searchable(mut self) -> Self {
        self.searchable = true;
        self
    }

    /// An x that empties the choice; it calls [`Self::on_clear`].
    pub fn clearable(mut self) -> Self {
        self.clearable = true;
        self
    }

    /// What the panel says when there is nothing to show.
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = Some(text.into());
        self
    }

    /// The clear button was pressed: set the selection to `None`.
    pub fn on_clear(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(f));
        self
    }

    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let menu = keyed(sub_id(&id, "menu"), window, cx, Menu::default);
        let area = trigger_bounds(sub_id(&id, "area"), window, cx);
        let focus = focus_of(sub_id(&id, "focus"), window, cx)
            .tab_index(0)
            .tab_stop(true);
        let disabled = self.disabled;
        if disabled && menu.read(cx).open {
            menu.update(cx, |m, _| m.open = false);
        }
        let (open, highlight, scroll) = {
            let m = menu.read(cx);
            (m.open, m.highlight, m.scroll.clone())
        };
        let search = self.searchable.then(|| search_box(&id, &menu, window, cx));
        let (search, query) = match search {
            Some((state, query)) => (Some(state), query),
            None => (None, String::new()),
        };
        let options = self.options;
        let shown: Rc<Vec<usize>> = Rc::new(matching(&options, &query));
        // While searching, the first match is ready for enter.
        let highlight = highlight
            .filter(|i| shown.contains(i))
            .or_else(|| {
                (!query.is_empty())
                    .then(|| shown.iter().copied().find(|&i| !options[i].disabled))
                    .flatten()
            });
        let selected = self.selected;
        let on_change = self.on_change;

        let pick: Rc<dyn Fn(usize, &mut Window, &mut App)> = {
            let (menu, options) = (menu.clone(), options.clone());
            let back = search.is_some().then(|| focus.clone());
            Rc::new(move |i, window, cx| {
                if options.get(i).is_none_or(|o| o.disabled) {
                    return;
                }
                update(&menu, cx, |m| m.open = false);
                if let Some(focus) = &back {
                    window.focus(focus, cx);
                }
                if let Some(on_change) = &on_change {
                    on_change(&i, window, cx);
                }
            })
        };

        let current = selected.and_then(|i| options.get(i));
        let value = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(8.0))
            .children(
                current
                    .and_then(|o| o.icon.clone())
                    .map(|icon| Icon::new(icon).size(14.0).color(t.fg_muted)),
            )
            .child(
                div()
                    .truncate()
                    .when(current.is_none(), |d| d.text_color(t.fg_subtle))
                    .child(current.map_or(self.placeholder, |o| o.label.clone())),
            );
        let clear = (self.clearable && current.is_some() && !disabled).then(|| {
            let on_clear = self.on_clear.clone();
            mini(sub_id(&id, "clear"), "x", &t, move |window, cx| {
                if let Some(f) = &on_clear {
                    f(window, cx);
                }
            })
        });

        let click = (menu.clone(), pick.clone(), search.clone());
        let keys = (
            menu.clone(),
            options.clone(),
            shown.clone(),
            scroll.clone(),
            search.clone(),
        );
        let trigger = div()
            .id(sub_id(&id, "trigger"))
            .relative()
            .flex()
            .items_center()
            .gap(px(8.0))
            .w_full()
            .h(px(36.0))
            .px(px(12.0))
            .child(probe(&area))
            .child(value)
            .children(clear)
            .child(chevron(sub_id(&id, "chevron"), &t, open))
            .when(!disabled, |d| {
                d.cursor_pointer()
                    .track_focus(&focus)
                    .on_click(move |e: &ClickEvent, window, cx| {
                        let (menu, pick, search) = &click;
                        let (open, highlight) = {
                            let m = menu.read(cx);
                            (m.open, m.highlight)
                        };
                        if open && e.is_keyboard() {
                            if let Some(i) = highlight {
                                pick(i, window, cx);
                            }
                            update(menu, cx, |m| m.open = false);
                        } else {
                            update(menu, cx, |m| {
                                m.open = !open;
                                m.highlight = selected;
                            });
                            if let Some(search) = search.as_ref().filter(|_| !open) {
                                start_search(search, window, cx);
                            }
                        }
                    })
                    .on_key_down(move |e: &KeyDownEvent, window, cx| {
                        let (menu, options, shown, scroll, search) = &keys;
                        let delta = match e.keystroke.key.as_str() {
                            "down" => 1,
                            "up" => -1,
                            "escape" | "tab" => {
                                if menu.read(cx).open {
                                    update(menu, cx, |m| m.open = false);
                                    cx.stop_propagation();
                                }
                                return;
                            }
                            _ => return,
                        };
                        cx.stop_propagation();
                        let (open, highlight) = {
                            let m = menu.read(cx);
                            (m.open, m.highlight)
                        };
                        let next = if open {
                            let at = highlight.and_then(|i| shown.iter().position(|&s| s == i));
                            step(at, delta, shown.len(), |at| !options[shown[at]].disabled)
                                .map(|at| shown[at])
                        } else {
                            selected
                        };
                        if let Some(at) = next.and_then(|i| shown.iter().position(|&s| s == i)) {
                            scroll.scroll_to_item(child_of(options, shown, at));
                        }
                        update(menu, cx, |m| {
                            m.open = true;
                            m.highlight = next;
                        });
                        if let Some(search) = search.as_ref().filter(|_| !open) {
                            start_search(search, window, cx);
                        }
                    })
            });

        let empty_text = self.empty_text;
        let max_height = if search.is_some() { 310.0 } else { 270.0 };
        let popup = dropdown(&id, &menu, &area, self.width, max_height, window, cx, |_, _| {
            let mut list = scroller(sub_id(&id, "list"), 260.0, Some(&scroll));
            if shown.is_empty() {
                let text = empty_text.unwrap_or_else(|| {
                    if options.is_empty() { "No options" } else { "No matches" }.into()
                });
                list = list.child(empty_row(&t, text));
            }
            for (at, &i) in shown.iter().enumerate() {
                let option = &options[i];
                if let Some(name) = heading(&options, &shown, at) {
                    list = list.child(group_row(&t, name));
                }
                let pick = pick.clone();
                let row = option_row(
                    sub_id(&id, format!("opt-{i}")),
                    &t,
                    selected == Some(i),
                    highlight == Some(i),
                )
                .children(option_content(&t, option).into_iter().flatten())
                .when(option.disabled, |d| d.opacity(0.4).cursor_not_allowed())
                .on_click(move |_, window, cx| pick(i, window, cx));
                list = list.child(row);
            }
            let Some(search) = search else {
                return list.into_any_element();
            };
            let mover = |delta: isize| {
                let (menu, shown, options, scroll) =
                    (menu.clone(), shown.clone(), options.clone(), scroll.clone());
                move |cx: &mut App| {
                    let at = highlight.and_then(|i| shown.iter().position(|&s| s == i));
                    let next = step(at, delta, shown.len(), |at| !options[shown[at]].disabled);
                    if let Some(at) = next {
                        scroll.scroll_to_item(child_of(&options, &shown, at));
                        let i = shown[at];
                        update(&menu, cx, |m| m.highlight = Some(i));
                    }
                    cx.stop_propagation();
                }
            };
            let (down, up) = (mover(1), mover(-1));
            let enter = pick.clone();
            let (escape, back) = (menu.clone(), focus.clone());
            div()
                .flex()
                .flex_col()
                .capture_action(move |_: &MoveDown, _, cx| down(cx))
                .capture_action(move |_: &MoveUp, _, cx| up(cx))
                .capture_action(move |_: &Enter, window, cx| {
                    cx.stop_propagation();
                    if let Some(i) = highlight {
                        enter(i, window, cx);
                    }
                })
                .capture_action(move |_: &Escape, window, cx| {
                    cx.stop_propagation();
                    update(&escape, cx, |m| m.open = false);
                    window.focus(&back, cx);
                })
                .child(search_row(&t, &search))
                .child(list)
                .into_any_element()
        });

        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(5.0))
            .w(px(self.width))
            .when(disabled, |d| d.opacity(0.5))
            .children(self.label.map(|l| caption(&t, l)))
            .child(frame(
                sub_id(&id, "frame"),
                &t,
                !disabled && (open || focus.is_focused(window)),
                false,
                trigger,
            ))
            .children(popup)
    }
}

// ---------------------------------------------------------------------------
// MultiSelect
// ---------------------------------------------------------------------------

/// A dropdown that keeps several choices, shown as chips.
#[derive(IntoElement)]
pub struct MultiSelect {
    id: ElementId,
    options: Rc<Vec<SelectOption>>,
    selected: Vec<usize>,
    placeholder: SharedString,
    width: f32,
    disabled: bool,
    searchable: bool,
    clearable: bool,
    empty_text: Option<SharedString>,
    on_change: Option<ValueHandler<Vec<usize>>>,
}

impl MultiSelect {
    pub fn new<O: Into<SelectOption>>(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = O>,
    ) -> Self {
        MultiSelect {
            id: id.into(),
            options: into_options(options),
            selected: Vec::new(),
            placeholder: "Select...".into(),
            width: 280.0,
            disabled: false,
            searchable: false,
            clearable: false,
            empty_text: None,
            on_change: None,
        }
    }

    /// Greyed out; it does not open and the chips stay.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A search box at the top of the panel that filters the options.
    pub fn searchable(mut self) -> Self {
        self.searchable = true;
        self
    }

    /// An x in the field that removes every choice.
    pub fn clearable(mut self) -> Self {
        self.clearable = true;
        self
    }

    /// What the panel says when there is nothing to show.
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = Some(text.into());
        self
    }

    pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self {
        self.selected = selected.into_iter().collect();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

/// `list` with `item` added, or removed if it was there.
fn toggled(list: &[usize], item: usize) -> Vec<usize> {
    let mut next = list.to_vec();
    match next.iter().position(|i| *i == item) {
        Some(at) => {
            next.remove(at);
        }
        None => next.push(item),
    }
    next
}

impl RenderOnce for MultiSelect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let menu = keyed(sub_id(&id, "menu"), window, cx, Menu::default);
        let area = trigger_bounds(sub_id(&id, "area"), window, cx);
        let focus = focus_of(sub_id(&id, "focus"), window, cx)
            .tab_index(0)
            .tab_stop(true);
        let disabled_all = self.disabled;
        if disabled_all && menu.read(cx).open {
            menu.update(cx, |m, _| m.open = false);
        }
        let (open, highlight, scroll) = {
            let m = menu.read(cx);
            (m.open, m.highlight, m.scroll.clone())
        };
        let search = self.searchable.then(|| search_box(&id, &menu, window, cx));
        let (search, query) = match search {
            Some((state, query)) => (Some(state), query),
            None => (None, String::new()),
        };
        let options = self.options;
        let shown: Rc<Vec<usize>> = Rc::new(matching(&options, &query));
        // While searching, the first match is ready for enter.
        let highlight = highlight.filter(|i| shown.contains(i)).or_else(|| {
            (!query.is_empty())
                .then(|| shown.iter().copied().find(|&i| !options[i].disabled))
                .flatten()
        });
        let selected = Rc::new(self.selected);
        let on_change = self.on_change;
        let change: Rc<dyn Fn(Vec<usize>, &mut Window, &mut App)> = Rc::new(move |next, window, cx| {
            if let Some(on_change) = &on_change {
                on_change(&next, window, cx);
            }
        });

        let mut chips = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(4.0));
        if selected.is_empty() {
            chips = chips.child(div().px(px(6.0)).text_color(t.fg_subtle).child(self.placeholder));
        }
        for &i in selected.iter() {
            let Some(option) = options.get(i) else {
                continue;
            };
            let (change, selected) = (change.clone(), selected.clone());
            let chip = div()
                .flex()
                .items_center()
                .gap(px(2.0))
                .h(px(24.0))
                .pl(px(9.0))
                .pr(px(2.0))
                .rounded(px(12.0))
                .bg(t.soft(Tone::Accent))
                .text_size(px(12.0))
                .child(option.label.clone())
                .map(|chip| {
                    if disabled_all {
                        return chip.pr(px(9.0));
                    }
                    chip.child(mini(
                        sub_id(&id, format!("chip-x-{i}")),
                        "x",
                        &t,
                        move |window, cx| change(toggled(&selected, i), window, cx),
                    ))
                });
            chips = chips.child(motion::enter(
                sub_id(&id, format!("chip-{i}")),
                (-8.0, 0.0),
                220,
                chip,
            ));
        }

        let clear = (self.clearable && !selected.is_empty() && !disabled_all).then(|| {
            let change = change.clone();
            mini(sub_id(&id, "clear"), "x", &t, move |window, cx| {
                change(Vec::new(), window, cx)
            })
        });
        let click = (menu.clone(), change.clone(), selected.clone(), search.clone());
        let keys = (
            menu.clone(),
            options.clone(),
            shown.clone(),
            scroll.clone(),
            search.clone(),
        );
        let trigger = div()
            .id(sub_id(&id, "trigger"))
            .relative()
            .flex()
            .items_center()
            .gap(px(6.0))
            .w_full()
            .min_h(px(36.0))
            .p(px(5.0))
            .pr(px(10.0))
            .child(probe(&area))
            .child(chips)
            .children(clear)
            .child(chevron(sub_id(&id, "chevron"), &t, open))
            .when(!disabled_all, |d| {
                d.cursor_pointer()
                    .track_focus(&focus)
                    .on_click(move |e: &ClickEvent, window, cx| {
                        let (menu, change, selected, search) = &click;
                        let (open, highlight) = {
                            let m = menu.read(cx);
                            (m.open, m.highlight)
                        };
                        if open && e.is_keyboard() {
                            if let Some(i) = highlight {
                                change(toggled(selected, i), window, cx);
                            }
                        } else {
                            update(menu, cx, |m| {
                                m.open = !open;
                                m.highlight = None;
                            });
                            if let Some(search) = search.as_ref().filter(|_| !open) {
                                start_search(search, window, cx);
                            }
                        }
                    })
                    .on_key_down(move |e: &KeyDownEvent, window, cx| {
                        let (menu, options, shown, scroll, search) = &keys;
                        let delta = match e.keystroke.key.as_str() {
                            "down" => 1,
                            "up" => -1,
                            "escape" | "tab" => {
                                if menu.read(cx).open {
                                    update(menu, cx, |m| m.open = false);
                                    cx.stop_propagation();
                                }
                                return;
                            }
                            _ => return,
                        };
                        cx.stop_propagation();
                        let (open, highlight) = {
                            let m = menu.read(cx);
                            (m.open, m.highlight)
                        };
                        let at = highlight.and_then(|i| shown.iter().position(|&s| s == i));
                        let next = step(at, delta, shown.len(), |at| !options[shown[at]].disabled);
                        if let Some(at) = next {
                            scroll.scroll_to_item(child_of(options, shown, at));
                        }
                        let next = next.map(|at| shown[at]);
                        update(menu, cx, |m| {
                            m.open = true;
                            m.highlight = next;
                        });
                        if let Some(search) = search.as_ref().filter(|_| !open) {
                            start_search(search, window, cx);
                        }
                    })
            });

        let empty_text = self.empty_text;
        let max_height = if search.is_some() { 350.0 } else { 310.0 };
        let popup = dropdown(&id, &menu, &area, self.width, max_height, window, cx, |_, _| {
            let mut list = scroller(sub_id(&id, "list"), 250.0, Some(&scroll));
            if shown.is_empty() {
                let text = empty_text.unwrap_or_else(|| {
                    if options.is_empty() { "No options" } else { "No matches" }.into()
                });
                list = list.child(empty_row(&t, text));
            }
            for (at, &i) in shown.iter().enumerate() {
                let option = &options[i];
                if let Some(name) = heading(&options, &shown, at) {
                    list = list.child(group_row(&t, name));
                }
                let (change, selected) = (change.clone(), selected.clone());
                let disabled = option.disabled;
                let row = option_row(
                    sub_id(&id, format!("opt-{i}")),
                    &t,
                    selected.contains(&i),
                    highlight == Some(i),
                )
                .children(option_content(&t, option).into_iter().flatten())
                .when(disabled, |d| d.opacity(0.4).cursor_not_allowed())
                .on_click(move |_, window, cx| {
                    if !disabled {
                        change(toggled(&selected, i), window, cx);
                    }
                });
                list = list.child(row);
            }
            let all: Vec<usize> = (0..options.len()).filter(|i| !options[*i].disabled).collect();
            let footer = |part: &str, label: &'static str, next: Vec<usize>| {
                let change = change.clone();
                Button::new(sub_id(&id, part))
                    .label(label)
                    .variant(ButtonVariant::Ghost)
                    .size(Size::Sm)
                    .on_click(move |_, window, cx| change(next.clone(), window, cx))
            };
            let mover = |delta: isize| {
                let (menu, shown, options, scroll) =
                    (menu.clone(), shown.clone(), options.clone(), scroll.clone());
                move |cx: &mut App| {
                    let at = highlight.and_then(|i| shown.iter().position(|&s| s == i));
                    let next = step(at, delta, shown.len(), |at| !options[shown[at]].disabled);
                    if let Some(at) = next {
                        scroll.scroll_to_item(child_of(&options, &shown, at));
                        let i = shown[at];
                        update(&menu, cx, |m| m.highlight = Some(i));
                    }
                    cx.stop_propagation();
                }
            };
            let (down, up) = (mover(1), mover(-1));
            let enter = (change.clone(), selected.clone());
            let (escape, back) = (menu.clone(), focus.clone());
            div()
                .flex()
                .flex_col()
                .when_some(search, |d, search| {
                    d.capture_action(move |_: &MoveDown, _, cx| down(cx))
                        .capture_action(move |_: &MoveUp, _, cx| up(cx))
                        .capture_action(move |_: &Enter, window, cx| {
                            cx.stop_propagation();
                            let (change, selected) = &enter;
                            if let Some(i) = highlight {
                                change(toggled(selected, i), window, cx);
                            }
                        })
                        .capture_action(move |_: &Escape, window, cx| {
                            cx.stop_propagation();
                            update(&escape, cx, |m| m.open = false);
                            window.focus(&back, cx);
                        })
                        .child(search_row(&t, &search))
                })
                .child(list)
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .pt(px(4.0))
                        .mt(px(4.0))
                        .border_t_1()
                        .border_color(t.border)
                        .child(footer("all", "Select all", all))
                        .child(footer("none", "Clear", Vec::new())),
                )
                .into_any_element()
        });

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(self.width))
            .when(disabled_all, |d| d.opacity(0.5))
            .child(frame(
                sub_id(&id, "frame"),
                &t,
                !disabled_all && (open || focus.is_focused(window)),
                false,
                trigger,
            ))
            .children(popup)
    }
}

// ---------------------------------------------------------------------------
// Combobox
// ---------------------------------------------------------------------------

/// A field that filters its options while you type. Also the autocomplete:
/// `on_input` reports free text that matches nothing.
#[derive(IntoElement)]
pub struct Combobox {
    id: ElementId,
    options: Rc<Vec<SelectOption>>,
    default_selected: Option<usize>,
    selected: Option<Option<usize>>,
    placeholder: SharedString,
    width: f32,
    disabled: bool,
    loading: bool,
    unfiltered: bool,
    empty_text: Option<SharedString>,
    footer: Option<(SharedString, ValueHandler<SharedString>)>,
    on_change: Option<ValueHandler<usize>>,
    on_input: Option<ValueHandler<SharedString>>,
}

impl Combobox {
    pub fn new<O: Into<SelectOption>>(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = O>,
    ) -> Self {
        Combobox {
            id: id.into(),
            options: into_options(options),
            default_selected: None,
            selected: None,
            placeholder: "Type to search...".into(),
            width: 240.0,
            disabled: false,
            loading: false,
            unfiltered: false,
            empty_text: None,
            footer: None,
            on_change: None,
            on_input: None,
        }
    }

    pub fn default_selected(mut self, selected: usize) -> Self {
        self.default_selected = Some(selected);
        self
    }

    /// Set from the app: the box takes this choice whenever it changes between renders.
    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Greyed out; it cannot be typed in or opened.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A spinner row in the panel while the app fetches options.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Show every option as given: for options the app already filtered from [`Self::on_input`].
    pub fn unfiltered(mut self) -> Self {
        self.unfiltered = true;
        self
    }

    /// What the panel says when nothing matches.
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = Some(text.into());
        self
    }

    /// An action under the list, e.g. "Create new"; it receives the typed text.
    pub fn footer(
        mut self,
        label: impl Into<SharedString>,
        f: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.footer = Some((label.into(), Rc::new(f)));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// An option was picked.
    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// The text was edited.
    pub fn on_input(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_input = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let options = self.options;
        let menu = keyed(sub_id(&id, "menu"), window, cx, Menu::default);
        let area = trigger_bounds(sub_id(&id, "area"), window, cx);
        let default_selected = self.selected.unwrap_or(self.default_selected);
        let chosen = keyed(sub_id(&id, "chosen"), window, cx, move || default_selected);
        let initial = default_selected
            .and_then(|i| options.get(i))
            .map(|o| o.label.clone())
            .unwrap_or_default();
        let placeholder = self.placeholder;
        let state = window.use_keyed_state(sub_id(&id, "text"), cx, move |window, cx| {
            InputState::new(window, cx)
                .placeholder(placeholder)
                .default_value(initial)
        });
        if let Some(next) = follow(sub_id(&id, "controlled"), &self.selected, window, cx) {
            chosen.update(cx, |c, _| *c = next);
            let label = next
                .and_then(|i| options.get(i))
                .map(|o| o.label.clone())
                .unwrap_or_default();
            put_text(&state, label, window, cx);
        }
        let disabled = self.disabled;
        if disabled && menu.read(cx).open {
            menu.update(cx, |m, _| m.open = false);
        }
        let events = bridge(sub_id(&id, "events"), &state, read_line, window, cx);
        let on_input = self.on_input;
        let typed: ValueHandler<SharedString> = {
            let menu = menu.clone();
            Rc::new(move |text, window, cx| {
                update(&menu, cx, |m| {
                    m.open = true;
                    m.highlight = None;
                    m.scroll.scroll_to_item(0);
                });
                if let Some(on_input) = &on_input {
                    on_input(text, window, cx);
                }
            })
        };
        let focus_open: ValueHandler<SharedString> = {
            let menu = menu.clone();
            Rc::new(move |_, _, cx| update(&menu, cx, |m| m.open = true))
        };
        events.update(cx, |b, _| {
            b.change = Some(typed);
            b.focus = Some(focus_open);
        });

        let text = state.read(cx).value();
        let focused = gpui::Focusable::focus_handle(&state, cx).is_focused(window);
        let selected = *chosen.read(cx);
        // The picked label in the box is not a search.
        let showing_choice = selected
            .and_then(|i| options.get(i))
            .is_some_and(|o| o.label == text);
        let query = if showing_choice || self.unfiltered {
            String::new()
        } else {
            text.to_lowercase()
        };
        let matches: Rc<Vec<usize>> = Rc::new(matching(&options, &query));
        let (open, highlight, scroll) = {
            let m = menu.read(cx);
            (m.open, m.highlight, m.scroll.clone())
        };
        // A position in `matches`, not in `options`.
        let highlight = highlight.unwrap_or(0).min(matches.len().saturating_sub(1));

        let on_change = self.on_change;
        let pick: Rc<dyn Fn(usize, &mut Window, &mut App)> = {
            let (menu, chosen, state, options) =
                (menu.clone(), chosen.clone(), state.clone(), options.clone());
            Rc::new(move |i, window, cx| {
                let Some(option) = options.get(i).filter(|o| !o.disabled) else {
                    return;
                };
                let label = option.label.clone();
                // Not refocusing: a fresh focus event would open the list again.
                state.update(cx, |s, cx| s.set_value(label, window, cx));
                update(&chosen, cx, |c| *c = Some(i));
                update(&menu, cx, |m| m.open = false);
                if let Some(on_change) = &on_change {
                    on_change(&i, window, cx);
                }
            })
        };

        let mover = |delta: isize| {
            let (menu, matches, options, scroll) =
                (menu.clone(), matches.clone(), options.clone(), scroll.clone());
            move |cx: &mut App| {
                let next = if menu.read(cx).open {
                    step(Some(highlight), delta, matches.len(), |at| {
                        !options[matches[at]].disabled
                    })
                } else {
                    Some(highlight)
                };
                if let Some(at) = next {
                    scroll.scroll_to_item(child_of(&options, &matches, at));
                }
                update(&menu, cx, |m| {
                    m.open = true;
                    m.highlight = next;
                });
                cx.stop_propagation();
            }
        };
        let (down, up) = (mover(1), mover(-1));
        let enter = (menu.clone(), matches.clone(), pick.clone());
        let escape = menu.clone();
        let reopen = menu.clone();

        let trigger = div()
            .id(sub_id(&id, "trigger"))
            .relative()
            .flex()
            .items_center()
            .w_full()
            .h(px(36.0))
            .pr(px(10.0))
            .child(probe(&area))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        Input::new(&state)
                            .appearance(false)
                            .bordered(false)
                            .disabled(disabled),
                    ),
            )
            .child(chevron(sub_id(&id, "chevron"), &t, open))
            .when(!disabled, |d| {
                d.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    update(&reopen, cx, |m| m.open = true)
                })
            });

        let (loading, empty_text) = (self.loading, self.empty_text);
        let footer = self.footer;
        let max_height = if footer.is_some() { 310.0 } else { 270.0 };
        let popup = dropdown(&id, &menu, &area, self.width, max_height, window, cx, |_, _| {
            let mut list = scroller(sub_id(&id, "list"), 260.0, Some(&scroll));
            if loading {
                list = list.child(
                    empty_row(&t, "Loading...")
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(Icon::new("loader-circle").size(14.0).color(t.fg_muted).spin()),
                );
            } else if matches.is_empty() {
                list = list.child(empty_row(
                    &t,
                    empty_text.unwrap_or_else(|| "No matches".into()),
                ));
            }
            for (at, &i) in matches.iter().enumerate() {
                let option = &options[i];
                if let Some(name) = heading(&options, &matches, at) {
                    list = list.child(group_row(&t, name));
                }
                let pick = pick.clone();
                let row = option_row(
                    sub_id(&id, format!("opt-{i}")),
                    &t,
                    selected == Some(i),
                    highlight == at,
                )
                .children(option_content(&t, option).into_iter().flatten())
                .when(option.disabled, |d| d.opacity(0.4).cursor_not_allowed())
                .on_click(move |_, window, cx| pick(i, window, cx));
                list = list.child(row);
            }
            let Some((label, f)) = footer else {
                return list.into_any_element();
            };
            let (menu, state) = (menu.clone(), state.clone());
            div()
                .flex()
                .flex_col()
                .child(list)
                .child(
                    div()
                        .pt(px(4.0))
                        .mt(px(4.0))
                        .border_t_1()
                        .border_color(t.border)
                        .child(
                            Button::new(sub_id(&id, "footer"))
                                .label(label)
                                .icon("plus")
                                .variant(ButtonVariant::Ghost)
                                .size(Size::Sm)
                                .on_click(move |_, window, cx| {
                                    let text = state.read(cx).value();
                                    update(&menu, cx, |m| m.open = false);
                                    f(&text, window, cx);
                                }),
                        ),
                )
                .into_any_element()
        });

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(self.width))
            .when(disabled, |d| d.opacity(0.5))
            .capture_action(move |_: &MoveDown, _, cx| down(cx))
            .capture_action(move |_: &MoveUp, _, cx| up(cx))
            .capture_action(move |_: &Enter, window, cx| {
                let (menu, matches, pick) = &enter;
                if menu.read(cx).open
                    && let Some(&i) = matches.get(highlight)
                {
                    pick(i, window, cx);
                    cx.stop_propagation();
                }
            })
            .capture_action(move |_: &Escape, _, cx| {
                if escape.read(cx).open {
                    update(&escape, cx, |m| m.open = false);
                    cx.stop_propagation();
                }
            })
            .child(frame(
                sub_id(&id, "frame"),
                &t,
                focused && !disabled,
                false,
                trigger,
            ))
            .children(popup)
    }
}

// ---------------------------------------------------------------------------
// ListBox
// ---------------------------------------------------------------------------

/// A list that is always open, for one or several choices.
#[derive(IntoElement)]
pub struct ListBox {
    id: ElementId,
    options: Rc<Vec<SelectOption>>,
    selected: Vec<usize>,
    multiple: bool,
    width: f32,
    height: f32,
    on_change: Option<ValueHandler<Vec<usize>>>,
}

impl ListBox {
    pub fn new<O: Into<SelectOption>>(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = O>,
    ) -> Self {
        ListBox {
            id: id.into(),
            options: into_options(options),
            selected: Vec::new(),
            multiple: false,
            width: 220.0,
            height: 200.0,
            on_change: None,
        }
    }

    pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self {
        self.selected = selected.into_iter().collect();
        self
    }

    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for ListBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let menu = keyed(sub_id(&id, "menu"), window, cx, Menu::default);
        let focus = focus_of(sub_id(&id, "focus"), window, cx);
        let focused = focus.is_focused(window);
        let (highlight, scroll) = {
            let m = menu.read(cx);
            (m.highlight, m.scroll.clone())
        };
        let options = self.options;
        let selected = Rc::new(self.selected);
        let multiple = self.multiple;
        let on_change = self.on_change;
        let pick: Rc<dyn Fn(usize, &mut Window, &mut App)> = {
            let (selected, options) = (selected.clone(), options.clone());
            Rc::new(move |i, window, cx| {
                if options.get(i).is_none_or(|o| o.disabled) {
                    return;
                }
                let next = if multiple { toggled(&selected, i) } else { vec![i] };
                if let Some(on_change) = &on_change {
                    on_change(&next, window, cx);
                }
            })
        };

        let mut list = scroller(sub_id(&id, "list"), self.height - 10.0, Some(&scroll));
        for (i, option) in options.iter().enumerate() {
            let pick = pick.clone();
            let menu = menu.clone();
            let row = option_row(
                sub_id(&id, format!("opt-{i}")),
                &t,
                selected.contains(&i),
                focused && highlight == Some(i),
            )
            .children(option_content(&t, option).into_iter().flatten())
            .when(option.disabled, |d| d.opacity(0.4).cursor_not_allowed())
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                update(&menu, cx, |m| m.highlight = Some(i));
                pick(i, window, cx);
            });
            list = list.child(row);
        }

        let keys = (menu.clone(), options.clone(), scroll.clone());
        let body = div()
            .id(sub_id(&id, "box"))
            .w(px(self.width))
            .max_h(px(self.height))
            .p(px(4.0))
            .track_focus(&focus)
            .on_click(move |e: &ClickEvent, window, cx| {
                // Enter and space act on the highlighted row.
                if e.is_keyboard()
                    && let Some(i) = menu.read(cx).highlight
                {
                    pick(i, window, cx);
                }
            })
            .on_key_down(move |e: &KeyDownEvent, _, cx| {
                let (menu, options, scroll) = &keys;
                let delta = match e.keystroke.key.as_str() {
                    "down" => 1,
                    "up" => -1,
                    _ => return,
                };
                cx.stop_propagation();
                let next = step(menu.read(cx).highlight, delta, options.len(), |i| {
                    !options[i].disabled
                });
                if let Some(i) = next {
                    scroll.scroll_to_item(i);
                }
                update(menu, cx, |m| m.highlight = next);
            })
            .child(list);

        div()
            .flex_none()
            .child(frame(sub_id(&id, "frame"), &t, focused, false, body))
    }
}

// ---------------------------------------------------------------------------
// Cascader
// ---------------------------------------------------------------------------

/// A branch or leaf of a [`Cascader`].
#[derive(Clone, Debug)]
pub struct CascadeNode {
    pub label: SharedString,
    pub children: Vec<CascadeNode>,
}

impl CascadeNode {
    pub fn new(label: impl Into<SharedString>) -> Self {
        CascadeNode {
            label: label.into(),
            children: Vec::new(),
        }
    }

    pub fn child(mut self, child: CascadeNode) -> Self {
        self.children.push(child);
        self
    }

    pub fn leaves<S: Into<SharedString>>(mut self, labels: impl IntoIterator<Item = S>) -> Self {
        self.children.extend(labels.into_iter().map(CascadeNode::new));
        self
    }
}

/// The labels along `path`, stopping where it leaves the tree.
fn path_labels(nodes: &[CascadeNode], path: &[usize]) -> Vec<SharedString> {
    let mut level = nodes;
    let mut labels = Vec::new();
    for &i in path {
        let Some(node) = level.get(i) else {
            break;
        };
        labels.push(node.label.clone());
        level = &node.children;
    }
    labels
}

#[derive(Default)]
struct Trail(Vec<usize>);

/// Pick a path through a tree, one column per level.
#[derive(IntoElement)]
pub struct Cascader {
    id: ElementId,
    nodes: Rc<Vec<CascadeNode>>,
    selected: Vec<usize>,
    placeholder: SharedString,
    width: f32,
    on_change: Option<ValueHandler<Vec<usize>>>,
}

impl Cascader {
    pub fn new(id: impl Into<ElementId>, nodes: Vec<CascadeNode>) -> Self {
        Cascader {
            id: id.into(),
            nodes: Rc::new(nodes),
            selected: Vec::new(),
            placeholder: "Select...".into(),
            width: 260.0,
            on_change: None,
        }
    }

    /// Child indexes from the root to a leaf.
    pub fn selected(mut self, path: impl IntoIterator<Item = usize>) -> Self {
        self.selected = path.into_iter().collect();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

const COLUMN_WIDTH: f32 = 160.0;

impl RenderOnce for Cascader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let menu = keyed(sub_id(&id, "menu"), window, cx, Menu::default);
        let trail = keyed(sub_id(&id, "trail"), window, cx, Trail::default);
        let area = trigger_bounds(sub_id(&id, "area"), window, cx);
        let focus = focus_of(sub_id(&id, "focus"), window, cx);
        let open = menu.read(cx).open;
        let nodes = self.nodes;
        let selected = self.selected;
        let on_change = self.on_change;
        let expanded = trail.read(cx).0.clone();

        let labels = path_labels(&nodes, &selected);
        let shown: SharedString = if labels.is_empty() {
            self.placeholder
        } else {
            labels.join(" / ").into()
        };

        let click = (menu.clone(), trail.clone(), selected.clone());
        let close = menu.clone();
        let trigger = div()
            .id(sub_id(&id, "trigger"))
            .relative()
            .flex()
            .items_center()
            .gap(px(8.0))
            .w_full()
            .h(px(36.0))
            .px(px(12.0))
            .cursor_pointer()
            .track_focus(&focus)
            .child(probe(&area))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when(labels.is_empty(), |d| d.text_color(t.fg_subtle))
                    .child(shown),
            )
            .child(chevron(sub_id(&id, "chevron"), &t, open))
            .on_click(move |_, _, cx| {
                let (menu, trail, selected) = &click;
                let open = menu.read(cx).open;
                if !open {
                    update(trail, cx, |s| s.0 = selected.clone());
                }
                update(menu, cx, |m| m.open = !open);
            })
            .on_key_down(move |e: &KeyDownEvent, _, cx| {
                if e.keystroke.key == "escape" && close.read(cx).open {
                    update(&close, cx, |m| m.open = false);
                    cx.stop_propagation();
                }
            });

        // Which nodes each visible column lists.
        let mut columns: Vec<&[CascadeNode]> = vec![nodes.as_slice()];
        for &i in &expanded {
            let next = columns.last().and_then(|level| level.get(i));
            match next {
                Some(node) if !node.children.is_empty() => columns.push(&node.children),
                _ => break,
            }
        }
        let panel_width = columns.len() as f32 * COLUMN_WIDTH + 10.0;

        let popup = dropdown(&id, &menu, &area, panel_width, 270.0, window, cx, |_, _| {
            let mut body = div().flex();
            for (level, column) in columns.iter().enumerate() {
                let mut list = scroller(sub_id(&id, format!("col-{level}")), 260.0, None)
                    .w(px(COLUMN_WIDTH))
                    .flex_none()
                    .when(level > 0, |d| d.border_l_1().border_color(t.border).pl(px(4.0)));
                let prefix: Vec<usize> = expanded.iter().copied().take(level).collect();
                for (i, node) in column.iter().enumerate() {
                    let mut path = prefix.clone();
                    path.push(i);
                    let branch = !node.children.is_empty();
                    let on = selected.starts_with(&path);
                    let lit = expanded.get(level) == Some(&i);
                    let (menu, trail, on_change) = (menu.clone(), trail.clone(), on_change.clone());
                    let row = option_row(sub_id(&id, format!("node-{path:?}")), &t, on, lit)
                        .child(div().flex_1().min_w_0().truncate().child(node.label.clone()))
                        .when(branch, |d| {
                            d.child(Icon::new("chevron-right").size(13.0).color(t.fg_subtle))
                        })
                        .on_click(move |_, window, cx| {
                            update(&trail, cx, |s| s.0 = path.clone());
                            if !branch {
                                update(&menu, cx, |m| m.open = false);
                                if let Some(on_change) = &on_change {
                                    on_change(&path, window, cx);
                                }
                            }
                        });
                    list = list.child(row);
                }
                let key = sub_id(&id, format!("slide-{prefix:?}"));
                body = body.child(motion::enter(key, (-10.0, 0.0), 220, list));
            }
            body.into_any_element()
        });

        div()
            .flex_none()
            .w(px(self.width))
            .child(frame(
                sub_id(&id, "frame"),
                &t,
                open || focus.is_focused(window),
                false,
                trigger,
            ))
            .children(popup)
    }
}

// ---------------------------------------------------------------------------
// TreeSelect
// ---------------------------------------------------------------------------

/// A node of a [`TreeSelect`]. `id` must be unique in the whole tree.
#[derive(Clone, Debug)]
pub struct TreeItem {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: Option<SharedString>,
    pub children: Vec<TreeItem>,
}

impl TreeItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        TreeItem {
            id: id.into(),
            label: label.into(),
            icon: None,
            children: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn child(mut self, child: TreeItem) -> Self {
        self.children.push(child);
        self
    }
}

/// A visible line of the tree.
#[derive(Clone)]
struct TreeRow {
    id: SharedString,
    label: SharedString,
    icon: Option<SharedString>,
    depth: usize,
    branch: bool,
    open: bool,
}

fn flatten(items: &[TreeItem], depth: usize, expanded: &HashSet<SharedString>, rows: &mut Vec<TreeRow>) {
    for item in items {
        let branch = !item.children.is_empty();
        let open = branch && expanded.contains(&item.id);
        rows.push(TreeRow {
            id: item.id.clone(),
            label: item.label.clone(),
            icon: item.icon.clone(),
            depth,
            branch,
            open,
        });
        if open {
            flatten(&item.children, depth + 1, expanded, rows);
        }
    }
}

fn find_label(items: &[TreeItem], id: &SharedString) -> Option<SharedString> {
    items.iter().find_map(|item| {
        if item.id == *id {
            Some(item.label.clone())
        } else {
            find_label(&item.children, id)
        }
    })
}

/// Pick one node from a collapsible tree in a dropdown.
#[derive(IntoElement)]
pub struct TreeSelect {
    id: ElementId,
    items: Rc<Vec<TreeItem>>,
    selected: Option<SharedString>,
    default_expanded: Vec<SharedString>,
    placeholder: SharedString,
    width: f32,
    on_change: Option<ValueHandler<SharedString>>,
}

impl TreeSelect {
    pub fn new(id: impl Into<ElementId>, items: Vec<TreeItem>) -> Self {
        TreeSelect {
            id: id.into(),
            items: Rc::new(items),
            selected: None,
            default_expanded: Vec::new(),
            placeholder: "Select...".into(),
            width: 260.0,
            on_change: None,
        }
    }

    pub fn selected(mut self, id: Option<SharedString>) -> Self {
        self.selected = id;
        self
    }

    pub fn default_expanded<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self {
        self.default_expanded = ids.into_iter().map(Into::into).collect();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for TreeSelect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let menu = keyed(sub_id(&id, "menu"), window, cx, Menu::default);
        let default_expanded = self.default_expanded;
        let expanded = keyed(sub_id(&id, "expanded"), window, cx, move || {
            default_expanded.into_iter().collect::<HashSet<_>>()
        });
        let area = trigger_bounds(sub_id(&id, "area"), window, cx);
        let focus = focus_of(sub_id(&id, "focus"), window, cx);
        let (open, highlight, scroll) = {
            let m = menu.read(cx);
            (m.open, m.highlight, m.scroll.clone())
        };
        let items = self.items;
        let selected = self.selected;
        let on_change = self.on_change;
        let mut rows = Vec::new();
        flatten(&items, 0, expanded.read(cx), &mut rows);
        let rows = Rc::new(rows);

        let fold: Rc<dyn Fn(SharedString, bool, &mut App)> = {
            let expanded = expanded.clone();
            Rc::new(move |node, show, cx| {
                update(&expanded, cx, |set| {
                    if show {
                        set.insert(node);
                    } else {
                        set.remove(&node);
                    }
                });
            })
        };
        let pick: Rc<dyn Fn(SharedString, &mut Window, &mut App)> = {
            let menu = menu.clone();
            Rc::new(move |node, window, cx| {
                update(&menu, cx, |m| m.open = false);
                if let Some(on_change) = &on_change {
                    on_change(&node, window, cx);
                }
            })
        };

        let label = selected.as_ref().and_then(|s| find_label(&items, s));
        let click = (menu.clone(), rows.clone(), pick.clone());
        let keys = (menu.clone(), rows.clone(), fold.clone(), scroll.clone());
        let trigger = div()
            .id(sub_id(&id, "trigger"))
            .relative()
            .flex()
            .items_center()
            .gap(px(8.0))
            .w_full()
            .h(px(36.0))
            .px(px(12.0))
            .cursor_pointer()
            .track_focus(&focus)
            .child(probe(&area))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when(label.is_none(), |d| d.text_color(t.fg_subtle))
                    .child(label.unwrap_or(self.placeholder)),
            )
            .child(chevron(sub_id(&id, "chevron"), &t, open))
            .on_click(move |e: &ClickEvent, window, cx| {
                let (menu, rows, pick) = &click;
                let (open, highlight) = {
                    let m = menu.read(cx);
                    (m.open, m.highlight)
                };
                if open && e.is_keyboard() {
                    match highlight.and_then(|i| rows.get(i)) {
                        Some(row) => pick(row.id.clone(), window, cx),
                        None => update(menu, cx, |m| m.open = false),
                    }
                } else {
                    update(menu, cx, |m| {
                        m.open = !open;
                        m.highlight = None;
                    });
                }
            })
            .on_key_down(move |e: &KeyDownEvent, _, cx| {
                let (menu, rows, fold, scroll) = &keys;
                let key = e.keystroke.key.as_str();
                let (open, highlight) = {
                    let m = menu.read(cx);
                    (m.open, m.highlight)
                };
                match key {
                    "up" | "down" => {
                        let delta = if key == "down" { 1 } else { -1 };
                        let next = step(highlight, delta, rows.len(), |_| true);
                        if let Some(i) = next {
                            scroll.scroll_to_item(i);
                        }
                        update(menu, cx, |m| {
                            m.open = true;
                            m.highlight = next;
                        });
                    }
                    "left" | "right" if open => {
                        if let Some(row) = highlight.and_then(|i| rows.get(i))
                            && row.branch
                        {
                            fold(row.id.clone(), key == "right", cx);
                        }
                    }
                    "escape" | "tab" if open => update(menu, cx, |m| m.open = false),
                    _ => return,
                }
                cx.stop_propagation();
            });

        let popup = dropdown(&id, &menu, &area, self.width, 290.0, window, cx, |_, _| {
            let mut list = scroller(sub_id(&id, "list"), 280.0, Some(&scroll));
            for (i, row) in rows.iter().enumerate() {
                let node = row.id.clone();
                let toggle = row.branch.then(|| {
                    let (fold, node, show) = (fold.clone(), node.clone(), !row.open);
                    let color = t.fg_subtle;
                    div()
                        .id(sub_id(&id, format!("fold-{node}")))
                        .size(px(18.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .with_spring_child(
                            sub_id(&id, format!("turn-{node}")),
                            if row.open { 1.0 } else { 0.0 },
                            color,
                        )
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            fold(node.clone(), show, cx);
                        })
                });
                let pick = pick.clone();
                let chosen = node.clone();
                let line = option_row(
                    sub_id(&id, format!("row-{node}")),
                    &t,
                    selected.as_ref() == Some(&node),
                    highlight == Some(i),
                )
                .pl(px(6.0 + 16.0 * row.depth as f32))
                .child(match toggle {
                    Some(toggle) => toggle.into_any_element(),
                    None => div().size(px(18.0)).flex_none().into_any_element(),
                })
                .children(
                    row.icon
                        .clone()
                        .map(|icon| Icon::new(icon).size(14.0).color(t.fg_muted)),
                )
                .child(div().flex_1().min_w_0().truncate().child(row.label.clone()))
                .on_click(move |_, window, cx| pick(chosen.clone(), window, cx));
                // Keyed by node, so only newly revealed rows slide in.
                list = list.child(div().flex_none().child(motion::enter(
                    sub_id(&id, format!("in-{node}")),
                    (0.0, -6.0),
                    200,
                    line,
                )));
            }
            list.into_any_element()
        });

        div()
            .flex_none()
            .w(px(self.width))
            .child(frame(
                sub_id(&id, "frame"),
                &t,
                open || focus.is_focused(window),
                false,
                trigger,
            ))
            .children(popup)
    }
}

/// The turning arrow of a tree branch.
trait TurningArrow {
    fn with_spring_child(self, id: ElementId, open: f32, color: Hsla) -> Self;
}

impl TurningArrow for Stateful<gpui::Div> {
    fn with_spring_child(self, id: ElementId, open: f32, color: Hsla) -> Self {
        self.child(div().with_spring(id, motion::spring(SNAPPY, open), move |el, v| {
            el.child(
                Icon::new("chevron-right")
                    .size(13.0)
                    .color(color)
                    .rotate(0.25 * v),
            )
        }))
    }
}

// ---------------------------------------------------------------------------
// Transfer
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Marked(HashSet<usize>);

/// Two lists; move items between them with the arrows or a double click.
#[derive(IntoElement)]
pub struct Transfer {
    id: ElementId,
    items: Rc<Vec<SharedString>>,
    target: Vec<usize>,
    titles: (SharedString, SharedString),
    on_change: Option<ValueHandler<Vec<usize>>>,
}

impl Transfer {
    pub fn new<S: Into<SharedString>>(id: impl Into<ElementId>, items: impl IntoIterator<Item = S>) -> Self {
        Transfer {
            id: id.into(),
            items: Rc::new(items.into_iter().map(Into::into).collect()),
            target: Vec::new(),
            titles: ("Available".into(), "Chosen".into()),
            on_change: None,
        }
    }

    /// Indexes of the items in the right list.
    pub fn target(mut self, target: impl IntoIterator<Item = usize>) -> Self {
        self.target = target.into_iter().collect();
        self
    }

    pub fn titles(mut self, left: impl Into<SharedString>, right: impl Into<SharedString>) -> Self {
        self.titles = (left.into(), right.into());
        self
    }

    pub fn on_change(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Transfer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let items = self.items;
        let target = Rc::new(self.target);
        let marked = keyed(sub_id(&id, "marked"), window, cx, Marked::default);
        let marks = marked.read(cx).0.clone();
        let on_change = self.on_change;

        // Move `moving` to the right list, or back to the left one.
        let shift: Rc<dyn Fn(Vec<usize>, bool, &mut Window, &mut App)> = {
            let (target, marked) = (target.clone(), marked.clone());
            Rc::new(move |moving, to_right, window, cx| {
                let mut next = (*target).clone();
                if to_right {
                    next.extend(moving.iter().copied().filter(|i| !target.contains(i)));
                } else {
                    next.retain(|i| !moving.contains(i));
                }
                update(&marked, cx, |m| m.0.retain(|i| !moving.contains(i)));
                if let Some(on_change) = &on_change {
                    on_change(&next, window, cx);
                }
            })
        };

        let left: Vec<usize> = (0..items.len()).filter(|i| !target.contains(i)).collect();
        let right: Vec<usize> = target.iter().copied().filter(|i| *i < items.len()).collect();

        let panel = |side: &'static str, title: SharedString, list: &[usize], to_right: bool| {
            let mut rows = scroller(sub_id(&id, side), 200.0, None).h(px(200.0)).p(px(4.0));
            for &i in list {
                let (marked, shift) = (marked.clone(), shift.clone());
                let row = option_row(sub_id(&id, format!("{side}-{i}")), &t, marks.contains(&i), false)
                    .child(div().flex_1().min_w_0().truncate().child(items[i].clone()))
                    .on_click(move |e: &ClickEvent, window, cx| {
                        if e.click_count() > 1 {
                            shift(vec![i], to_right, window, cx);
                            return;
                        }
                        update(&marked, cx, |m| {
                            if !m.0.remove(&i) {
                                m.0.insert(i);
                            }
                        });
                    });
                rows = rows.child(div().flex_none().child(motion::enter(
                    sub_id(&id, format!("{side}-in-{i}")),
                    (if to_right { 14.0 } else { -14.0 }, 0.0),
                    240,
                    row,
                )));
            }
            let picked = list.iter().filter(|i| marks.contains(*i)).count();
            div()
                .flex()
                .flex_col()
                .w(px(200.0))
                .rounded(px(t.radius))
                .border_1()
                .border_color(t.border)
                .bg(t.surface)
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .px(px(10.0))
                        .py(px(8.0))
                        .border_b_1()
                        .border_color(t.border)
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(t.fg_subtle)
                                .child(format!("{picked}/{}", list.len())),
                        ),
                )
                .child(rows)
        };
        let arrow = |part: &str, icon: &'static str, list: &[usize], to_right: bool| {
            let moving: Vec<usize> = list.iter().copied().filter(|i| marks.contains(i)).collect();
            let shift = shift.clone();
            Button::new(sub_id(&id, part))
                .icon(icon)
                .variant(ButtonVariant::Secondary)
                .size(Size::Sm)
                .disabled(moving.is_empty())
                .on_click(move |_, window, cx| shift(moving.clone(), to_right, window, cx))
        };

        let (left_title, right_title) = self.titles;
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.0))
            .child(panel("left", left_title, &left, true))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(arrow("to-right", "chevron-right", &left, true))
                    .child(arrow("to-left", "chevron-left", &right, false)),
            )
            .child(panel("right", right_title, &right, false))
    }
}

// ---------------------------------------------------------------------------
// Mentions
// ---------------------------------------------------------------------------

/// The `@word` being typed at the end of the text: where it starts and what follows.
fn mention_query(text: &str) -> Option<(usize, &str)> {
    let at = text.rfind('@')?;
    let before = &text[..at];
    if !before.is_empty() && !before.ends_with(char::is_whitespace) {
        return None;
    }
    let query = &text[at + 1..];
    (!query.contains(char::is_whitespace)).then_some((at, query))
}

/// A field that offers names after `@`.
#[derive(IntoElement)]
pub struct Mentions {
    id: ElementId,
    names: Rc<Vec<SharedString>>,
    placeholder: SharedString,
    width: f32,
    on_change: Option<ValueHandler<SharedString>>,
    on_submit: Option<ValueHandler<SharedString>>,
}

impl Mentions {
    pub fn new<S: Into<SharedString>>(id: impl Into<ElementId>, names: impl IntoIterator<Item = S>) -> Self {
        Mentions {
            id: id.into(),
            names: Rc::new(names.into_iter().map(Into::into).collect()),
            placeholder: "Type @ to mention someone".into(),
            width: 320.0,
            on_change: None,
            on_submit: None,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn on_submit(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Mentions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let menu = keyed(sub_id(&id, "menu"), window, cx, Menu::default);
        let area = trigger_bounds(sub_id(&id, "area"), window, cx);
        let state = crate::input::text_state(sub_id(&id, "text"), self.placeholder, window, cx);
        let events = bridge(sub_id(&id, "events"), &state, read_line, window, cx);
        let on_change = self.on_change;
        let typed: ValueHandler<SharedString> = {
            let menu = menu.clone();
            Rc::new(move |text, window, cx| {
                let wants = mention_query(text).is_some();
                update(&menu, cx, |m| {
                    m.open = wants;
                    m.highlight = None;
                });
                if let Some(on_change) = &on_change {
                    on_change(text, window, cx);
                }
            })
        };
        let submit = self.on_submit;
        events.update(cx, |b, _| {
            b.change = Some(typed);
            b.submit = submit;
        });

        let text = state.read(cx).value();
        let focused = gpui::Focusable::focus_handle(&state, cx).is_focused(window);
        let found = mention_query(&text);
        let at = found.map(|(at, _)| at);
        let query = found.map(|(_, q)| q.to_lowercase()).unwrap_or_default();
        let matches: Rc<Vec<SharedString>> = Rc::new(
            self.names
                .iter()
                .filter(|n| n.to_lowercase().contains(&query))
                .cloned()
                .collect(),
        );
        let (open, highlight, scroll) = {
            let m = menu.read(cx);
            (m.open, m.highlight, m.scroll.clone())
        };
        let highlight = highlight.unwrap_or(0).min(matches.len().saturating_sub(1));

        let pick: Rc<dyn Fn(SharedString, &mut Window, &mut App)> = {
            let (menu, state) = (menu.clone(), state.clone());
            Rc::new(move |name, window, cx| {
                let Some(at) = at else {
                    return;
                };
                let current = state.read(cx).value();
                let Some(head) = current.get(..at) else {
                    return;
                };
                let next = format!("{head}@{name} ");
                state.update(cx, |s, cx| {
                    s.set_value(next, window, cx);
                    s.focus(window, cx);
                });
                update(&menu, cx, |m| m.open = false);
            })
        };

        let mover = |delta: isize| {
            let (menu, scroll, count) = (menu.clone(), scroll.clone(), matches.len());
            move |cx: &mut App| {
                if !menu.read(cx).open {
                    return;
                }
                let next = step(Some(highlight), delta, count, |_| true);
                if let Some(i) = next {
                    scroll.scroll_to_item(i);
                }
                update(&menu, cx, |m| m.highlight = next);
                cx.stop_propagation();
            }
        };
        let (down, up) = (mover(1), mover(-1));
        let enter = (menu.clone(), matches.clone(), pick.clone());
        let escape = menu.clone();

        let trigger = div()
            .id(sub_id(&id, "trigger"))
            .relative()
            .flex()
            .items_center()
            .w_full()
            .h(px(36.0))
            .child(probe(&area))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&state).appearance(false).bordered(false)),
            );

        let popup = dropdown(&id, &menu, &area, 220.0, 220.0, window, cx, |_, _| {
            let mut list = scroller(sub_id(&id, "list"), 210.0, Some(&scroll));
            if matches.is_empty() {
                list = list.child(empty_row(&t, "No one found"));
            }
            for (i, name) in matches.iter().enumerate() {
                let (pick, chosen) = (pick.clone(), name.clone());
                let initial: String = name.chars().take(1).collect();
                let row = option_row(sub_id(&id, format!("name-{name}")), &t, false, highlight == i)
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(20.0))
                            .rounded(px(10.0))
                            .bg(t.series(i).opacity(0.25))
                            .text_size(px(11.0))
                            .child(initial),
                    )
                    .child(name.clone())
                    .on_click(move |_, window, cx| pick(chosen.clone(), window, cx));
                list = list.child(row);
            }
            list.into_any_element()
        });

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(self.width))
            .capture_action(move |_: &MoveDown, _, cx| down(cx))
            .capture_action(move |_: &MoveUp, _, cx| up(cx))
            .capture_action(move |_: &Enter, window, cx| {
                let (menu, matches, pick) = &enter;
                if open
                    && menu.read(cx).open
                    && let Some(name) = matches.get(highlight)
                {
                    pick(name.clone(), window, cx);
                    cx.stop_propagation();
                }
            })
            .capture_action(move |_: &Escape, _, cx| {
                if escape.read(cx).open {
                    update(&escape, cx, |m| m.open = false);
                    cx.stop_propagation();
                }
            })
            .child(frame(sub_id(&id, "frame"), &t, focused, false, trigger))
            .children(popup)
    }
}

// ---------------------------------------------------------------------------
// IconPicker
// ---------------------------------------------------------------------------

const ICON_GROUPS: [(&str, &[&str]); 4] = [
    (
        "Recommended",
        &[
            "star",
            "heart",
            "rocket",
            "lightbulb",
            "flag",
            "bookmark",
            "briefcase",
            "calendar",
            "camera",
            "cloud",
            "code",
            "compass",
            "gift",
            "globe",
            "house",
            "key",
            "layers",
            "map-pin",
            "music",
            "palette",
            "pen-tool",
            "shopping-cart",
            "sparkles",
            "sun",
            "target",
            "trophy",
            "users",
            "zap",
        ],
    ),
    (
        "Game",
        &[
            "gamepad-2",
            "dices",
            "joystick",
            "swords",
            "sword",
            "shield",
            "puzzle",
            "ghost",
            "crown",
            "trophy",
            "skull",
            "bomb",
            "castle",
            "dice-5",
            "medal",
            "pickaxe",
            "wand-sparkles",
            "bot",
            "rocket",
            "flame",
            "axe",
            "tent",
            "mountain",
            "anchor",
        ],
    ),
    (
        "Idea",
        &[
            "lightbulb",
            "brain",
            "sparkles",
            "pencil-ruler",
            "telescope",
            "book-open",
            "graduation-cap",
            "flask-conical",
            "atom",
            "microscope",
            "puzzle",
            "compass",
            "target",
            "scroll-text",
            "notebook-pen",
            "message-circle",
            "newspaper",
            "library",
            "languages",
            "calculator",
        ],
    ),
    (
        "Work",
        &[
            "briefcase",
            "building-2",
            "chart-line",
            "chart-pie",
            "clipboard-list",
            "file-text",
            "folder",
            "inbox",
            "mail",
            "phone",
            "printer",
            "receipt",
            "settings",
            "truck",
            "wallet",
            "wrench",
        ],
    ),
];
const MAX_RESULTS: usize = 80;

/// Every bundled icon name. Drawing them all needs `gpui_kit::assets::AllAssets`.
fn all_icons() -> &'static [SharedString] {
    static NAMES: OnceLock<Vec<SharedString>> = OnceLock::new();
    NAMES.get_or_init(|| {
        // A browser fetches icons one by one and cannot list them.
        #[cfg(target_family = "wasm")]
        let paths: Vec<SharedString> = Vec::new();
        #[cfg(not(target_family = "wasm"))]
        let paths = gpui_kit::assets::AllAssets.list("icons/").unwrap_or_default();
        let mut names: Vec<SharedString> = paths
            .iter()
            .filter_map(|path| path.strip_prefix("icons/")?.strip_suffix(".svg"))
            .map(|name| SharedString::from(name.to_string()))
            .collect();
        names.sort_by(|a, b| a.as_ref().cmp(b.as_ref()));
        names
    })
}

/// A button that opens a grid of icons with groups and search.
#[derive(IntoElement)]
pub struct IconPicker {
    id: ElementId,
    selected: Option<SharedString>,
    on_change: Option<ValueHandler<SharedString>>,
}

impl IconPicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        IconPicker {
            id: id.into(),
            selected: None,
            on_change: None,
        }
    }

    pub fn selected(mut self, name: Option<SharedString>) -> Self {
        self.selected = name;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

/// The square button that shows the current choice of a picture picker.
fn picker_button(
    id: &ElementId,
    t: &Theme,
    menu: &Entity<Menu>,
    area: &Entity<TriggerBounds>,
    face: AnyElement,
) -> Stateful<gpui::Div> {
    let menu = menu.clone();
    let hover = t.surface_raised;
    div()
        .id(sub_id(id, "trigger"))
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(44.0))
        .rounded(px(t.radius))
        .border_1()
        .border_color(t.border_strong)
        .bg(t.surface)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .active(|s| s.opacity(0.7))
        .child(probe(area))
        .child(face)
        .on_click(move |_, _, cx| update(&menu, cx, |m| m.open = !m.open))
}

#[derive(Default)]
struct Group(usize);

impl RenderOnce for IconPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let menu = keyed(sub_id(&id, "menu"), window, cx, Menu::default);
        let group = keyed(sub_id(&id, "group"), window, cx, Group::default);
        let area = trigger_bounds(sub_id(&id, "area"), window, cx);
        let search = crate::input::text_state(sub_id(&id, "search"), "Search icons", window, cx);
        let selected = self.selected;
        let on_change = self.on_change;
        let face = Icon::new(selected.clone().unwrap_or_else(|| "shapes".into()))
            .size(22.0)
            .color(if selected.is_some() { t.fg } else { t.fg_subtle })
            .into_any_element();
        let button = picker_button(&id, &t, &menu, &area, face);

        let popup = dropdown(&id, &menu, &area, 440.0, 320.0, window, cx, |_, cx| {
            let current = group.read(cx).0.min(ICON_GROUPS.len() - 1);
            let query = search.read(cx).value().trim().to_lowercase();
            let names: Vec<SharedString> = if query.is_empty() {
                ICON_GROUPS[current]
                    .1
                    .iter()
                    .map(|n| SharedString::from(*n))
                    .collect()
            } else {
                all_icons()
                    .iter()
                    .filter(|n| n.contains(query.as_str()))
                    .take(MAX_RESULTS)
                    .cloned()
                    .collect()
            };

            let mut nav = div().relative().flex().flex_col().w(px(130.0)).flex_none();
            if query.is_empty() {
                nav = nav.child(
                    div()
                        .absolute()
                        .left_0()
                        .w_full()
                        .h(px(32.0))
                        .rounded(px(t.radius - 4.0))
                        .bg(t.fg.opacity(0.08))
                        .with_spring(
                            sub_id(&id, "pill"),
                            motion::spring(SMOOTH, current as f32 * 32.0),
                            |el, v| el.top(px(v)),
                        ),
                );
            }
            for (i, (name, _)) in ICON_GROUPS.iter().enumerate() {
                let (group, search) = (group.clone(), search.clone());
                nav = nav.child(
                    div()
                        .id(sub_id(&id, format!("group-{i}")))
                        .flex()
                        .items_center()
                        .h(px(32.0))
                        .px(px(10.0))
                        .cursor_pointer()
                        .text_color(if i == current && query.is_empty() {
                            t.fg
                        } else {
                            t.fg_muted
                        })
                        .child(*name)
                        .on_click(move |_, window, cx| {
                            search.update(cx, |s, cx| s.set_value("", window, cx));
                            update(&group, cx, |g| g.0 = i);
                        }),
                );
            }

            let mut grid = scroller(sub_id(&id, "grid"), 255.0, None)
                .flex_row()
                .flex_wrap()
                .content_start()
                .h(px(255.0));
            if names.is_empty() {
                grid = grid.child(empty_row(&t, "No icons found"));
            }
            for name in names {
                let on = selected.as_ref() == Some(&name);
                let (menu, on_change, chosen) = (menu.clone(), on_change.clone(), name.clone());
                grid = grid.child(
                    option_row(sub_id(&id, format!("icon-{name}")), &t, on, false)
                        .justify_center()
                        .size(px(38.0))
                        .px_0()
                        .child(Icon::new(name).size(19.0))
                        .on_click(move |_, window, cx| {
                            update(&menu, cx, |m| m.open = false);
                            if let Some(on_change) = &on_change {
                                on_change(&chosen, window, cx);
                            }
                        }),
                );
            }

            div()
                .flex()
                .gap(px(6.0))
                .p(px(4.0))
                .child(nav)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .rounded(px(t.radius - 3.0))
                                .border_1()
                                .border_color(t.border)
                                .bg(t.surface)
                                .child(Input::new(&search).appearance(false).bordered(false)),
                        )
                        .child(grid),
                )
                .into_any_element()
        });

        div().flex_none().child(button).children(popup)
    }
}

// ---------------------------------------------------------------------------
// EmojiPicker
// ---------------------------------------------------------------------------

/// Tab face, name, and `(emoji, search words)` pairs.
type EmojiGroup = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

const EMOJI: [EmojiGroup; 5] = [
    (
        "😀",
        "Smileys",
        &[
            ("😀", "grin happy"),
            ("😂", "joy laugh tears"),
            ("🙂", "smile"),
            ("😉", "wink"),
            ("😊", "blush"),
            ("😍", "love eyes"),
            ("😘", "kiss"),
            ("😎", "cool sunglasses"),
            ("🤔", "think"),
            ("😐", "neutral"),
            ("😴", "sleep"),
            ("😭", "cry sob"),
            ("😡", "angry"),
            ("😱", "scream fear"),
            ("🤯", "mind blown"),
            ("🥳", "party"),
            ("😇", "angel"),
            ("🤖", "robot"),
            ("👻", "ghost"),
            ("💀", "skull"),
        ],
    ),
    (
        "👍",
        "People",
        &[
            ("👍", "thumbs up yes"),
            ("👎", "thumbs down no"),
            ("👏", "clap"),
            ("🙌", "raise hands"),
            ("🙏", "pray thanks"),
            ("🤝", "handshake deal"),
            ("👋", "wave hello"),
            ("✌️", "peace victory"),
            ("🤞", "fingers crossed luck"),
            ("💪", "muscle strong"),
            ("👀", "eyes look"),
            ("🧠", "brain"),
            ("👑", "crown"),
            ("🎓", "graduate"),
        ],
    ),
    (
        "🌿",
        "Nature",
        &[
            ("🐶", "dog"),
            ("🐱", "cat"),
            ("🦊", "fox"),
            ("🐼", "panda"),
            ("🦁", "lion"),
            ("🐸", "frog"),
            ("🦄", "unicorn"),
            ("🐝", "bee"),
            ("🌿", "herb leaf"),
            ("🌵", "cactus"),
            ("🌸", "blossom flower"),
            ("🌻", "sunflower"),
            ("🌙", "moon"),
            ("⭐", "star"),
            ("🔥", "fire"),
            ("🌈", "rainbow"),
        ],
    ),
    (
        "🍕",
        "Food",
        &[
            ("🍎", "apple"),
            ("🍌", "banana"),
            ("🍓", "strawberry"),
            ("🥑", "avocado"),
            ("🍕", "pizza"),
            ("🍔", "burger"),
            ("🍟", "fries"),
            ("🌮", "taco"),
            ("🍣", "sushi"),
            ("🍩", "donut"),
            ("🍪", "cookie"),
            ("🎂", "cake birthday"),
            ("☕", "coffee"),
            ("🍵", "tea"),
        ],
    ),
    (
        "🚀",
        "Objects",
        &[
            ("🚀", "rocket launch"),
            ("✈️", "plane"),
            ("🚗", "car"),
            ("🏠", "house home"),
            ("💡", "bulb idea"),
            ("💻", "laptop"),
            ("📱", "phone"),
            ("📅", "calendar"),
            ("📌", "pin"),
            ("📎", "paperclip"),
            ("🔒", "lock"),
            ("🔑", "key"),
            ("🎯", "target"),
            ("🏆", "trophy"),
            ("🎮", "game"),
            ("🎵", "music"),
            ("❤️", "heart love"),
            ("✅", "check done"),
            ("❌", "cross no"),
            ("⚡", "lightning zap"),
        ],
    ),
];

/// A button that opens emoji in tabs, with search.
#[derive(IntoElement)]
pub struct EmojiPicker {
    id: ElementId,
    selected: Option<SharedString>,
    on_change: Option<ValueHandler<SharedString>>,
}

impl EmojiPicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        EmojiPicker {
            id: id.into(),
            selected: None,
            on_change: None,
        }
    }

    pub fn selected(mut self, emoji: Option<SharedString>) -> Self {
        self.selected = emoji;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for EmojiPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let menu = keyed(sub_id(&id, "menu"), window, cx, Menu::default);
        let group = keyed(sub_id(&id, "group"), window, cx, Group::default);
        let area = trigger_bounds(sub_id(&id, "area"), window, cx);
        let search = crate::input::text_state(sub_id(&id, "search"), "Search emoji", window, cx);
        let selected = self.selected;
        let on_change = self.on_change;
        let face = div()
            .text_size(px(22.0))
            .child(selected.clone().unwrap_or_else(|| "🙂".into()))
            .when(selected.is_none(), |d| d.opacity(0.4))
            .into_any_element();
        let button = picker_button(&id, &t, &menu, &area, face);

        let popup = dropdown(&id, &menu, &area, 300.0, 320.0, window, cx, |_, cx| {
            const TAB: f32 = 56.0;
            let current = group.read(cx).0.min(EMOJI.len() - 1);
            let query = search.read(cx).value().trim().to_lowercase();
            let shown: Vec<&'static str> = if query.is_empty() {
                EMOJI[current].2.iter().map(|e| e.0).collect()
            } else {
                EMOJI
                    .iter()
                    .flat_map(|g| g.2.iter())
                    .filter(|e| e.1.contains(query.as_str()))
                    .map(|e| e.0)
                    .collect()
            };

            let mut tabs = div().relative().flex().border_b_1().border_color(t.border);
            for (i, (face, _, _)) in EMOJI.iter().enumerate() {
                let (group, search) = (group.clone(), search.clone());
                tabs = tabs.child(
                    div()
                        .id(sub_id(&id, format!("tab-{i}")))
                        .flex()
                        .justify_center()
                        .w(px(TAB))
                        .py(px(6.0))
                        .text_size(px(18.0))
                        .cursor_pointer()
                        .when(i != current, |d| d.opacity(0.55))
                        .hover(|s| s.opacity(1.0))
                        .child(*face)
                        .on_click(move |_, window, cx| {
                            search.update(cx, |s, cx| s.set_value("", window, cx));
                            update(&group, cx, |g| g.0 = i);
                        }),
                );
            }
            if query.is_empty() {
                tabs = tabs.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .w(px(TAB - 16.0))
                        .h(px(2.0))
                        .rounded(px(1.0))
                        .bg(t.accent)
                        .with_spring(
                            sub_id(&id, "underline"),
                            motion::spring(SMOOTH, current as f32 * TAB + 8.0),
                            |el, v| el.left(px(v)),
                        ),
                );
            }

            let mut grid = scroller(sub_id(&id, "grid"), 180.0, None)
                .flex_row()
                .flex_wrap()
                .content_start()
                .h(px(180.0));
            if shown.is_empty() {
                grid = grid.child(empty_row(&t, "No emoji found"));
            }
            for emoji in shown {
                let on = selected.as_ref().is_some_and(|s| s.as_ref() == emoji);
                let (menu, on_change) = (menu.clone(), on_change.clone());
                grid = grid.child(
                    option_row(sub_id(&id, format!("emoji-{emoji}")), &t, on, false)
                        .justify_center()
                        .size(px(38.0))
                        .px_0()
                        .text_size(px(21.0))
                        .child(emoji)
                        .on_click(move |_, window, cx| {
                            update(&menu, cx, |m| m.open = false);
                            if let Some(on_change) = &on_change {
                                on_change(&SharedString::from(emoji), window, cx);
                            }
                        }),
                );
            }

            let title: SharedString = if query.is_empty() {
                EMOJI[current].1.into()
            } else {
                "Results".into()
            };
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .p(px(4.0))
                .child(tabs)
                .child(
                    div()
                        .rounded(px(t.radius - 3.0))
                        .border_1()
                        .border_color(t.border)
                        .bg(t.surface)
                        .child(Input::new(&search).appearance(false).bordered(false)),
                )
                .child(caption(&t, title))
                .child(grid)
                .into_any_element()
        });

        div().flex_none().child(button).children(popup)
    }
}
