//! Pieces of chat and agent interfaces.
//!
//! All text is shown as it is given; for rich answers pass a
//! [`Markdown`](crate::components::text::Markdown) view to [`ChatBubble`] as a child.

use web_time::Instant;
use std::{
    rc::Rc,
    time::Duration,
};

use gpui::{
    AnimationExt as _, ClipboardItem, Focusable as _, ImageSource, ScrollHandle, StyleRefinement,
    Subscription, img,
};
use gpui_kit::component::input::InputEvent;

use crate::components::button::{Button, ButtonVariant, Size};
use crate::input::{Textarea, TextareaState, textarea_state};
use crate::overlay::{floating, probe, trigger_bounds};
use crate::prelude::*;
use crate::presence::presence;
use crate::state::{keyed, sub_id, update};

/// Content that slides open and shut. Its height is measured as it is drawn.
fn collapse(
    id: &ElementId,
    open: bool,
    content: impl IntoElement,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let measured = keyed(sub_id(id, "height"), window, cx, || 0.0f32);
    let full = *measured.read(cx);
    let measure = canvas(
        move |bounds, _, cx| {
            let height = f32::from(bounds.size.height);
            if (*measured.read(cx) - height).abs() > 0.5 {
                update(&measured, cx, |m| *m = height);
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    div()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(div().relative().flex_none().child(content).child(measure))
        .with_spring(
            sub_id(id, "slide"),
            motion::spring(motion::SMOOTH, if open { 1.0 } else { 0.0 }),
            move |el, v| {
                if open && v > 0.995 {
                    el
                } else {
                    el.h(px(full * v.max(0.0)))
                }
            },
        )
        .into_any_element()
}

/// Three dots that hop in turn.
fn hopping_dots(id: &ElementId, colour: Hsla) -> gpui::Div {
    let mut dots = div().flex().items_center().gap(px(4.0)).h(px(14.0));
    for i in 0..3 {
        dots = dots.child(
            div()
                .relative()
                .size(px(6.0))
                .rounded_full()
                .bg(colour)
                .with_animation(
                    sub_id(id, format!("dot{i}")),
                    motion::looping(1100),
                    move |dot, t| {
                        let phase = (t - i as f32 * 0.15).rem_euclid(1.0);
                        let hop = if phase < 0.45 {
                            (phase / 0.45 * std::f32::consts::PI).sin()
                        } else {
                            0.0
                        };
                        dot.top(px(-4.0 * hop)).opacity(0.4 + 0.6 * hop)
                    },
                ),
        );
    }
    dots
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChatRole {
    User,
    Assistant,
    System,
}

/// One message. The user's sits to the right, the assistant's to the left.
#[derive(IntoElement)]
pub struct ChatBubble {
    id: ElementId,
    role: ChatRole,
    text: Option<SharedString>,
    name: Option<SharedString>,
    time: Option<SharedString>,
    copyable: bool,
    children: Vec<AnyElement>,
    avatar: Option<AnyElement>,
    image: Option<ImageSource>,
    reactions: Vec<(SharedString, usize, bool)>,
    on_react: Option<ValueHandler<usize>>,
}

impl ChatBubble {
    pub fn new(id: impl Into<ElementId>, role: ChatRole) -> Self {
        ChatBubble {
            id: id.into(),
            role,
            text: None,
            name: None,
            time: None,
            copyable: false,
            children: Vec::new(),
            avatar: None,
            image: None,
            reactions: Vec::new(),
            on_react: None,
        }
    }

    /// Your own element in place of the round icon.
    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(avatar.into_any_element());
        self
    }

    /// A picture of the sender, cut to a circle.
    pub fn image(mut self, source: impl Into<ImageSource>) -> Self {
        self.image = Some(source.into());
        self
    }

    /// A reaction under the message: its emoji or word, how many chose it, and whether the
    /// reader is one of them.
    pub fn reaction(mut self, label: impl Into<SharedString>, count: usize, mine: bool) -> Self {
        self.reactions.push((label.into(), count, mine));
        self
    }

    /// Told which reaction was clicked.
    pub fn on_react(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_react = Some(Rc::new(f));
        self
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }

    /// Show a copy button under the message.
    pub fn copyable(mut self) -> Self {
        self.copyable = true;
        self
    }
}

impl ParentElement for ChatBubble {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChatBubble {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        if self.role == ChatRole::System {
            let note = div()
                .flex()
                .flex_none()
                .justify_center()
                .text_size(px(11.0))
                .text_color(t.fg_subtle)
                .when_some(self.text, |d, text| d.child(text))
                .children(self.children);
            return motion::enter(sub_id(&self.id, "enter"), (0.0, 6.0), motion::BASE, note)
                .into_any_element();
        }
        let mine = self.role == ChatRole::User;
        let avatar = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(28.0))
            .rounded_full()
            .bg(if mine {
                t.surface_raised
            } else {
                t.soft(Tone::Accent)
            })
            .child(
                Icon::new(if mine { "user" } else { "sparkles" })
                    .size(14.0)
                    .color(if mine { t.fg_muted } else { t.accent }),
            );
        let avatar = match (self.avatar, self.image) {
            (Some(own), _) => div().flex_none().child(own).into_any_element(),
            (None, Some(source)) => img(source)
                .flex_none()
                .size(px(28.0))
                .rounded_full()
                .into_any_element(),
            (None, None) => avatar.into_any_element(),
        };
        let reactions = (!self.reactions.is_empty()).then(|| {
            let mut row = div().flex().flex_wrap().gap(px(4.0));
            for (ix, (label, count, chosen)) in self.reactions.into_iter().enumerate() {
                let react = self.on_react.clone();
                row = row.child(
                    div()
                        .id(sub_id(&self.id, format!("reaction-{ix}")))
                        .flex()
                        .gap(px(4.0))
                        .px(px(8.0))
                        .h(px(22.0))
                        .items_center()
                        .rounded_full()
                        .border_1()
                        .text_size(px(11.0))
                        .map(|d| {
                            if chosen {
                                d.border_color(t.accent).bg(t.soft(Tone::Accent))
                            } else {
                                d.border_color(t.border).bg(t.surface)
                            }
                        })
                        .child(label)
                        .child(count.to_string())
                        .when_some(react, |d, react| {
                            d.cursor_pointer()
                                .tab_index(0)
                                .on_click(move |_, window, cx| react(&ix, window, cx))
                        }),
                );
            }
            row
        });
        let meta = (self.name.is_some() || self.time.is_some()).then(|| {
            div()
                .flex()
                .gap_2()
                .text_size(px(11.0))
                .text_color(t.fg_subtle)
                .when_some(self.name, |d, name| d.child(name))
                .when_some(self.time, |d, time| d.child(time))
        });
        let copy = self.text.clone().filter(|_| self.copyable).map(|text| {
            let copied = keyed(sub_id(&self.id, "copied"), window, cx, || false);
            let done = *copied.read(cx);
            Button::new(sub_id(&self.id, "copy"))
                .icon(if done { "check" } else { "copy" })
                .variant(ButtonVariant::Ghost)
                .tone(Tone::Neutral)
                .size(Size::Sm)
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                    update(&copied, cx, |c| *c = true);
                })
        });
        let bubble = div()
            .flex()
            .flex_col()
            .gap_2()
            .px(px(14.0))
            .py(px(10.0))
            .rounded(px(t.radius + 6.0))
            .line_height(relative(1.5))
            .map(|d| {
                if mine {
                    d.bg(t.accent).text_color(t.accent_fg).rounded_br(px(4.0))
                } else {
                    d.bg(t.surface_raised).text_color(t.fg).rounded_bl(px(4.0))
                }
            })
            .when_some(self.text, |d, text| d.child(text))
            .children(self.children);
        let body = div()
            .flex()
            .flex_col()
            .gap_1()
            .min_w_0()
            .max_w(relative(0.8))
            .map(|d| if mine { d.items_end() } else { d.items_start() })
            .when_some(meta, |d, meta| d.child(meta))
            .child(bubble)
            .children(reactions)
            .when_some(copy, |d, copy| d.child(copy));
        let line = div().flex().flex_none().w_full().gap_2().items_start().map(|d| {
            if mine {
                d.justify_end().child(body).child(avatar)
            } else {
                d.child(avatar).child(body)
            }
        });
        motion::enter(sub_id(&self.id, "enter"), (0.0, 10.0), motion::BASE, line).into_any_element()
    }
}

/// Whether the last row of a scrolled list is in view.
fn at_end(handle: &ScrollHandle) -> bool {
    f32::from(handle.max_offset().y) + f32::from(handle.offset().y) <= 8.0
}

/// A scrolling column of messages that stays with the newest one, also while it grows, until
/// the reader scrolls up. A button then takes them back.
#[derive(IntoElement)]
pub struct MessageList {
    id: ElementId,
    base: gpui::Div,
    children: Vec<AnyElement>,
    handle: Option<ScrollHandle>,
}

impl MessageList {
    pub fn new(id: impl Into<ElementId>) -> Self {
        MessageList {
            id: id.into(),
            base: div(),
            children: Vec::new(),
            handle: None,
        }
    }

    /// Use your own handle, to read or set the position from code.
    pub fn handle(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

impl Styled for MessageList {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl ParentElement for MessageList {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MessageList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = match self.handle {
            Some(handle) => handle,
            None => keyed(sub_id(&self.id, "scroll"), window, cx, ScrollHandle::new)
                .read(cx)
                .clone(),
        };
        let stuck = keyed(sub_id(&self.id, "stuck"), window, cx, || true);
        let follow = *stuck.read(cx);
        if follow {
            handle.scroll_to_bottom();
        }
        let (wheel, wheel_handle) = (stuck.clone(), handle.clone());
        let list = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .flex_auto()
            .min_h_0()
            .gap_3()
            .overflow_y_scroll()
            .track_scroll(&handle)
            .on_scroll(move |event, window, cx| {
                let up = event.delta.pixel_delta(px(16.0)).y > px(0.0);
                let (stuck, handle) = (wheel.clone(), wheel_handle.clone());
                // After the list itself has moved.
                window.defer(cx, move |_, cx| {
                    // With nothing to scroll there is nothing to leave.
                    let now = if up {
                        handle.max_offset().y <= px(0.5)
                    } else {
                        at_end(&handle)
                    };
                    if *stuck.read(cx) != now {
                        update(&stuck, cx, |s| *s = now);
                    }
                });
            })
            .children(self.children);
        self.base
            .relative()
            .flex()
            .flex_col()
            .child(list)
            .when(!follow && !at_end(&handle), |d| {
                d.child(
                    div()
                        .absolute()
                        .bottom(px(8.0))
                        .left_0()
                        .w_full()
                        .flex()
                        .justify_center()
                        .child(
                            Button::new(sub_id(&self.id, "latest"))
                                .icon("arrow-down")
                                .label("Jump to latest")
                                .variant(ButtonVariant::Secondary)
                                .size(Size::Sm)
                                .pill()
                                .on_click(move |_, _, cx| update(&stuck, cx, |s| *s = true)),
                        ),
                )
            })
    }
}

struct PromptWiring {
    on_submit: Option<ValueHandler<SharedString>>,
    busy: bool,
    _enter: Subscription,
}

/// Hand the text over and empty the field. Does nothing when empty or busy.
fn send(
    field: &Entity<TextareaState>,
    on_submit: Option<ValueHandler<SharedString>>,
    busy: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let value = field.read(cx).value();
    let text = value.trim();
    if busy || text.is_empty() {
        return;
    }
    let text = SharedString::from(text.to_string());
    field.update(cx, |s, cx| s.set_value("", window, cx));
    if let Some(on_submit) = on_submit {
        on_submit(&text, window, cx);
    }
}

/// The box a prompt is typed into. Enter sends, Shift+Enter starts a new line.
/// Children are placed in the toolbar, left of the send button.
#[derive(IntoElement)]
pub struct PromptInput {
    id: ElementId,
    placeholder: SharedString,
    busy: bool,
    attachments: Vec<SharedString>,
    on_submit: Option<ValueHandler<SharedString>>,
    on_stop: Option<Handler>,
    on_attach: Option<Handler>,
    on_remove_attachment: Option<ValueHandler<usize>>,
    children: Vec<AnyElement>,
}

impl PromptInput {
    pub fn new(id: impl Into<ElementId>) -> Self {
        PromptInput {
            id: id.into(),
            placeholder: "Ask anything".into(),
            busy: false,
            attachments: Vec::new(),
            on_submit: None,
            on_stop: None,
            on_attach: None,
            on_remove_attachment: None,
            children: Vec::new(),
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// While an answer is being written the send button becomes a stop button.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    pub fn attachments(mut self, names: impl IntoIterator<Item = SharedString>) -> Self {
        self.attachments = names.into_iter().collect();
        self
    }

    pub fn on_submit(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(f));
        self
    }

    pub fn on_stop(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_stop = Some(Rc::new(f));
        self
    }

    pub fn on_attach(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_attach = Some(Rc::new(f));
        self
    }

    pub fn on_remove_attachment(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_remove_attachment = Some(Rc::new(f));
        self
    }
}

impl ParentElement for PromptInput {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PromptInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let field = textarea_state(
            sub_id(&self.id, "text"),
            self.placeholder.clone(),
            (1, 6),
            window,
            cx,
        );
        let subscribed = field.clone();
        let wiring = window.use_keyed_state(sub_id(&self.id, "wiring"), cx, move |window, cx| {
            subscribed.update(cx, |s, cx| s.set_submit_on_enter(true, cx));
            let enter = cx.subscribe_in(
                &subscribed,
                window,
                |this: &mut PromptWiring, field, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { shift: false, .. } = event {
                        send(field, this.on_submit.clone(), this.busy, window, cx);
                    }
                },
            );
            PromptWiring {
                on_submit: None,
                busy: false,
                _enter: enter,
            }
        });
        let (on_submit, busy) = (self.on_submit.clone(), self.busy);
        wiring.update(cx, |w, _| {
            w.on_submit = on_submit;
            w.busy = busy;
        });

        let empty = field.read(cx).value().trim().is_empty();
        let focused = field.focus_handle(cx).is_focused(window);

        let mut chips = div().flex().flex_wrap().gap_2();
        for (ix, name) in self.attachments.iter().enumerate() {
            let remove = self.on_remove_attachment.clone();
            let chip = div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .pl_2()
                .pr_1()
                .py(px(3.0))
                .rounded(px(8.0))
                .bg(t.surface_raised)
                .text_size(px(12.0))
                .child(Icon::new("file-text").size(13.0).color(t.fg_muted))
                .child(name.clone())
                .child(
                    div()
                        .id(sub_id(&self.id, format!("remove{ix}")))
                        .p(px(2.0))
                        .rounded(px(4.0))
                        .cursor_pointer()
                        .hover(|s| s.bg(t.border))
                        .child(Icon::new("x").size(12.0).color(t.fg_muted))
                        .when_some(remove, |d, remove| {
                            d.on_click(move |_, window, cx| remove(&ix, window, cx))
                        }),
                );
            chips = chips.child(motion::enter(
                sub_id(&self.id, format!("chip-{name}")),
                (0.0, 6.0),
                motion::BASE,
                chip,
            ));
        }

        let attach = self.on_attach.map(|attach| {
            Button::new(sub_id(&self.id, "attach"))
                .icon("paperclip")
                .variant(ButtonVariant::Ghost)
                .tone(Tone::Neutral)
                .size(Size::Sm)
                .on_click(move |_, window, cx| attach(window, cx))
        });
        let action = if busy {
            let stop = self.on_stop;
            Button::new(sub_id(&self.id, "stop"))
                .icon("square")
                .tone(Tone::Neutral)
                .size(Size::Sm)
                .pill()
                .on_click(move |_, window, cx| {
                    if let Some(stop) = &stop {
                        stop(window, cx);
                    }
                })
        } else {
            let (field, on_submit) = (field.clone(), self.on_submit);
            Button::new(sub_id(&self.id, "send"))
                .icon("arrow-up")
                .size(Size::Sm)
                .pill()
                .disabled(empty)
                .on_click(move |_, window, cx| send(&field, on_submit.clone(), false, window, cx))
        };

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .gap_2()
            .p_2()
            .rounded(px(t.radius + 8.0))
            .border_1()
            .border_color(if focused { t.accent } else { t.border_strong })
            .bg(t.surface)
            .shadow(t.shadow_md())
            .when(!self.attachments.is_empty(), |d| d.child(chips))
            .child(Textarea::new(&field).appearance(false).bordered(false))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when_some(attach, |d, attach| d.child(attach))
                    .children(self.children)
                    .child(div().flex_1())
                    .child(action),
            )
    }
}

/// Follow-up prompts to click, arriving one after another.
#[derive(IntoElement)]
pub struct SuggestionChips {
    id: ElementId,
    suggestions: Vec<SharedString>,
    on_select: Option<ValueHandler<SharedString>>,
}

impl SuggestionChips {
    pub fn new(
        id: impl Into<ElementId>,
        suggestions: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        SuggestionChips {
            id: id.into(),
            suggestions: suggestions.into_iter().map(Into::into).collect(),
            on_select: None,
        }
    }

    pub fn on_select(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for SuggestionChips {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let count = self.suggestions.len();
        let mut row = div().flex().flex_wrap().gap_2();
        for (ix, text) in self.suggestions.into_iter().enumerate() {
            let select = self.on_select.clone();
            let value = text.clone();
            let chip = div()
                .id(sub_id(&self.id, ix))
                .flex()
                .items_center()
                .gap(px(6.0))
                .px_3()
                .py(px(6.0))
                .rounded_full()
                .border_1()
                .border_color(t.border_strong)
                .cursor_pointer()
                .text_size(px(12.0))
                .hover(|s| s.bg(t.soft(Tone::Accent)).border_color(t.accent))
                .active(|s| s.opacity(0.7))
                .child(Icon::new("sparkles").size(12.0).color(t.accent))
                .child(text)
                .when_some(select, |d, select| {
                    d.on_click(move |_, window, cx| select(&value, window, cx))
                });
            row = row.child(div().relative().child(chip).with_animation(
                sub_id(&self.id, format!("in{ix}")),
                motion::linear(500),
                move |el, run| {
                    let v = motion::stagger(run, ix, count);
                    el.top(px(10.0 * (1.0 - v))).opacity(v)
                },
            ));
        }
        row
    }
}

/// Shown while nothing has been answered yet: hopping dots and a label with light running
/// through it.
#[derive(IntoElement)]
pub struct ThinkingIndicator {
    id: ElementId,
    label: SharedString,
}

impl ThinkingIndicator {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ThinkingIndicator {
            id: id.into(),
            label: "Thinking".into(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for ThinkingIndicator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let letters: Vec<SharedString> = self
            .label
            .chars()
            .map(|c| SharedString::from(c.to_string()))
            .collect();
        let count = letters.len().max(1) as f32;
        let (dim, lit) = (t.fg_subtle, t.fg);
        let mut label = div().flex().whitespace_nowrap();
        for (ix, letter) in letters.into_iter().enumerate() {
            label = label.child(div().child(letter).with_animation(
                sub_id(&self.id, format!("letter{ix}")),
                motion::looping(1800),
                move |el, run| {
                    // The light starts off the left end and leaves past the right one.
                    let head = run * (count + 8.0) - 4.0;
                    let near = (1.0 - (ix as f32 - head).abs() / 4.0).max(0.0);
                    el.text_color(motion::mix(dim, lit, near))
                },
            ));
        }
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(hopping_dots(&self.id, t.accent))
            .child(label)
    }
}

struct Stream {
    text: SharedString,
    /// Characters revealed so far.
    shown: f32,
    last: Instant,
}

/// Text that writes itself out. Text appended later carries on from where it was.
#[derive(IntoElement)]
pub struct StreamingText {
    id: ElementId,
    text: SharedString,
    speed: f32,
}

impl StreamingText {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        StreamingText {
            id: id.into(),
            text: text.into(),
            speed: 60.0,
        }
    }

    /// Characters a second.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed.max(1.0);
        self
    }
}

impl RenderOnce for StreamingText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stream = keyed(sub_id(&self.id, "stream"), window, cx, || Stream {
            text: SharedString::default(),
            shown: 0.0,
            last: Instant::now(),
        });
        let total = self.text.chars().count() as f32;
        let still = cx.reduce_motion();
        let shown = stream.update(cx, |s, _| {
            if !self.text.starts_with(s.text.as_ref()) {
                s.shown = 0.0;
            }
            // A long pause (nothing new to show) must not turn into a jump.
            let step = s.last.elapsed().min(Duration::from_millis(100));
            s.last = Instant::now();
            s.text = self.text.clone();
            s.shown = if still {
                total
            } else {
                (s.shown + step.as_secs_f32() * self.speed).min(total)
            };
            s.shown
        });
        let writing = shown < total;
        let visible = if writing {
            window.request_animation_frame();
            let mut part: String = self.text.chars().take(shown as usize).collect();
            part.push('▍');
            SharedString::from(part)
        } else {
            self.text
        };
        div().line_height(relative(1.5)).child(visible)
    }
}

/// The model's reasoning, folded away once it has finished.
#[derive(IntoElement)]
pub struct ReasoningPanel {
    id: ElementId,
    text: SharedString,
    running: bool,
    seconds: Option<u32>,
}

impl ReasoningPanel {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        ReasoningPanel {
            id: id.into(),
            text: text.into(),
            running: false,
            seconds: None,
        }
    }

    /// Still reasoning: the panel is open unless the reader closes it.
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    pub fn seconds(mut self, seconds: u32) -> Self {
        self.seconds = Some(seconds);
        self
    }
}

impl RenderOnce for ReasoningPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        // What the reader chose, if they clicked.
        let chosen = keyed(sub_id(&self.id, "open"), window, cx, || None::<bool>);
        let open = chosen.read(cx).unwrap_or(self.running);
        let title: AnyElement = if self.running {
            ThinkingIndicator::new(sub_id(&self.id, "thinking"))
                .label("Reasoning")
                .into_any_element()
        } else {
            let label = match self.seconds {
                Some(s) => format!("Thought for {s} seconds"),
                None => "Thought about it".to_string(),
            };
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(Icon::new("brain").size(14.0).color(t.fg_muted))
                .child(label)
                .into_any_element()
        };
        let header = div()
            .id(sub_id(&self.id, "header"))
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .text_color(t.fg_muted)
            .hover(|s| s.text_color(t.fg))
            .child(title)
            .child(
                Icon::new("chevron-down")
                    .size(14.0)
                    .color(t.fg_subtle)
                    .rotate(if open { 0.5 } else { 0.0 }),
            )
            .on_click(move |_, _, cx| update(&chosen, cx, |c| *c = Some(!open)));
        let body = div()
            .mt_2()
            .pl_3()
            .border_l_2()
            .border_color(t.border_strong)
            .text_color(t.fg_muted)
            .text_size(px(12.0))
            .line_height(relative(1.6))
            .child(self.text);
        div()
            .flex()
            .flex_col()
            .flex_none()
            .child(header)
            .child(collapse(&self.id, open, body, window, cx))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ToolStatus {
    Pending,
    #[default]
    Running,
    Done,
    Failed,
}

/// The mark in front of a tool call or a plan step.
fn status_icon(status: ToolStatus, t: &Theme) -> Icon {
    let (name, colour) = match status {
        ToolStatus::Pending => ("circle-dashed", t.fg_subtle),
        ToolStatus::Running => ("loader-circle", t.accent),
        ToolStatus::Done => ("circle-check", t.success),
        ToolStatus::Failed => ("circle-x", t.danger),
    };
    let icon = Icon::new(name).size(16.0).color(colour);
    if status == ToolStatus::Running {
        icon.spin()
    } else {
        icon
    }
}

fn mono_block(title: &'static str, text: SharedString, t: &Theme) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().text_size(px(11.0)).text_color(t.fg_subtle).child(title))
        .child(
            div()
                .p_2()
                .rounded(px(8.0))
                .bg(t.surface_sunken)
                .font_family(t.mono_family.clone())
                .text_size(px(12.0))
                .child(text),
        )
}

/// A tool the agent ran; click to see what went in and came out.
#[derive(IntoElement)]
pub struct ToolCallCard {
    id: ElementId,
    name: SharedString,
    summary: Option<SharedString>,
    status: ToolStatus,
    input: Option<SharedString>,
    output: Option<SharedString>,
}

impl ToolCallCard {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        ToolCallCard {
            id: id.into(),
            name: name.into(),
            summary: None,
            status: ToolStatus::Running,
            input: None,
            output: None,
        }
    }

    pub fn summary(mut self, summary: impl Into<SharedString>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    pub fn status(mut self, status: ToolStatus) -> Self {
        self.status = status;
        self
    }

    pub fn input(mut self, input: impl Into<SharedString>) -> Self {
        self.input = Some(input.into());
        self
    }

    pub fn output(mut self, output: impl Into<SharedString>) -> Self {
        self.output = Some(output.into());
        self
    }
}

impl RenderOnce for ToolCallCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let open = keyed(sub_id(&self.id, "open"), window, cx, || false);
        let is_open = *open.read(cx);
        let header = div()
            .id(sub_id(&self.id, "header"))
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .py_2()
            .cursor_pointer()
            .hover(|s| s.bg(t.surface_raised))
            .child(status_icon(self.status, &t))
            .child(
                div()
                    .font_family(t.mono_family.clone())
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.name),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(12.0))
                    .text_color(t.fg_muted)
                    .when_some(self.summary, |d, summary| d.child(summary)),
            )
            .child(
                Icon::new("chevron-down")
                    .size(14.0)
                    .color(t.fg_subtle)
                    .rotate(if is_open { 0.5 } else { 0.0 }),
            )
            .on_click(move |_, _, cx| update(&open, cx, |o| *o = !*o));
        let body = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .border_t_1()
            .border_color(t.border)
            .when_some(self.input, |d, text| d.child(mono_block("Input", text, &t)))
            .when_some(self.output, |d, text| d.child(mono_block("Output", text, &t)));
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .overflow_hidden()
            .rounded(px(t.radius))
            .border_1()
            .border_color(if self.status == ToolStatus::Failed {
                t.danger.opacity(0.6)
            } else {
                t.border
            })
            .bg(t.surface)
            .child(header)
            .child(collapse(&self.id, is_open, body, window, cx))
    }
}

struct PlanStep {
    title: SharedString,
    detail: Option<SharedString>,
    status: ToolStatus,
}

/// A numbered plan with a line joining the steps.
#[derive(IntoElement)]
pub struct PlanSteps {
    id: ElementId,
    steps: Vec<PlanStep>,
}

impl PlanSteps {
    pub fn new(id: impl Into<ElementId>) -> Self {
        PlanSteps {
            id: id.into(),
            steps: Vec::new(),
        }
    }

    pub fn step(mut self, title: impl Into<SharedString>, status: ToolStatus) -> Self {
        self.steps.push(PlanStep {
            title: title.into(),
            detail: None,
            status,
        });
        self
    }

    /// A line under the step added last.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        if let Some(step) = self.steps.last_mut() {
            step.detail = Some(detail.into());
        }
        self
    }
}

impl RenderOnce for PlanSteps {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let done = self.steps.iter().filter(|s| s.status == ToolStatus::Done).count();
        let count = self.steps.len();
        let share = done as f32 / count.max(1) as f32;
        let success = t.success;
        let bar = div()
            .h(px(4.0))
            .w_full()
            .rounded_full()
            .bg(t.surface_sunken)
            .child(div().h_full().rounded_full().bg(success).with_spring(
                sub_id(&self.id, "progress"),
                motion::spring(motion::SMOOTH, share),
                |el, v| el.w(relative(v.clamp(0.0, 1.0))),
            ));
        let mut list = div().flex().flex_col().gap_1().child(
            div()
                .flex()
                .justify_between()
                .text_size(px(12.0))
                .text_color(t.fg_muted)
                .child("Plan")
                .child(format!("{done} of {count}")),
        );
        list = list.child(bar).child(div().h(px(6.0)));
        for (ix, step) in self.steps.into_iter().enumerate() {
            let joint = (ix + 1 < count).then(|| {
                div()
                    .flex_1()
                    .w(px(2.0))
                    .min_h(px(8.0))
                    .my(px(3.0))
                    .rounded_full()
                    .bg(if step.status == ToolStatus::Done {
                        t.success.opacity(0.5)
                    } else {
                        t.border
                    })
            });
            list = list.child(
                div()
                    .flex()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(status_icon(step.status, &t))
                            .when_some(joint, |d, joint| d.child(joint)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .pb_2()
                            .child(
                                div()
                                    .text_color(match step.status {
                                        ToolStatus::Pending => t.fg_subtle,
                                        ToolStatus::Done => t.fg_muted,
                                        _ => t.fg,
                                    })
                                    .when(step.status == ToolStatus::Done, |d| d.line_through())
                                    .child(step.title),
                            )
                            .when_some(step.detail, |d, detail| {
                                d.child(div().text_size(px(12.0)).text_color(t.fg_subtle).child(detail))
                            }),
                    ),
            );
        }
        list
    }
}

/// A page an answer was taken from.
#[derive(Clone, Debug)]
pub struct Source {
    pub title: SharedString,
    pub url: SharedString,
    pub snippet: SharedString,
}

impl Source {
    pub fn new(
        title: impl Into<SharedString>,
        url: impl Into<SharedString>,
        snippet: impl Into<SharedString>,
    ) -> Self {
        Source {
            title: title.into(),
            url: url.into(),
            snippet: snippet.into(),
        }
    }

    /// The site name in the address.
    pub fn domain(&self) -> SharedString {
        let rest = self
            .url
            .split_once("://")
            .map_or(self.url.as_ref(), |(_, rest)| rest);
        let host = rest.split('/').next().unwrap_or(rest);
        SharedString::from(host.trim_start_matches("www.").to_string())
    }
}

/// The card for one source; clicking opens it in the browser.
fn source_card(id: ElementId, number: usize, source: &Source, t: &Theme) -> gpui::Stateful<gpui::Div> {
    let url = source.url.clone();
    div()
        .id(id)
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .rounded(px(t.radius))
        .border_1()
        .border_color(t.border)
        .bg(t.surface)
        .cursor_pointer()
        .hover(|s| s.border_color(t.accent))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .text_size(px(11.0))
                .text_color(t.fg_subtle)
                .child(Icon::new("globe").size(12.0).color(t.fg_subtle))
                .child(source.domain())
                .child(div().flex_1())
                .child(number.to_string()),
        )
        .child(
            div()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .child(source.title.clone()),
        )
        .child(
            div()
                .line_clamp(2)
                .text_size(px(12.0))
                .text_color(t.fg_muted)
                .child(source.snippet.clone()),
        )
        .on_click(move |_, _, cx| cx.open_url(&url))
}

/// "3 sources", opening into a row of cards.
#[derive(IntoElement)]
pub struct SourcesList {
    id: ElementId,
    sources: Vec<Source>,
}

impl SourcesList {
    pub fn new(id: impl Into<ElementId>, sources: impl IntoIterator<Item = Source>) -> Self {
        SourcesList {
            id: id.into(),
            sources: sources.into_iter().collect(),
        }
    }
}

impl RenderOnce for SourcesList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let open = keyed(sub_id(&self.id, "open"), window, cx, || false);
        let is_open = *open.read(cx);
        let count = self.sources.len();
        let header = div()
            .id(sub_id(&self.id, "header"))
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .text_color(t.fg_muted)
            .hover(|s| s.text_color(t.fg))
            .child(Icon::new("globe").size(14.0).color(t.fg_muted))
            .child(format!("{count} sources"))
            .child(
                Icon::new("chevron-down")
                    .size(14.0)
                    .color(t.fg_subtle)
                    .rotate(if is_open { 0.5 } else { 0.0 }),
            )
            .on_click(move |_, _, cx| update(&open, cx, |o| *o = !*o));
        let mut cards = div().flex().flex_wrap().gap_2().pt_2();
        for (ix, source) in self.sources.iter().enumerate() {
            cards = cards.child(source_card(sub_id(&self.id, ix), ix + 1, source, &t).w(px(220.0)));
        }
        div()
            .flex()
            .flex_col()
            .flex_none()
            .child(header)
            .child(collapse(&self.id, is_open, cards, window, cx))
    }
}

/// A small number inside a sentence that shows its source on hover. Put it in a wrapping row
/// with the words around it.
#[derive(IntoElement)]
pub struct InlineCitation {
    id: ElementId,
    number: usize,
    source: Source,
}

impl InlineCitation {
    pub fn new(id: impl Into<ElementId>, number: usize, source: Source) -> Self {
        InlineCitation {
            id: id.into(),
            number,
            source,
        }
    }
}

impl RenderOnce for InlineCitation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let hovered = keyed(sub_id(&self.id, "hover"), window, cx, || false);
        let bounds = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let at = bounds.read(cx).0;
        let show = *hovered.read(cx);
        let phase = presence(
            sub_id(&self.id, "presence"),
            show,
            Duration::from_millis(motion::FAST),
            window,
            cx,
        );
        let card = phase.map(|phase| {
            let panel = div()
                .relative()
                .w(px(260.0))
                .rounded(px(t.radius))
                .bg(t.surface)
                .shadow(t.shadow_lg())
                .text_color(t.fg)
                .child(source_card(
                    sub_id(&self.id, "card"),
                    self.number,
                    &self.source,
                    &t,
                ))
                .with_animation(
                    sub_id(&self.id, phase.key()),
                    motion::once(motion::FAST),
                    move |el, run| {
                        let v = phase.visibility(run);
                        el.top(px(4.0 * (1.0 - v))).opacity(v)
                    },
                );
            floating(at, Anchor::BottomCenter, Anchor::TopCenter, -6.0, panel)
        });
        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .min_w(px(18.0))
            .h(px(16.0))
            .px(px(4.0))
            .rounded(px(5.0))
            .cursor_pointer()
            .text_size(px(10.0))
            .font_weight(FontWeight::BOLD)
            .bg(t.soft(Tone::Accent))
            .text_color(t.accent)
            .child(self.number.to_string())
            .child(probe(&bounds))
            .on_hover(move |over, _, cx| {
                let over = *over;
                update(&hovered, cx, |h| *h = over);
            })
            .on_click({
                let url = self.source.url.clone();
                move |_, _, cx| cx.open_url(&url)
            })
            .when_some(card, |d, card| d.child(card))
    }
}

/// One choice in a [`ModelSelector`].
#[derive(Clone, Debug)]
pub struct ModelOption {
    pub name: SharedString,
    pub description: SharedString,
    pub icon: SharedString,
}

impl ModelOption {
    pub fn new(
        name: impl Into<SharedString>,
        description: impl Into<SharedString>,
        icon: impl Into<SharedString>,
    ) -> Self {
        ModelOption {
            name: name.into(),
            description: description.into(),
            icon: icon.into(),
        }
    }
}

/// A compact dropdown of models. The chosen one is marked with a tint.
#[derive(IntoElement)]
pub struct ModelSelector {
    id: ElementId,
    options: Vec<ModelOption>,
    selected: usize,
    on_change: Option<ValueHandler<usize>>,
}

impl ModelSelector {
    pub fn new(id: impl Into<ElementId>, options: impl IntoIterator<Item = ModelOption>) -> Self {
        ModelSelector {
            id: id.into(),
            options: options.into_iter().collect(),
            selected: 0,
            on_change: None,
        }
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

impl RenderOnce for ModelSelector {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let open = keyed(sub_id(&self.id, "open"), window, cx, || false);
        let is_open = *open.read(cx);
        let bounds = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let at = bounds.read(cx).0;
        let phase = presence(
            sub_id(&self.id, "presence"),
            is_open,
            Duration::from_millis(motion::FAST),
            window,
            cx,
        );
        let current = self.options.get(self.selected).cloned();
        let menu = phase.map(|phase| {
            let mut panel = div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .w(px(250.0))
                .p_1()
                .rounded(px(t.radius))
                .border_1()
                .border_color(t.border)
                .bg(t.surface)
                .text_color(t.fg)
                .shadow(t.shadow_lg())
                .on_mouse_down_out({
                    let open = open.clone();
                    move |event, _, cx| {
                        // A press on the trigger is left to the trigger, which toggles.
                        if !at.contains(&event.position) {
                            update(&open, cx, |o| *o = false);
                        }
                    }
                });
            for (ix, option) in self.options.iter().enumerate() {
                let open = open.clone();
                let change = self.on_change.clone();
                let on = ix == self.selected;
                panel = panel.child(
                    div()
                        .id(sub_id(&self.id, ix))
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .py(px(6.0))
                        .rounded(px(t.radius - 4.0))
                        .cursor_pointer()
                        .when(on, |d| d.bg(t.soft(Tone::Accent)))
                        .when(!on, |d| d.hover(|s| s.bg(t.surface_raised)))
                        .child(Icon::new(option.icon.clone()).size(16.0).color(if on {
                            t.accent
                        } else {
                            t.fg_muted
                        }))
                        .child(
                            div().flex().flex_col().child(option.name.clone()).child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(t.fg_subtle)
                                    .child(option.description.clone()),
                            ),
                        )
                        .on_click(move |_, window, cx| {
                            update(&open, cx, |o| *o = false);
                            if let Some(change) = &change {
                                change(&ix, window, cx);
                            }
                        }),
                );
            }
            let panel = div().relative().child(panel).with_animation(
                sub_id(&self.id, phase.key()),
                motion::once(motion::FAST),
                move |el, run| {
                    let v = phase.visibility(run);
                    el.top(px(-6.0 * (1.0 - v))).opacity(v)
                },
            );
            floating(at, Anchor::TopLeft, Anchor::BottomLeft, 6.0, panel)
        });
        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.0))
            .h(px(28.0))
            .px_2()
            .rounded(px(8.0))
            .cursor_pointer()
            .text_size(px(12.0))
            .hover(|s| s.bg(t.surface_raised))
            .when_some(current, |d, option| {
                d.child(Icon::new(option.icon).size(14.0).color(t.accent))
                    .child(option.name)
            })
            .child(
                Icon::new("chevron-down")
                    .size(13.0)
                    .color(t.fg_subtle)
                    .rotate(if is_open { 0.5 } else { 0.0 }),
            )
            .child(probe(&bounds))
            .on_click(move |_, _, cx| update(&open, cx, |o| *o = !*o))
            .when_some(menu, |d, menu| d.child(menu))
    }
}

/// One line of a [`Terminal`].
#[derive(Clone, Debug)]
pub enum TermLine {
    Command(SharedString),
    Output(SharedString),
    Success(SharedString),
    Error(SharedString),
}

impl TermLine {
    fn text(&self) -> &SharedString {
        match self {
            TermLine::Command(t) | TermLine::Output(t) | TermLine::Success(t) | TermLine::Error(t) => t,
        }
    }

    /// Seconds it takes to appear.
    fn duration(&self) -> f32 {
        match self {
            TermLine::Command(t) => 0.3 + t.chars().count() as f32 / 30.0,
            _ => 0.18,
        }
    }
}

/// A terminal window, optionally typing itself out.
#[derive(IntoElement)]
pub struct Terminal {
    id: ElementId,
    title: SharedString,
    lines: Vec<TermLine>,
    typing: bool,
    height: f32,
}

impl Terminal {
    pub fn new(id: impl Into<ElementId>, lines: impl IntoIterator<Item = TermLine>) -> Self {
        Terminal {
            id: id.into(),
            title: "Terminal".into(),
            lines: lines.into_iter().collect(),
            typing: false,
            height: 220.0,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn typing(mut self, typing: bool) -> Self {
        self.typing = typing;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

impl RenderOnce for Terminal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let started = keyed(sub_id(&self.id, "start"), window, cx, Instant::now);
        let scroll = keyed(sub_id(&self.id, "scroll"), window, cx, ScrollHandle::new);
        let handle = scroll.read(cx).clone();
        let mut left = if self.typing && !cx.reduce_motion() {
            started.read(cx).elapsed().as_secs_f32()
        } else {
            f32::INFINITY
        };

        let all: String = self
            .lines
            .iter()
            .map(|line| line.text().as_ref())
            .collect::<Vec<_>>()
            .join("\n");
        let mut body = div()
            .id(sub_id(&self.id, "body"))
            .flex()
            .flex_col()
            .gap(px(2.0))
            .h(px(self.height))
            .p_3()
            .overflow_y_scroll()
            .track_scroll(&handle)
            .font_family(t.mono_family.clone())
            .text_size(px(12.0));
        let mut unfinished = false;
        for line in &self.lines {
            if left <= 0.0 {
                unfinished = true;
                break;
            }
            let row = match line {
                TermLine::Command(text) => {
                    let chars = if left.is_finite() {
                        (left * 30.0) as usize
                    } else {
                        usize::MAX
                    };
                    let mut shown: String = text.chars().take(chars).collect();
                    if left < line.duration() {
                        shown.push('▍');
                    }
                    div()
                        .flex()
                        .gap_2()
                        .child(div().text_color(t.accent).child("$"))
                        .child(shown)
                }
                TermLine::Output(text) => div().text_color(t.fg_muted).child(text.clone()),
                TermLine::Success(text) => div().text_color(t.success).child(text.clone()),
                TermLine::Error(text) => div().text_color(t.danger).child(text.clone()),
            };
            body = body.child(row.flex_none());
            if left < line.duration() {
                unfinished = true;
            }
            left -= line.duration();
        }
        if unfinished {
            handle.scroll_to_bottom();
            window.request_animation_frame();
        }

        let dot = |colour: Hsla| div().size(px(10.0)).rounded_full().bg(colour);
        let replay = self.typing.then(|| {
            let started = started.clone();
            Button::new(sub_id(&self.id, "replay"))
                .icon("rotate-ccw")
                .variant(ButtonVariant::Ghost)
                .tone(Tone::Neutral)
                .size(Size::Sm)
                .on_click(move |_, _, cx| update(&started, cx, |s| *s = Instant::now()))
        });
        let copy = Button::new(sub_id(&self.id, "copy"))
            .icon("copy")
            .variant(ButtonVariant::Ghost)
            .tone(Tone::Neutral)
            .size(Size::Sm)
            .on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(all.clone()));
            });
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .bg(t.surface_sunken)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .px_3()
                    .py_1()
                    .border_b_1()
                    .border_color(t.border)
                    .child(dot(t.danger))
                    .child(dot(t.warning))
                    .child(dot(t.success))
                    .child(
                        div()
                            .flex_1()
                            .ml_2()
                            .text_size(px(12.0))
                            .text_color(t.fg_muted)
                            .child(self.title),
                    )
                    .when_some(replay, |d, replay| d.child(replay))
                    .child(copy),
            )
            .child(body)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TestStatus {
    Passed,
    Failed,
    Skipped,
}

/// One test and how it went.
#[derive(Clone, Debug)]
pub struct TestCase {
    pub name: SharedString,
    pub status: TestStatus,
    pub millis: u32,
    /// What went wrong; a row with one can be opened.
    pub message: Option<SharedString>,
}

impl TestCase {
    pub fn new(name: impl Into<SharedString>, status: TestStatus, millis: u32) -> Self {
        TestCase {
            name: name.into(),
            status,
            millis,
            message: None,
        }
    }

    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }
}

/// A test run: totals, a proportion bar and one row per test.
#[derive(IntoElement)]
pub struct TestResults {
    id: ElementId,
    cases: Vec<TestCase>,
}

impl TestResults {
    pub fn new(id: impl Into<ElementId>, cases: impl IntoIterator<Item = TestCase>) -> Self {
        TestResults {
            id: id.into(),
            cases: cases.into_iter().collect(),
        }
    }
}

impl RenderOnce for TestResults {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let count = |status| self.cases.iter().filter(|c| c.status == status).count();
        let (passed, failed, skipped) = (
            count(TestStatus::Passed),
            count(TestStatus::Failed),
            count(TestStatus::Skipped),
        );
        let total = self.cases.len().max(1) as f32;
        let time: u32 = self.cases.iter().map(|c| c.millis).sum();

        let mut bar = div()
            .flex()
            .h(px(6.0))
            .w_full()
            .rounded_full()
            .bg(t.surface_sunken);
        for (ix, (n, colour)) in [(passed, t.success), (failed, t.danger), (skipped, t.fg_subtle)]
            .into_iter()
            .enumerate()
        {
            let share = n as f32 / total;
            bar = bar.child(div().h_full().bg(colour).with_spring(
                sub_id(&self.id, format!("share{ix}")),
                motion::spring(motion::GENTLE, share).from(0.0),
                |el, v| el.w(relative(v.clamp(0.0, 1.0))),
            ));
        }

        let mut rows = div().flex().flex_col();
        for (ix, case) in self.cases.iter().enumerate() {
            let (name, colour) = match case.status {
                TestStatus::Passed => ("circle-check", t.success),
                TestStatus::Failed => ("circle-x", t.danger),
                TestStatus::Skipped => ("circle-minus", t.fg_subtle),
            };
            let row_id = sub_id(&self.id, format!("case{ix}"));
            let open = keyed(sub_id(&row_id, "open"), window, cx, || false);
            let is_open = *open.read(cx);
            let has_message = case.message.is_some();
            let row = div()
                .id(row_id.clone())
                .flex()
                .items_center()
                .gap_2()
                .px_3()
                .py(px(6.0))
                .border_t_1()
                .border_color(t.border)
                .child(Icon::new(name).size(14.0).color(colour))
                .child(div().flex_1().min_w_0().truncate().child(case.name.clone()))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(t.fg_subtle)
                        .child(format!("{} ms", case.millis)),
                )
                .when(has_message, |d| {
                    d.cursor_pointer()
                        .hover(|s| s.bg(t.surface_raised))
                        .child(
                            Icon::new("chevron-down")
                                .size(13.0)
                                .color(t.fg_subtle)
                                .rotate(if is_open { 0.5 } else { 0.0 }),
                        )
                        .on_click(move |_, _, cx| update(&open, cx, |o| *o = !*o))
                });
            rows = rows.child(row);
            if let Some(message) = case.message.clone() {
                let body = div()
                    .px_3()
                    .py_2()
                    .bg(t.soft(Tone::Danger))
                    .font_family(t.mono_family.clone())
                    .text_size(px(12.0))
                    .child(message);
                rows = rows.child(collapse(&row_id, is_open, body, window, cx));
            }
        }

        let tally =
            |n: usize, word: &str, colour: Hsla| div().text_color(colour).child(format!("{n} {word}"));
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .overflow_hidden()
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .bg(t.surface)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .child(tally(passed, "passed", t.success))
                            .child(tally(failed, "failed", t.danger))
                            .child(tally(skipped, "skipped", t.fg_muted))
                            .child(div().flex_1())
                            .child(
                                div()
                                    .text_color(t.fg_subtle)
                                    .child(format!("{:.2} s", time as f32 / 1000.0)),
                            ),
                    )
                    .child(bar),
            )
            .child(rows)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum VoicePhase {
    Listening,
    Thinking,
    Done { said: SharedString, did: SharedString },
    Problem(SharedString),
}

impl VoicePhase {
    fn key(&self) -> &'static str {
        match self {
            VoicePhase::Listening => "listening",
            VoicePhase::Thinking => "thinking",
            VoicePhase::Done { .. } => "done",
            VoicePhase::Problem(_) => "problem",
        }
    }
}

/// The level as drawn follows the voice without jumping.
struct Voice {
    born: Instant,
    wave: f32,
}

/// The dark capsule shown while someone talks, after BoardLocal: it changes size with what it
/// has to say.
#[derive(IntoElement)]
pub struct VoicePill {
    id: ElementId,
    phase: VoicePhase,
    level: f32,
    words: SharedString,
}

impl VoicePill {
    pub fn new(id: impl Into<ElementId>, phase: VoicePhase) -> Self {
        VoicePill {
            id: id.into(),
            phase,
            level: 0.4,
            words: SharedString::default(),
        }
    }

    /// Loudness of the voice, 0 to 1.
    pub fn level(mut self, level: f32) -> Self {
        self.level = level.clamp(0.0, 1.0);
        self
    }

    /// What has been heard so far.
    pub fn words(mut self, words: impl Into<SharedString>) -> Self {
        self.words = words.into();
        self
    }
}

impl RenderOnce for VoicePill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (capsule, ink) = if t.is_dark() {
            (t.surface_sunken, t.fg)
        } else {
            (t.fg, t.bg)
        };
        let voice = keyed(sub_id(&self.id, "voice"), window, cx, || Voice {
            born: Instant::now(),
            wave: 0.0,
        });
        let moving =
            matches!(self.phase, VoicePhase::Listening | VoicePhase::Thinking) && !cx.reduce_motion();
        let heard = if self.phase == VoicePhase::Thinking {
            0.15
        } else {
            self.level
        };
        let (time, loud) = voice.update(cx, |v, _| {
            v.wave += (heard - v.wave) * if moving { 0.2 } else { 1.0 };
            (v.born.elapsed().as_secs_f32(), v.wave)
        });
        if moving {
            window.request_animation_frame();
        }

        let bars = |count: usize| {
            let mut row = div().flex().flex_none().items_center().gap(px(3.0)).h(px(24.0));
            for i in 0..count {
                let middle = 1.0 - ((i as f32 / (count - 1) as f32) * 2.0 - 1.0).abs() * 0.6;
                let ripple = 0.55 + 0.45 * (time * 9.0 - i as f32 * 0.8).sin();
                let tall = 3.0 + (loud * 19.0 + 2.0) * middle * ripple;
                row = row.child(div().w(px(3.0)).h(px(tall)).rounded_full().bg(t.accent));
            }
            row
        };
        let badge = |icon: &'static str, colour: Hsla| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(32.0))
                .rounded_full()
                .bg(colour.opacity(0.2))
                .child(Icon::new(icon).size(16.0).color(colour))
        };
        let line = |text: SharedString| div().min_w_0().truncate().child(text);

        let (wide, tall) = match &self.phase {
            VoicePhase::Listening if self.words.is_empty() => (130.0, 44.0),
            VoicePhase::Listening => (360.0, 44.0),
            VoicePhase::Thinking => (170.0, 44.0),
            VoicePhase::Done { .. } => (320.0, 60.0),
            VoicePhase::Problem(_) => (300.0, 48.0),
        };
        let key = self.phase.key();
        let content = div()
            .flex()
            .items_center()
            .justify_center()
            .gap_3()
            .size_full()
            .px_3()
            .whitespace_nowrap();
        let content = match self.phase {
            VoicePhase::Listening if self.words.is_empty() => content.child(bars(13)),
            VoicePhase::Listening => content.child(bars(5)).child(line(self.words).flex_1()),
            VoicePhase::Thinking => content
                .child(Icon::new("loader-circle").size(16.0).color(ink).spin())
                .child("Thinking"),
            VoicePhase::Done { said, did } => content.child(badge("check", t.success)).child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(line(did).font_weight(FontWeight::SEMIBOLD))
                    .child(line(said).text_size(px(11.0)).opacity(0.65)),
            ),
            VoicePhase::Problem(problem) => content
                .child(badge("triangle-alert", t.warning))
                .child(line(problem).flex_1()),
        };

        let face = div()
            .size_full()
            .overflow_hidden()
            .rounded_full()
            .bg(capsule)
            .text_color(ink)
            .border_1()
            .border_color(t.border_strong)
            .shadow(t.shadow_lg())
            .child(div().size_full().child(content).with_animation(
                sub_id(&self.id, key),
                motion::once(250),
                |el, v| el.opacity(v),
            ));
        // One wrapper per spring: height inside, width outside.
        let rising = div().w_full().child(face).with_spring(
            sub_id(&self.id, "tall"),
            motion::spring(motion::BOUNCY, tall),
            |el, v| el.h(px(v.max(0.0))),
        );
        div().flex_none().child(rising).with_spring(
            sub_id(&self.id, "wide"),
            motion::spring(motion::BOUNCY, wide),
            |el, v| el.w(px(v.max(0.0))),
        )
    }
}
