//! Pieces of a desktop app: labels, images, attachments, markers, bars, settings,
//! questionnaires, suggestions, a code editor and dockable panels.

use std::rc::Rc;

use gpui::{EventEmitter, Focusable, ImageSource, ObjectFit, Render, StyledImage as _, img, prelude::*};
use gpui_kit::component::dock::{
    BasePanel, DockArea, DockLayout as KitLayout, DockPlacement, DockSkin, Panel as KitPanel, PanelEvent, panel_handle,
};
use gpui_kit::component::input::{Editor, EditorState, Enter, Escape, MoveDown, MoveUp};

pub use gpui_kit::component::{WindowBorder, window_border};

use crate::components::{
    button::{Button, ButtonVariant, Size},
    inputs::{bridge, follow, mini, read_line},
    overlays::Tooltip,
};
use crate::input::{Input, InputState};
use crate::prelude::*;
use crate::state::{Handler, ValueHandler, keyed, sub_id, update};

// ---------------------------------------------------------------------------
// Label
// ---------------------------------------------------------------------------

/// The name of a control: `Label::new("Email").required()`.
#[derive(IntoElement)]
pub struct Label {
    text: SharedString,
    icon: Option<SharedString>,
    note: Option<SharedString>,
    required: bool,
    disabled: bool,
}

impl Label {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Label {
            text: text.into(),
            icon: None,
            note: None,
            required: false,
            disabled: false,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Quiet text after the name, such as "optional".
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

impl RenderOnce for Label {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        div()
            .flex()
            .items_center()
            .gap(px(5.0))
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(t.fg)
            .when(self.disabled, |d| d.opacity(0.45))
            .when_some(self.icon, |d, icon| {
                d.child(Icon::new(icon).size(14.0).color(t.fg_muted))
            })
            .child(self.text)
            .when(self.required, |d| d.child(div().text_color(t.danger).child("*")))
            .when_some(self.note, |d, note| {
                d.child(
                    div()
                        .font_weight(FontWeight::NORMAL)
                        .text_color(t.fg_subtle)
                        .child(note),
                )
            })
    }
}

// ---------------------------------------------------------------------------
// Image
// ---------------------------------------------------------------------------

/// A picture with a placeholder while it loads and a fallback when it cannot.
#[derive(IntoElement)]
pub struct Picture {
    id: ElementId,
    source: ImageSource,
    width: f32,
    height: f32,
    radius: Option<f32>,
    fit: ObjectFit,
    caption: Option<SharedString>,
}

impl Picture {
    pub fn new(id: impl Into<ElementId>, source: impl Into<ImageSource>) -> Self {
        Picture {
            id: id.into(),
            source: source.into(),
            width: 240.0,
            height: 160.0,
            radius: None,
            fit: ObjectFit::Cover,
            caption: None,
        }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn fit(mut self, fit: ObjectFit) -> Self {
        self.fit = fit;
        self
    }

    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }
}

fn placeholder(icon: &'static str, words: &'static str, t: &Theme) -> AnyElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .bg(t.surface_raised)
        .text_size(px(11.0))
        .text_color(t.fg_subtle)
        .child(Icon::new(icon).size(20.0).color(t.fg_subtle))
        .child(words)
        .into_any_element()
}

impl RenderOnce for Picture {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let radius = px(self.radius.unwrap_or(t.radius));
        let (waiting, broken) = (t.clone(), t.clone());
        let picture = div()
            .id(self.id.clone())
            .w(px(self.width))
            .h(px(self.height))
            .rounded(radius)
            .overflow_hidden()
            .child(
                img(self.source)
                    .size_full()
                    .rounded(radius)
                    .object_fit(self.fit)
                    .with_loading(move || placeholder("image", "Loading", &waiting))
                    .with_fallback(move || placeholder("image-off", "No picture", &broken)),
            );
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(motion::enter(
                sub_id(&self.id, "in"),
                (0.0, 6.0),
                motion::BASE,
                picture,
            ))
            .when_some(self.caption, |d, caption| {
                d.child(div().text_size(px(12.0)).text_color(t.fg_muted).child(caption))
            })
    }
}

// ---------------------------------------------------------------------------
// Attachment
// ---------------------------------------------------------------------------

/// Where an attached file is in its life.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Upload {
    #[default]
    Done,
    /// How much has been sent, from 0 to 1.
    Sending(f32),
    Failed(SharedString),
}

/// A file attached to a message or a form.
#[derive(IntoElement)]
pub struct Attachment {
    id: ElementId,
    name: SharedString,
    meta: SharedString,
    icon: SharedString,
    state: Upload,
    on_remove: Option<Handler>,
    on_retry: Option<Handler>,
}

impl Attachment {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Attachment {
            id: id.into(),
            name: name.into(),
            meta: SharedString::default(),
            icon: "file".into(),
            state: Upload::Done,
            on_remove: None,
            on_retry: None,
        }
    }

    /// Kind and size, such as "PDF · 1.2 MB".
    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = meta.into();
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn state(mut self, state: Upload) -> Self {
        self.state = state;
        self
    }

    pub fn on_remove(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some(Rc::new(f));
        self
    }

    pub fn on_retry(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_retry = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Attachment {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let failed = matches!(self.state, Upload::Failed(_));
        let tone = if failed { t.danger } else { t.accent };
        let detail = match &self.state {
            Upload::Done => self.meta.clone(),
            Upload::Sending(part) => format!("Uploading · {:.0}%", part.clamp(0.0, 1.0) * 100.0).into(),
            Upload::Failed(why) => why.clone(),
        };
        let button = |part: &str, icon: &'static str, f: Handler| {
            Button::new(sub_id(&self.id, part))
                .icon(icon)
                .variant(ButtonVariant::Ghost)
                .tone(Tone::Neutral)
                .size(Size::Sm)
                .on_click(move |_, window, cx| f(window, cx))
        };
        let retry = self
            .on_retry
            .clone()
            .filter(|_| failed)
            .map(|f| button("retry", "rotate-ccw", f));
        let remove = self.on_remove.clone().map(|f| button("remove", "x", f));
        div()
            .flex()
            .flex_col()
            .w(px(260.0))
            .rounded(px(t.radius))
            .border_1()
            .border_color(if failed { t.danger } else { t.border })
            .bg(t.surface)
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .p(px(8.0))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(36.0))
                            .rounded(px(t.radius - 3.0))
                            .bg(tone.opacity(0.14))
                            .map(|d| match self.state {
                                Upload::Sending(_) => d.child(
                                    Icon::new("loader-circle").size(16.0).color(tone).spin(),
                                ),
                                _ => d.child(Icon::new(self.icon.clone()).size(16.0).color(tone)),
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .text_color(t.fg)
                                    .truncate()
                                    .child(self.name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(if failed { t.danger } else { t.fg_subtle })
                                    .truncate()
                                    .child(detail),
                            ),
                    )
                    .children(retry)
                    .children(remove),
            )
            .when_some(
                match self.state {
                    Upload::Sending(part) => Some(part.clamp(0.0, 1.0)),
                    _ => None,
                },
                |d, part| d.child(div().h(px(2.0)).w(relative(part)).bg(t.accent)),
            )
    }
}

// ---------------------------------------------------------------------------
// Marker
// ---------------------------------------------------------------------------

/// How a marker sits in a conversation or a feed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MarkerKind {
    #[default]
    Plain,
    /// Centred, with a line on each side.
    Separator,
    /// With a line underneath.
    Bordered,
}

/// A quiet row between messages: "Unread", "Today", "Ana joined".
#[derive(IntoElement)]
pub struct Marker {
    text: SharedString,
    icon: Option<SharedString>,
    kind: MarkerKind,
    tone: Tone,
}

impl Marker {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Marker {
            text: text.into(),
            icon: None,
            kind: MarkerKind::Plain,
            tone: Tone::Neutral,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn kind(mut self, kind: MarkerKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

impl RenderOnce for Marker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let ink = match self.tone {
            Tone::Neutral => t.fg_subtle,
            other => t.tone(other),
        };
        let line = || div().flex_1().h(px(1.0)).bg(if self.tone == Tone::Neutral { t.border } else { ink.opacity(0.5) });
        let separator = self.kind == MarkerKind::Separator;
        div()
            .flex()
            .w_full()
            .items_center()
            .gap(px(8.0))
            .py(px(6.0))
            .text_size(px(12.0))
            .text_color(ink)
            .when(self.kind == MarkerKind::Bordered, |d| {
                d.border_b_1().border_color(t.border)
            })
            .when(separator, |d| d.child(line()))
            .when_some(self.icon, |d, icon| {
                d.child(Icon::new(icon).size(13.0).color(ink))
            })
            .child(self.text)
            .when(separator, |d| d.child(line()))
    }
}

// ---------------------------------------------------------------------------
// Autocomplete
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Suggesting {
    active: usize,
    closed: bool,
    seen: SharedString,
}

/// A free text field that offers matching suggestions as you type.
#[derive(IntoElement)]
pub struct Autocomplete {
    id: ElementId,
    placeholder: SharedString,
    options: Vec<SharedString>,
    on_change: Option<ValueHandler<SharedString>>,
}

impl Autocomplete {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Autocomplete {
            id: id.into(),
            placeholder: SharedString::default(),
            options: Vec::new(),
            on_change: None,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn options<T: Into<SharedString>>(mut self, options: impl IntoIterator<Item = T>) -> Self {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }

    /// Runs when the text changes, typed or picked.
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Autocomplete {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let hint = self.placeholder;
        let input = window.use_keyed_state(sub_id(&id, "text"), cx, move |window, cx| {
            InputState::new(window, cx).placeholder(hint)
        });
        let events = bridge(sub_id(&id, "events"), &input, read_line, window, cx);
        let change = self.on_change.clone();
        events.update(cx, |b, _| b.change = change);

        let text = input.read(cx).value();
        let state = keyed(sub_id(&id, "suggest"), window, cx, Suggesting::default);
        // New text starts the list again from the top.
        if state.read(cx).seen != text {
            state.update(cx, |s, _| {
                s.seen = text.clone();
                s.active = 0;
                s.closed = false;
            });
        }
        let needle = text.to_lowercase();
        let matches: Vec<SharedString> = self
            .options
            .into_iter()
            .filter(|o| !needle.is_empty() && o.to_lowercase().contains(&needle) && **o != *text)
            .take(6)
            .collect();
        let focused = input.read(cx).focus_handle(cx).is_focused(window);
        let open = focused && !matches.is_empty() && !state.read(cx).closed;
        let active = state.read(cx).active.min(matches.len().saturating_sub(1));

        let pick: Rc<dyn Fn(&SharedString, &mut Window, &mut App)> = {
            let (input, state, change) = (input.clone(), state.clone(), self.on_change);
            Rc::new(move |value, window, cx| {
                input.update(cx, |i, cx| i.set_value(value.clone(), window, cx));
                update(&state, cx, |s| {
                    s.seen = value.clone();
                    s.closed = true;
                });
                if let Some(change) = &change {
                    change(value, window, cx);
                }
            })
        };

        let step = |by: usize| {
            let (state, count) = (state.clone(), matches.len());
            move |cx: &mut App| {
                if open {
                    update(&state, cx, |s| s.active = (s.active + by) % count);
                    cx.stop_propagation();
                }
            }
        };
        let (down, up) = (step(1), step(matches.len().saturating_sub(1)));
        let (enter_pick, enter_value) = (pick.clone(), matches.get(active).cloned());
        let escape = state.clone();

        div()
            .relative()
            .w_full()
            .capture_action(move |_: &MoveDown, _, cx| down(cx))
            .capture_action(move |_: &MoveUp, _, cx| up(cx))
            .capture_action(move |_: &Enter, window, cx| {
                if let Some(value) = enter_value.as_ref().filter(|_| open) {
                    cx.stop_propagation();
                    enter_pick(value, window, cx);
                }
            })
            .capture_action(move |_: &Escape, _, cx| {
                if open {
                    cx.stop_propagation();
                    update(&escape, cx, |s| s.closed = true);
                }
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .h(px(36.0))
                    .px(px(10.0))
                    .rounded(px(t.radius - 2.0))
                    .border_1()
                    .border_color(if focused { t.accent } else { t.border_strong })
                    .child(Icon::new("search").size(14.0).color(t.fg_subtle))
                    .child(div().flex_1().min_w_0().child(Input::new(&input).appearance(false).bordered(false))),
            )
            .when(open, |d| {
                let rows = matches.iter().enumerate().map(|(ix, option)| {
                    let (pick, value) = (pick.clone(), option.clone());
                    div()
                        .id(("suggestion", ix))
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(t.radius - 4.0))
                        .cursor_pointer()
                        .when(ix == active, |d| d.bg(t.soft(Tone::Accent)))
                        .hover(|s| s.bg(t.surface_raised))
                        // On the press, before the field can lose focus.
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                            pick(&value, window, cx);
                        })
                        .child(option.clone())
                });
                d.child(
                    deferred(
                        div()
                            .absolute()
                            .top(px(40.0))
                            .left_0()
                            .w_full()
                            .occlude()
                            .p(px(4.0))
                            .rounded(px(t.radius))
                            .border_1()
                            .border_color(t.border)
                            .bg(t.surface)
                            .shadow(t.shadow_lg())
                            .text_size(px(13.0))
                            .text_color(t.fg)
                            .children(rows),
                    )
                    .with_priority(1),
                )
            })
    }
}

// ---------------------------------------------------------------------------
// Toolbar
// ---------------------------------------------------------------------------

enum Tool {
    Button {
        icon: SharedString,
        label: SharedString,
    },
    Divider,
}

/// A row of icon tools with tooltips. Tools are numbered from 0, dividers not counted.
#[derive(IntoElement)]
pub struct Toolbar {
    id: ElementId,
    tools: Vec<Tool>,
    active: Vec<usize>,
    on_action: Option<ValueHandler<usize>>,
}

impl Toolbar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Toolbar {
            id: id.into(),
            tools: Vec::new(),
            active: Vec::new(),
            on_action: None,
        }
    }

    pub fn tool(mut self, icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.tools.push(Tool::Button {
            icon: icon.into(),
            label: label.into(),
        });
        self
    }

    pub fn divider(mut self) -> Self {
        self.tools.push(Tool::Divider);
        self
    }

    /// The tools drawn as switched on.
    pub fn active(mut self, active: impl IntoIterator<Item = usize>) -> Self {
        self.active = active.into_iter().collect();
        self
    }

    pub fn on_action(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_action = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Toolbar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let mut next = 0;
        let mut row = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.0))
            .p(px(4.0))
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .bg(t.surface);
        for tool in self.tools {
            row = match tool {
                Tool::Divider => row.child(div().w(px(1.0)).h(px(18.0)).mx(px(4.0)).bg(t.border)),
                Tool::Button { icon, label } => {
                    let ix = next;
                    next += 1;
                    let on = self.active.contains(&ix);
                    let act = self.on_action.clone();
                    let button = Button::new(sub_id(&self.id, ix))
                        .icon(icon)
                        .variant(if on { ButtonVariant::Soft } else { ButtonVariant::Ghost })
                        .tone(if on { Tone::Accent } else { Tone::Neutral })
                        .size(Size::Sm)
                        .on_click(move |_, window, cx| {
                            if let Some(act) = &act {
                                act(&ix, window, cx);
                            }
                        });
                    row.child(Tooltip::new(sub_id(&self.id, format!("tip-{ix}")), label).child(button))
                }
            };
        }
        row
    }
}

// ---------------------------------------------------------------------------
// StatusBar
// ---------------------------------------------------------------------------

/// One entry of a status bar.
pub struct StatusItem {
    text: SharedString,
    icon: Option<SharedString>,
    tone: Tone,
    on_click: Option<Handler>,
}

impl StatusItem {
    pub fn new(text: impl Into<SharedString>) -> Self {
        StatusItem {
            text: text.into(),
            icon: None,
            tone: Tone::Neutral,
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

    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

/// The thin strip along the bottom of an app window.
#[derive(IntoElement)]
pub struct StatusBar {
    id: ElementId,
    left: Vec<StatusItem>,
    right: Vec<StatusItem>,
}

impl StatusBar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        StatusBar {
            id: id.into(),
            left: Vec::new(),
            right: Vec::new(),
        }
    }

    pub fn left(mut self, item: StatusItem) -> Self {
        self.left.push(item);
        self
    }

    pub fn right(mut self, item: StatusItem) -> Self {
        self.right.push(item);
        self
    }
}

impl RenderOnce for StatusBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let side = |name: &str, items: Vec<StatusItem>| {
            div().flex().items_center().gap(px(2.0)).children(items.into_iter().enumerate().map(|(ix, item)| {
                let ink = match item.tone {
                    Tone::Neutral => t.fg_muted,
                    other => t.tone(other),
                };
                div()
                    .id(sub_id(&id, format!("{name}-{ix}")))
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .px(px(8.0))
                    .h(px(22.0))
                    .rounded(px(4.0))
                    .text_color(ink)
                    .when_some(item.icon, |d, icon| d.child(Icon::new(icon).size(12.0).color(ink)))
                    .child(item.text)
                    .when_some(item.on_click, |d, click| {
                        d.cursor_pointer()
                            .hover(|s| s.bg(t.surface_raised))
                            .on_click(move |_, window, cx| click(window, cx))
                    })
            }))
        };
        div()
            .flex()
            .w_full()
            .items_center()
            .justify_between()
            .h(px(28.0))
            .px(px(4.0))
            .border_t_1()
            .border_color(t.border)
            .bg(t.surface)
            .text_size(px(11.0))
            .child(side("left", self.left))
            .child(side("right", self.right))
    }
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

/// One setting: its name, what it does, and the control that changes it.
pub struct SettingRow {
    title: SharedString,
    description: Option<SharedString>,
    control: AnyElement,
    group: Option<SharedString>,
    disabled: bool,
    reset: Option<(bool, Handler)>,
}

impl SettingRow {
    pub fn new(title: impl Into<SharedString>, control: impl IntoElement) -> Self {
        SettingRow {
            title: title.into(),
            description: None,
            control: control.into_any_element(),
            group: None,
            disabled: false,
            reset: None,
        }
    }

    /// Put under a heading within its page. Keep the rows of one group next to each other.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Greyed out; its control does not take clicks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// While `modified`, a button offers to go back to the default; `f` does that.
    pub fn on_reset(mut self, modified: bool, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.reset = Some((modified, Rc::new(f)));
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

struct SettingsPage {
    title: SharedString,
    icon: SharedString,
    rows: Vec<SettingRow>,
}

/// A settings screen: pages down the side, their rows beside them.
#[derive(IntoElement)]
pub struct Settings {
    id: ElementId,
    pages: Vec<SettingsPage>,
    height: f32,
    search: bool,
    selected: Option<usize>,
    on_select: Option<ValueHandler<usize>>,
}

impl Settings {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Settings {
            id: id.into(),
            pages: Vec::new(),
            height: 320.0,
            search: false,
            selected: None,
            on_select: None,
        }
    }

    /// A box above the page list that finds rows on every page by title or description.
    pub fn searchable(mut self) -> Self {
        self.search = true;
        self
    }

    /// The page on show, decided by the app; pair it with [`Self::on_select`].
    pub fn selected(mut self, page: usize) -> Self {
        self.selected = Some(page);
        self
    }

    /// A page was clicked.
    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    pub fn page(
        mut self,
        title: impl Into<SharedString>,
        icon: impl Into<SharedString>,
        rows: impl IntoIterator<Item = SettingRow>,
    ) -> Self {
        self.pages.push(SettingsPage {
            title: title.into(),
            icon: icon.into(),
            rows: rows.into_iter().collect(),
        });
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

/// The rows of one page, under their group headings.
fn setting_rows(id: &ElementId, page: usize, rows: Vec<SettingRow>, t: &Theme) -> Vec<AnyElement> {
    let mut out = Vec::new();
    let mut group = None;
    for (ix, row) in rows.into_iter().enumerate() {
        if row.group != group {
            group = row.group.clone();
            if let Some(name) = row.group {
                out.push(
                    div()
                        .pt(px(12.0))
                        .text_size(px(11.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(t.fg_muted)
                        .child(name)
                        .into_any_element(),
                );
            }
        }
        let reset = row.reset.filter(|(modified, _)| *modified && !row.disabled);
        let reset = reset.map(|(_, f)| {
            mini(
                sub_id(id, format!("reset-{page}-{ix}")),
                "undo-2",
                t,
                move |window, cx| f(window, cx),
            )
        });
        out.push(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.0))
                .py(px(10.0))
                .border_b_1()
                .border_color(t.border)
                .when(row.disabled, |d| d.opacity(0.45))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().text_color(t.fg).child(row.title))
                        .when_some(row.description, |d, text| {
                            d.child(div().text_size(px(11.0)).text_color(t.fg_subtle).child(text))
                        }),
                )
                .children(reset)
                .child(
                    div()
                        .relative()
                        .flex_none()
                        .child(row.control)
                        // A cover that takes the clicks meant for the control.
                        .when(row.disabled, |d| {
                            d.child(div().absolute().top_0().left_0().size_full().occlude())
                        }),
                )
                .into_any_element(),
        );
    }
    out
}

fn setting_title(t: &Theme, title: SharedString) -> gpui::Div {
    div()
        .text_size(px(15.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.fg)
        .child(title)
}

impl RenderOnce for Settings {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let selected = keyed(sub_id(&id, "page"), window, cx, || 0usize);
        let at = self
            .selected
            .unwrap_or_else(|| *selected.read(cx))
            .min(self.pages.len().saturating_sub(1));
        let search = self.search.then(|| {
            let state = crate::input::text_state(sub_id(&id, "search"), "Search...", window, cx);
            // The bridge repaints as the text changes.
            bridge(sub_id(&id, "search-events"), &state, read_line, window, cx);
            state
        });
        let query = search
            .as_ref()
            .map_or_else(String::new, |s| s.read(cx).value().trim().to_lowercase());
        let mut nav = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(2.0))
            .w(px(150.0))
            .p(px(8.0))
            .border_r_1()
            .border_color(t.border)
            .children(search.as_ref().map(|state| {
                div()
                    .mb(px(4.0))
                    .border_b_1()
                    .border_color(t.border)
                    .child(Input::new(state).appearance(false).bordered(false))
            }));
        let mut shown = Vec::new();
        let on_select = self.on_select;
        for (ix, page) in self.pages.into_iter().enumerate() {
            let on = ix == at && query.is_empty();
            let selected = selected.clone();
            let ink = if on { t.accent } else { t.fg_muted };
            let (search, on_select) = (search.clone(), on_select.clone());
            nav = nav.child(
                div()
                    .id(sub_id(&id, format!("nav-{ix}")))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(8.0))
                    .h(px(30.0))
                    .rounded(px(t.radius - 3.0))
                    .cursor_pointer()
                    .text_color(ink)
                    .when(on, |d| d.bg(t.soft(Tone::Accent)))
                    .when(!on, |d| d.hover(|s| s.bg(t.surface_raised)))
                    .child(Icon::new(page.icon).size(14.0).color(ink))
                    .child(page.title.clone())
                    .on_click(move |_, window, cx| {
                        if let Some(search) = &search {
                            search.update(cx, |s, cx| s.set_value("", window, cx));
                        }
                        update(&selected, cx, |s| *s = ix);
                        if let Some(f) = &on_select {
                            f(&ix, window, cx);
                        }
                    }),
            );
            if query.is_empty() {
                if on {
                    shown.push((ix, page.title, page.rows));
                }
                continue;
            }
            let has = |text: &SharedString| text.to_lowercase().contains(&query);
            let found: Vec<SettingRow> = page
                .rows
                .into_iter()
                .filter(|row| has(&row.title) || row.description.as_ref().is_some_and(has))
                .collect();
            if !found.is_empty() {
                shown.push((ix, page.title, found));
            }
        }
        let nothing = shown.is_empty() && !query.is_empty();
        let sections: Vec<gpui::Div> = shown
            .into_iter()
            .map(|(page, title, rows)| {
                div()
                    .pb(px(8.0))
                    .child(setting_title(&t, title))
                    .children(setting_rows(&id, page, rows, &t))
            })
            .collect();
        let key = if query.is_empty() {
            format!("body-{at}")
        } else {
            "body-found".to_string()
        };
        let body = motion::enter(
            sub_id(&id, key),
            (0.0, 8.0),
            motion::BASE,
            div().children(sections).when(nothing, |d| {
                d.child(div().text_color(t.fg_subtle).child("No settings match"))
            }),
        );
        div()
            .flex()
            .w_full()
            .h(px(self.height))
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .bg(t.surface)
            .overflow_hidden()
            .text_size(px(13.0))
            .child(nav)
            .child(
                div()
                    .id(sub_id(&id, "scroll"))
                    .flex_1()
                    .min_w_0()
                    .p(px(14.0))
                    .overflow_y_scroll()
                    .child(body),
            )
    }
}

// ---------------------------------------------------------------------------
// Questionnaire
// ---------------------------------------------------------------------------

struct Question {
    prompt: SharedString,
    choices: Vec<SharedString>,
}

#[derive(Default)]
struct Answering {
    at: usize,
    answers: Vec<Option<SharedString>>,
    done: bool,
}

/// Questions one at a time, as an assistant asks them before it starts.
#[derive(IntoElement)]
pub struct Questionnaire {
    id: ElementId,
    questions: Vec<Question>,
    on_finish: Option<ValueHandler<Vec<SharedString>>>,
}

impl Questionnaire {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Questionnaire {
            id: id.into(),
            questions: Vec::new(),
            on_finish: None,
        }
    }

    pub fn question<T: Into<SharedString>>(
        mut self,
        prompt: impl Into<SharedString>,
        choices: impl IntoIterator<Item = T>,
    ) -> Self {
        self.questions.push(Question {
            prompt: prompt.into(),
            choices: choices.into_iter().map(Into::into).collect(),
        });
        self
    }

    /// Runs once with one answer per question.
    pub fn on_finish(mut self, f: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static) -> Self {
        self.on_finish = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Questionnaire {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let state = keyed(sub_id(&id, "answers"), window, cx, Answering::default);
        let total = self.questions.len();
        state.update(cx, |s, _| s.answers.resize(total, None));
        let (at, done, answers) = {
            let s = state.read(cx);
            (s.at.min(total.saturating_sub(1)), s.done, s.answers.clone())
        };
        let card = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .w_full()
            .p(px(14.0))
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .bg(t.surface)
            .text_size(px(13.0))
            .text_color(t.fg);
        if total == 0 {
            return card;
        }
        if done {
            let again = state.clone();
            return card
                .children(self.questions.iter().zip(&answers).map(|(q, a)| {
                    div()
                        .child(div().text_size(px(11.0)).text_color(t.fg_subtle).child(q.prompt.clone()))
                        .child(a.clone().unwrap_or_default())
                }))
                .child(
                    Button::new(sub_id(&id, "again"))
                        .label("Start again")
                        .variant(ButtonVariant::Outline)
                        .size(Size::Sm)
                        .on_click(move |_, _, cx| update(&again, cx, |s| *s = Answering::default())),
                );
        }
        let question = &self.questions[at];
        let chosen = answers[at].clone();
        let choices = question.choices.iter().enumerate().map(|(ix, choice)| {
            let on = chosen.as_ref() == Some(choice);
            let (state, value) = (state.clone(), choice.clone());
            div()
                .id(sub_id(&id, format!("choice-{at}-{ix}")))
                .flex()
                .items_center()
                .gap(px(10.0))
                .px(px(10.0))
                .h(px(34.0))
                .rounded(px(t.radius - 3.0))
                .border_1()
                .border_color(if on { t.accent } else { t.border })
                .when(on, |d| d.bg(t.soft(Tone::Accent)))
                .cursor_pointer()
                .hover(|s| s.border_color(t.accent))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(if on { t.accent } else { t.fg_subtle })
                        .child(((b'A' + (ix % 26) as u8) as char).to_string()),
                )
                .child(choice.clone())
                .on_click(move |_, _, cx| {
                    let value = value.clone();
                    update(&state, cx, |s| s.answers[at] = Some(value))
                })
        });
        let back = state.clone();
        let next = state.clone();
        let finish = self.on_finish;
        let last = at + 1 == total;
        card.child(
            div()
                .text_size(px(11.0))
                .text_color(t.fg_subtle)
                .child(format!("Question {} of {total}", at + 1)),
        )
        .child(
            div().h(px(3.0)).rounded(px(2.0)).bg(t.surface_raised).child(
                div()
                    .h_full()
                    .rounded(px(2.0))
                    .w(relative((at + 1) as f32 / total as f32))
                    .bg(t.accent),
            ),
        )
        .child(motion::enter(
            sub_id(&id, format!("question-{at}")),
            (12.0, 0.0),
            motion::BASE,
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(question.prompt.clone()))
                .children(choices),
        ))
        .child(
            div()
                .flex()
                .justify_between()
                .child(
                    Button::new(sub_id(&id, "back"))
                        .label("Back")
                        .variant(ButtonVariant::Ghost)
                        .size(Size::Sm)
                        .disabled(at == 0)
                        .on_click(move |_, _, cx| update(&back, cx, |s| s.at = at.saturating_sub(1))),
                )
                .child(
                    Button::new(sub_id(&id, "next"))
                        .label(if last { "Finish" } else { "Next" })
                        .size(Size::Sm)
                        .disabled(chosen.is_none())
                        .on_click(move |_, window, cx| {
                            update(&next, cx, |s| {
                                if last {
                                    s.done = true;
                                } else {
                                    s.at = at + 1;
                                }
                            });
                            if let Some(finish) = finish.as_ref().filter(|_| last) {
                                let all = next.read(cx).answers.iter().flatten().cloned().collect();
                                finish(&all, window, cx);
                            }
                        }),
                ),
        )
    }
}

// ---------------------------------------------------------------------------
// CodeEditor
// ---------------------------------------------------------------------------

/// An editable source file with line numbers, indent guides and search (Ctrl F).
/// Colours for a language need that `gpui-component` tree-sitter feature.
#[derive(IntoElement)]
pub struct CodeEditor {
    id: ElementId,
    value: SharedString,
    language: SharedString,
    title: Option<SharedString>,
    height: f32,
    controlled: Option<SharedString>,
    readonly: bool,
    disabled: bool,
    line_numbers: bool,
    soft_wrap: bool,
    state: Option<Entity<EditorState>>,
    on_change: Option<ValueHandler<SharedString>>,
}

impl CodeEditor {
    pub fn new(id: impl Into<ElementId>) -> Self {
        CodeEditor {
            id: id.into(),
            value: SharedString::default(),
            language: "text".into(),
            title: None,
            height: 240.0,
            controlled: None,
            readonly: false,
            disabled: false,
            line_numbers: true,
            soft_wrap: true,
            state: None,
            on_change: None,
        }
    }

    /// Set from the app: the editor takes this text whenever it changes between renders.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.controlled = Some(value.into());
        self
    }

    /// The text can be selected and copied but not edited.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Greyed out and not editable.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Numbers beside the lines; on unless turned off.
    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    /// Long lines continue on the next row; on unless turned off.
    pub fn soft_wrap(mut self, soft_wrap: bool) -> Self {
        self.soft_wrap = soft_wrap;
        self
    }

    /// Use a state the app made with `EditorState::new`, to read the text, move the
    /// cursor or add diagnostics. Its language and starting text are its own.
    pub fn state(mut self, state: &Entity<EditorState>) -> Self {
        self.state = Some(state.clone());
        self
    }

    /// The text was edited.
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// The text it starts with.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub fn language(mut self, language: impl Into<SharedString>) -> Self {
        self.language = language.into();
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

impl RenderOnce for CodeEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (value, language) = (
            self.controlled.clone().unwrap_or(self.value),
            self.language,
        );
        let state = match self.state {
            Some(state) => state,
            None => window.use_keyed_state(sub_id(&self.id, "editor"), cx, move |window, cx| {
                EditorState::new(window, cx)
                    .language(language)
                    .default_value(value)
            }),
        };
        if let Some(text) = follow(sub_id(&self.id, "value"), &self.controlled, window, cx)
            && state.read(cx).value() != text
        {
            state.update(cx, |s, cx| s.set_value(text, window, cx));
        }
        // What the state was last told; a new one numbers and wraps its lines.
        let shown = keyed(sub_id(&self.id, "shown"), window, cx, || (true, true));
        let (numbered, wrapped) = *shown.read(cx);
        let (line_numbers, soft_wrap) = (self.line_numbers, self.soft_wrap);
        if (numbered, wrapped) != (line_numbers, soft_wrap) {
            shown.update(cx, |s, _| *s = (line_numbers, soft_wrap));
            state.update(cx, |s, cx| {
                s.set_line_number(line_numbers, window, cx);
                if wrapped != soft_wrap {
                    s.set_soft_wrap(soft_wrap, window, cx);
                }
            });
        }
        let events = bridge(
            sub_id(&self.id, format!("events-{}", state.entity_id())),
            &state,
            |s: &EditorState| s.value(),
            window,
            cx,
        );
        let change = self.on_change;
        events.update(cx, |b, _| b.change = change);
        let lines = state.read(cx).value().lines().count();
        div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .bg(t.surface_sunken)
            .overflow_hidden()
            .when_some(self.title, |d, title| {
                d.child(
                    div()
                        .flex()
                        .justify_between()
                        .px(px(12.0))
                        .py(px(6.0))
                        .border_b_1()
                        .border_color(t.border)
                        .text_size(px(11.0))
                        .text_color(t.fg_muted)
                        .child(title)
                        .child(format!("{lines} lines")),
                )
            })
            .child(
                div()
                    .font_family(t.mono_family.clone())
                    .text_size(px(12.0))
                    .h(px(self.height))
                    .when(self.disabled, |d| d.opacity(0.5))
                    .child(
                        Editor::new(&state)
                            .appearance(false)
                            .readonly(self.readonly)
                            .disabled(self.disabled)
                            .h_full(),
                    ),
            )
    }
}

// ---------------------------------------------------------------------------
// DockLayout
// ---------------------------------------------------------------------------

/// Where a panel is docked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DockSide {
    Left,
    Center,
    Right,
    Bottom,
}

type Body = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// What the dock holds: a title and the app's way of drawing the inside.
struct Pane {
    title: SharedString,
    body: Body,
    focus: FocusHandle,
}

impl EventEmitter<PanelEvent> for Pane {}

impl Focusable for Pane {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme().clone();
        let body = (self.body)(window, cx);
        div()
            .id("pane")
            .track_focus(&self.focus)
            .size_full()
            .overflow_y_scroll()
            .p(px(8.0))
            .text_size(px(12.0))
            .text_color(t.fg_muted)
            .child(body)
    }
}

impl BasePanel for Pane {
    fn panel_name(&self) -> &'static str {
        "glint-pane"
    }

    fn closable(&self, _: &App) -> bool {
        false
    }
}

impl KitPanel for Pane {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.title.clone()
    }
}

struct Dock {
    area: Entity<DockArea>,
    panes: Vec<Entity<Pane>>,
}

/// Panels around a centre, as in an editor. Drag tabs to move or split, drag
/// edges to resize, zoom a panel. Built on the `gpui-component` dock.
#[derive(IntoElement)]
pub struct DockLayout {
    id: ElementId,
    panels: Vec<(DockSide, SharedString, Body)>,
    height: f32,
}

impl DockLayout {
    pub fn new(id: impl Into<ElementId>) -> Self {
        DockLayout {
            id: id.into(),
            panels: Vec::new(),
            height: 360.0,
        }
    }

    /// Add a panel where it starts out. The panels are placed once; what `body`
    /// draws stays up to date.
    pub fn panel<E: IntoElement>(
        mut self,
        side: DockSide,
        title: impl Into<SharedString>,
        body: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        let body: Body = Rc::new(move |window, cx| body(window, cx).into_any_element());
        self.panels.push((side, title.into(), body));
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

impl RenderOnce for DockLayout {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let panels = self.panels;
        let first = panels.clone();
        let name = self.id.to_string();
        let dock = window.use_keyed_state(self.id, cx, move |window, cx| {
            let (area, _) = DockSkin::dock_area(name, None, window, cx);
            let panes: Vec<(DockSide, Entity<Pane>)> = first
                .into_iter()
                .map(|(side, title, body)| {
                    let pane = cx.new(|cx| Pane {
                        title,
                        body,
                        focus: cx.focus_handle(),
                    });
                    (side, pane)
                })
                .collect();
            area.update(cx, |area, cx| {
                for (side, placement, size) in [
                    (DockSide::Center, DockPlacement::Center, 0.0),
                    (DockSide::Left, DockPlacement::Left, 150.0),
                    (DockSide::Right, DockPlacement::Right, 150.0),
                    (DockSide::Bottom, DockPlacement::Bottom, 130.0),
                ] {
                    let mine: Vec<_> = panes.iter().filter(|(at, _)| *at == side).collect();
                    if mine.is_empty() {
                        continue;
                    }
                    let mut tabs = KitLayout::tabs();
                    for (_, pane) in mine {
                        tabs = tabs.panel_view(panel_handle(pane.clone()), cx);
                    }
                    if side == DockSide::Center {
                        area.set_center(tabs, window, cx);
                    } else {
                        area.set_dock(placement, tabs, window, cx);
                        area.set_dock_size(placement, px(size), window, cx);
                        area.set_dock_collapsible(placement, true, window, cx);
                    }
                }
            });
            Dock {
                area,
                panes: panes.into_iter().map(|(_, pane)| pane).collect(),
            }
        });
        // Hand each panel this frame's closure, so it draws the app's current data.
        let panes = dock.read(cx).panes.clone();
        for pane in panes {
            let title = pane.read(cx).title.clone();
            if let Some((_, _, body)) = panels.iter().find(|p| p.1 == title) {
                let body = body.clone();
                pane.update(cx, |pane, cx| {
                    pane.body = body;
                    cx.notify();
                });
            }
        }
        div()
            .w_full()
            .h(px(self.height))
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .overflow_hidden()
            .child(dock.read(cx).area.clone())
    }
}

// ---------------------------------------------------------------------------
// TitleBar
// ---------------------------------------------------------------------------

/// The window's own title bar, with minimise, maximise and close, built on the
/// `gpui-component` title bar. Open the window with [`TitleBar::window_options`].
/// On Linux wrap the window's content in [`window_border`] for shadow and resizing.
#[derive(IntoElement)]
pub struct TitleBar {
    id: ElementId,
    icon: Option<SharedString>,
    title: SharedString,
    subtitle: Option<SharedString>,
    center: Option<AnyElement>,
    actions: Vec<AnyElement>,
    window_controls: bool,
}

impl TitleBar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        TitleBar {
            id: id.into(),
            icon: None,
            title: SharedString::default(),
            subtitle: None,
            center: None,
            actions: Vec::new(),
            window_controls: true,
        }
    }

    /// Window options that leave the title bar to the app.
    pub fn window_options() -> gpui::WindowOptions {
        gpui_kit::component::TitleBar::window_options()
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// Quiet text after the title, such as the open file.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Something in the middle, such as a search box or tabs.
    pub fn center(mut self, center: impl IntoElement) -> Self {
        self.center = Some(center.into_any_element());
        self
    }

    /// A control before the window buttons.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// Hide minimise, maximise and close, for example on a small tool window.
    pub fn window_controls(mut self, visible: bool) -> Self {
        self.window_controls = visible;
        self
    }
}

impl RenderOnce for TitleBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let name = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.0))
            .when_some(self.icon, |d, icon| d.child(Icon::new(icon).size(15.0).color(t.accent)))
            .child(div().font_weight(FontWeight::SEMIBOLD).text_color(t.fg).whitespace_nowrap().child(self.title))
            .when_some(self.subtitle, |d, text| {
                d.child(div().text_color(t.fg_subtle).whitespace_nowrap().child(text))
            });
        gpui_kit::component::TitleBar::new()
            .window_controls(self.window_controls)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .pr(px(8.0))
                    .text_size(px(12.0))
                    .child(motion::enter(sub_id(&self.id, "name"), (-8.0, 0.0), motion::BASE, name))
                    .child(div().flex().justify_center().flex_1().min_w_0().overflow_hidden().children(self.center))
                    // A press on a control must not start dragging the window.
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(px(4.0))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .children(self.actions),
                    ),
            )
    }
}

