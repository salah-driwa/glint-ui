//! Text entry and form pieces: fields, codes, tags, files, signatures and colours.

use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;
use web_time::Instant;

use gpui::{
    AnimationExt as _, ExternalPaths, Focusable as _, KeyDownEvent, PathBuilder, PathPromptOptions, Render,
    Rgba, Subscription, prelude::*,
};
use gpui_kit::component::input::{Backspace, Escape, InputEvent, MaskPattern, MoveDown, MoveUp};

use crate::components::button::{Button, ButtonVariant, Size};
use crate::input::{Input, InputState, Textarea, TextareaState};
use crate::motion::{BOUNCY, SMOOTH, SNAPPY};
use crate::prelude::*;
use crate::state::{keyed, sub_id, update};

// ---------------------------------------------------------------------------
// Shared pieces (also used by the pickers)
// ---------------------------------------------------------------------------

/// The bordered box of a field: border and focus ring spring in with focus.
pub(crate) fn frame<E>(
    id: ElementId,
    t: &Theme,
    focused: bool,
    error: bool,
    body: E,
) -> impl IntoElement + use<E>
where
    E: Styled + IntoElement + 'static,
{
    let rest = if error { t.danger } else { t.border };
    let hot = if error { t.danger } else { t.accent };
    let ring = t.focus_ring();
    body.rounded(px(t.radius - 2.0))
        .border_1()
        .bg(t.surface)
        .with_spring(
            id,
            motion::spring(SMOOTH, if focused { 1.0 } else { 0.0 }),
            move |el, v| {
                let v = v.clamp(0.0, 1.0);
                el.border_color(motion::mix(rest, hot, v)).when(v > 0.01, |d| {
                    d.shadow(
                        ring.iter()
                            .cloned()
                            .map(|mut s| {
                                s.color = hot.opacity(0.35 * v);
                                s
                            })
                            .collect(),
                    )
                })
            },
        )
}

/// Forwards the events of a text state to callbacks. The callbacks are replaced
/// on every render, the subscription is made once.
pub(crate) struct Bridge {
    pub change: Option<ValueHandler<SharedString>>,
    pub submit: Option<ValueHandler<SharedString>>,
    pub focus: Option<ValueHandler<SharedString>>,
    pub blur: Option<ValueHandler<SharedString>>,
    _subscription: Subscription,
}

pub(crate) fn bridge<E>(
    id: ElementId,
    state: &Entity<E>,
    read: fn(&E) -> SharedString,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Bridge>
where
    E: gpui::EventEmitter<InputEvent> + 'static,
{
    let state = state.clone();
    window.use_keyed_state(id, cx, move |window, cx: &mut Context<Bridge>| {
        let subscription = cx.subscribe_in(
            &state,
            window,
            move |this: &mut Bridge, state, event: &InputEvent, window, cx| {
                let handler = match event {
                    InputEvent::Change => this.change.clone(),
                    InputEvent::PressEnter { .. } => this.submit.clone(),
                    InputEvent::Focus => this.focus.clone(),
                    InputEvent::Blur => this.blur.clone(),
                };
                let value = read(state.read(cx));
                // Typing has to repaint even when nobody listens.
                cx.notify();
                if let Some(handler) = handler {
                    handler(&value, window, cx);
                }
            },
        );
        Bridge {
            change: None,
            submit: None,
            focus: None,
            blur: None,
            _subscription: subscription,
        }
    })
}

pub(crate) fn read_line(state: &InputState) -> SharedString {
    state.value()
}

fn read_area(state: &TextareaState) -> SharedString {
    state.value()
}

/// For values the app controls: returns `value` when it differs from what the app
/// passed on the previous render, so it can be pushed into the component's state.
pub(crate) fn follow<V: Clone + PartialEq + 'static>(
    id: ElementId,
    value: &Option<V>,
    window: &mut Window,
    cx: &mut App,
) -> Option<V> {
    let last = keyed(id, window, cx, || None::<V>);
    if *last.read(cx) == *value {
        return None;
    }
    last.update(cx, |l, _| *l = value.clone());
    value.clone()
}

/// Replace the text of a line unless it already says that. No change is reported.
pub(crate) fn put_text(state: &Entity<InputState>, text: SharedString, window: &mut Window, cx: &mut App) {
    if state.read(cx).value() != text {
        state.update(cx, |s, cx| s.set_value(text, window, cx));
    }
}

/// `1234567.5` as `1,234,567.5`.
fn grouped(number: &str, separator: char) -> String {
    let (sign, rest) = match number.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", number),
    };
    let (whole, part) = match rest.find('.') {
        Some(at) => rest.split_at(at),
        None => (rest, ""),
    };
    let count = whole.chars().count();
    let mut out = String::from(sign);
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (count - i).is_multiple_of(3) {
            out.push(separator);
        }
        out.push(c);
    }
    out + part
}

type Check = Rc<dyn Fn(&str, &mut App) -> bool>;
type Paste = Rc<dyn Fn(&gpui::ClipboardItem, &mut Window, &mut App) -> bool>;

struct Shake {
    error: Option<SharedString>,
    since: Option<Instant>,
}

/// Horizontal offset of a field that just got a new error.
fn shake(id: ElementId, error: &Option<SharedString>, window: &mut Window, cx: &mut App) -> f32 {
    const LENGTH: f32 = 0.4;
    let state = keyed(id, window, cx, || Shake {
        error: None,
        since: None,
    });
    let since = state.update(cx, |s, _| {
        if s.error != *error {
            s.since = error.is_some().then(Instant::now);
            s.error = error.clone();
        }
        s.since
    });
    let Some(since) = since else { return 0.0 };
    let t = since.elapsed().as_secs_f32() / LENGTH;
    if t >= 1.0 {
        return 0.0;
    }
    window.request_animation_frame();
    (t * std::f32::consts::TAU * 3.0).sin() * 7.0 * (1.0 - t)
}

/// The line under a field: the error, else the hint.
fn message(
    id: &ElementId,
    t: &Theme,
    error: Option<SharedString>,
    hint: Option<SharedString>,
) -> Option<AnyElement> {
    let (text, color, is_error) = match (error, hint) {
        (Some(e), _) => (e, t.danger, true),
        (None, Some(h)) => (h, t.fg_subtle, false),
        (None, None) => return None,
    };
    let line = div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .text_size(px(11.5))
        .text_color(color)
        .when(is_error, |d| {
            d.child(Icon::new("circle-alert").size(12.0).color(color))
        })
        .child(text.clone());
    Some(motion::enter(sub_id(id, format!("msg-{text}")), (0.0, -5.0), 220, line).into_any_element())
}

fn caption(t: &Theme, text: SharedString) -> gpui::Div {
    div()
        .text_size(px(12.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(t.fg_muted)
        .child(text)
}

/// A small round icon button that lives inside a field.
pub(crate) fn mini(
    id: ElementId,
    icon: &'static str,
    t: &Theme,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let hover = t.surface_raised;
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(22.0))
        .rounded(px(11.0))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .active(|s| s.opacity(0.6))
        .child(Icon::new(icon).size(13.0).color(t.fg_muted))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx)
        })
}

// ---------------------------------------------------------------------------
// TextField
// ---------------------------------------------------------------------------

/// A single line field. The label floats up when the field is focused or filled.
#[derive(IntoElement)]
pub struct TextField {
    id: ElementId,
    label: Option<SharedString>,
    placeholder: SharedString,
    default_value: SharedString,
    mask: Option<SharedString>,
    icon: Option<SharedString>,
    hint: Option<SharedString>,
    error: Option<SharedString>,
    clearable: bool,
    disabled: bool,
    readonly: bool,
    value: Option<SharedString>,
    validate: Option<Check>,
    number: Option<(char, usize)>,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
    on_paste: Option<Paste>,
    on_change: Option<ValueHandler<SharedString>>,
    on_unmasked: Option<ValueHandler<SharedString>>,
    on_submit: Option<ValueHandler<SharedString>>,
}

impl TextField {
    pub fn new(id: impl Into<ElementId>) -> Self {
        TextField {
            id: id.into(),
            label: None,
            placeholder: SharedString::default(),
            default_value: SharedString::default(),
            mask: None,
            icon: None,
            hint: None,
            error: None,
            clearable: false,
            disabled: false,
            readonly: false,
            value: None,
            validate: None,
            number: None,
            prefix: None,
            suffix: None,
            on_paste: None,
            on_change: None,
            on_unmasked: None,
            on_submit: None,
        }
    }

    /// Set from the app: the field takes this text whenever it changes between renders.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Text can be selected and copied but not edited.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Keystrokes and pastes that would make the text fail this check are refused.
    pub fn validate(mut self, f: impl Fn(&str, &mut App) -> bool + 'static) -> Self {
        self.validate = Some(Rc::new(f));
        self
    }

    /// Takes digits only and groups the thousands as you type, keeping up to
    /// `fraction` digits after a `.`. Use a separator other than `.`, e.g. `,` or a space.
    pub fn number_mask(mut self, separator: char, fraction: usize) -> Self {
        self.number = Some((separator, fraction));
        self
    }

    /// An element inside the field, before the text.
    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix = Some(prefix.into_any_element());
        self
    }

    /// An element inside the field, after the text.
    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }

    /// Sees the clipboard before text is pasted; return `true` to take the paste over.
    pub fn on_paste(
        mut self,
        f: impl Fn(&gpui::ClipboardItem, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_paste = Some(Rc::new(f));
        self
    }

    /// Like [`Self::on_change`] but without the punctuation a mask adds.
    pub fn on_unmasked_change(
        mut self,
        f: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_unmasked = Some(Rc::new(f));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Only shown when there is no floating label.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// `Some` shakes the field once and shows the text in red.
    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    pub fn clearable(mut self) -> Self {
        self.clearable = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

impl RenderOnce for TextField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        // A mask brings its own placeholder, so its label cannot sit in the field.
        let number = self.number.map(|(separator, fraction)| MaskPattern::Number {
            separator: Some(separator),
            fraction: Some(fraction),
        });
        // The state holds masked text, so values from the app are masked the same way.
        let shape = |text: SharedString| number.as_ref().map_or(text.clone(), |m| m.mask(&text));
        let value_prop = self.value.map(shape);
        let initial_text = value_prop.clone().unwrap_or_else(|| shape(self.default_value));
        let floating = self.label.is_some() && self.mask.is_none();
        let placeholder = if floating {
            SharedString::default()
        } else {
            self.placeholder
        };
        let (initial, mask) = (initial_text, self.mask);
        let state = window.use_keyed_state(sub_id(&id, "text"), cx, move |window, cx| {
            let mut input = InputState::new(window, cx);
            if let Some(number) = number {
                input = input.mask_pattern(number).placeholder(placeholder);
            } else if let Some(mask) = mask {
                input = input.mask_pattern(&*mask);
            } else {
                input = input.placeholder(placeholder);
            }
            input.default_value(initial)
        });
        if let Some(text) = follow(sub_id(&id, "value"), &value_prop, window, cx) {
            put_text(&state, text, window, cx);
        }
        if let Some(check) = self.validate {
            state.update(cx, |s, cx| s.set_validator(move |text, cx| check(text, cx), cx));
        }
        let events = bridge(sub_id(&id, "events"), &state, read_line, window, cx);
        let (change, submit) = (self.on_change.clone(), self.on_submit);
        let change: Option<ValueHandler<SharedString>> = match self.on_unmasked.clone() {
            Some(unmasked) => {
                let state = state.clone();
                Some(Rc::new(move |text, window, cx| {
                    if let Some(change) = &change {
                        change(text, window, cx);
                    }
                    let raw = state.read(cx).unmask_value();
                    unmasked(&raw, window, cx);
                }))
            }
            None => change,
        };
        events.update(cx, |b, _| {
            b.change = change;
            b.submit = submit;
        });

        let value = state.read(cx).value();
        let focused = !self.disabled && state.read(cx).focus_handle(cx).is_focused(window);
        let error = self.error;
        let dx = shake(sub_id(&id, "shake"), &error, window, cx);
        let lifted = focused || !value.is_empty();
        let label_color = if error.is_some() {
            t.danger
        } else if focused {
            t.accent
        } else {
            t.fg_subtle
        };

        let input = Input::new(&state)
            .appearance(false)
            .bordered(false)
            .disabled(self.disabled)
            .readonly(self.readonly)
            .when_some(self.on_paste, |input, paste| {
                input.on_paste(move |item, window, cx| paste(item, window, cx))
            });
        let middle = match self.label.clone().filter(|_| floating) {
            Some(label) => div()
                .relative()
                .flex_1()
                .min_w_0()
                .h_full()
                .child(
                    div()
                        .absolute()
                        .left(px(12.0))
                        .whitespace_nowrap()
                        .text_color(label_color)
                        .child(label)
                        .with_spring(
                            sub_id(&id, "label"),
                            motion::spring(SNAPPY, if lifted { 1.0 } else { 0.0 }),
                            |el, v| el.top(px(lerp(16.0, 5.0, v))).text_size(px(lerp(13.0, 10.5, v))),
                        ),
                )
                .child(div().absolute().left_0().right_0().bottom(px(1.0)).child(input)),
            None => div().flex_1().min_w_0().child(input),
        };

        let editable = !self.disabled && !self.readonly;
        let clear = (self.clearable && !value.is_empty() && editable).then(|| {
            let (state, change) = (state.clone(), self.on_change.clone());
            let unmasked = self.on_unmasked.clone();
            mini(sub_id(&id, "clear"), "x", &t, move |window, cx| {
                state.update(cx, |s, cx| s.set_value("", window, cx));
                for change in [&change, &unmasked].into_iter().flatten() {
                    change(&SharedString::default(), window, cx);
                }
            })
        });

        let body = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(if floating { 48.0 } else { 36.0 }))
            .when_some(self.icon, |d, icon| {
                d.child(
                    div()
                        .pl(px(12.0))
                        .child(Icon::new(icon).size(15.0).color(label_color)),
                )
            })
            .children(self.prefix.map(|p| div().flex_none().pl(px(10.0)).child(p)))
            .child(middle)
            .children(clear.map(|c| div().pr(px(8.0)).child(c)))
            .children(self.suffix.map(|s| div().flex_none().pr(px(10.0)).child(s)));

        let heading = self.label.filter(|_| !floating).map(|label| caption(&t, label));

        div()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .w_full()
            .when(self.disabled, |d| d.opacity(0.5))
            .children(heading)
            .child(div().relative().left(px(dx)).child(frame(
                sub_id(&id, "frame"),
                &t,
                focused,
                error.is_some(),
                body,
            )))
            .children(message(&id, &t, error, self.hint))
    }
}

/// A field that only accepts text shaped like its pattern: `9` digit, `A` letter,
/// `#` either, `*` anything; other characters are inserted for you.
#[derive(IntoElement)]
pub struct MaskedInput {
    field: TextField,
}

impl MaskedInput {
    pub fn new(id: impl Into<ElementId>, pattern: impl Into<SharedString>) -> Self {
        let mut field = TextField::new(id);
        field.mask = Some(pattern.into());
        MaskedInput { field }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.field = self.field.label(label);
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.field = self.field.icon(icon);
        self
    }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.field = self.field.hint(hint);
        self
    }

    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.field = self.field.on_change(f);
        self
    }
}

impl RenderOnce for MaskedInput {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.field
    }
}

// ---------------------------------------------------------------------------
// TextareaField
// ---------------------------------------------------------------------------

/// A growing multi line field with an optional character counter.
#[derive(IntoElement)]
pub struct TextareaField {
    id: ElementId,
    label: Option<SharedString>,
    placeholder: SharedString,
    rows: (usize, usize),
    max_chars: Option<usize>,
    hint: Option<SharedString>,
    error: Option<SharedString>,
    value: Option<SharedString>,
    disabled: bool,
    readonly: bool,
    on_change: Option<ValueHandler<SharedString>>,
}

impl TextareaField {
    pub fn new(id: impl Into<ElementId>) -> Self {
        TextareaField {
            id: id.into(),
            label: None,
            placeholder: SharedString::default(),
            rows: (3, 8),
            max_chars: None,
            hint: None,
            error: None,
            value: None,
            disabled: false,
            readonly: false,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Set from the app: the field takes this text whenever it changes between renders.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Greyed out and not editable.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Text can be selected and copied but not edited.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Fewest and most rows; it grows between them.
    pub fn rows(mut self, min: usize, max: usize) -> Self {
        self.rows = (min, max.max(min));
        self
    }

    /// Shows a counter that turns red past the limit. It does not cut the text.
    pub fn max_chars(mut self, max: usize) -> Self {
        self.max_chars = Some(max);
        self
    }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for TextareaField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let state =
            crate::input::textarea_state(sub_id(&id, "text"), self.placeholder, self.rows, window, cx);
        if let Some(text) = follow(sub_id(&id, "value"), &self.value, window, cx)
            && state.read(cx).value() != text
        {
            state.update(cx, |s, cx| s.set_value(text, window, cx));
        }
        let events = bridge(sub_id(&id, "events"), &state, read_area, window, cx);
        let change = self.on_change;
        events.update(cx, |b, _| b.change = change);

        let count = state.read(cx).value().chars().count();
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        let error = self.error;
        let dx = shake(sub_id(&id, "shake"), &error, window, cx);
        let over = self.max_chars.is_some_and(|max| count > max);

        let body = div()
            .w_full()
            .py(px(4.0))
            .child(
                Textarea::new(&state)
                    .appearance(false)
                    .bordered(false)
                    .disabled(self.disabled)
                    .readonly(self.readonly),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .w_full()
            .when(self.disabled, |d| d.opacity(0.5))
            .children(self.label.map(|l| caption(&t, l)))
            .child(div().relative().left(px(dx)).child(frame(
                sub_id(&id, "frame"),
                &t,
                focused && !self.disabled,
                error.is_some() || over,
                body,
            )))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .gap_2()
                    .child(div().children(message(&id, &t, error, self.hint)))
                    .children(self.max_chars.map(|max| {
                        div()
                            .text_size(px(11.0))
                            .text_color(if over { t.danger } else { t.fg_subtle })
                            .child(format!("{count}/{max}"))
                    })),
            )
    }
}

// ---------------------------------------------------------------------------
// PasswordField
// ---------------------------------------------------------------------------

/// 0 (empty) to 4 (strong), from length and the kinds of characters.
fn strength_of(password: &str) -> usize {
    if password.is_empty() {
        return 0;
    }
    let length = password.chars().count();
    let kinds = [
        password.chars().any(|c| c.is_lowercase()),
        password.chars().any(|c| c.is_uppercase()),
        password.chars().any(|c| c.is_numeric()),
        password.chars().any(|c| !c.is_alphanumeric()),
    ]
    .into_iter()
    .filter(|k| *k)
    .count();
    let score = usize::from(length >= 8) + usize::from(length >= 12) + kinds.saturating_sub(1);
    score.clamp(1, 4)
}

/// A hidden text field with a reveal button and an optional strength bar.
#[derive(IntoElement)]
pub struct PasswordField {
    id: ElementId,
    label: Option<SharedString>,
    strength: bool,
    error: Option<SharedString>,
    on_change: Option<ValueHandler<SharedString>>,
}

impl PasswordField {
    pub fn new(id: impl Into<ElementId>) -> Self {
        PasswordField {
            id: id.into(),
            label: None,
            strength: false,
            error: None,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn strength_bar(mut self) -> Self {
        self.strength = true;
        self
    }

    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for PasswordField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let state = crate::input::masked_state(sub_id(&id, "text"), "Password", window, cx);
        let events = bridge(sub_id(&id, "events"), &state, read_line, window, cx);
        let change = self.on_change;
        events.update(cx, |b, _| b.change = change);
        let shown = keyed(sub_id(&id, "shown"), window, cx, || false);
        let visible = *shown.read(cx);

        let value = state.read(cx).value();
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        let error = self.error;
        let dx = shake(sub_id(&id, "shake"), &error, window, cx);

        let toggle = {
            let (state, shown) = (state.clone(), shown.clone());
            mini(
                sub_id(&id, "reveal"),
                if visible { "eye-off" } else { "eye" },
                &t,
                move |window, cx| {
                    update(&shown, cx, |s| *s = !visible);
                    state.update(cx, |s, cx| s.set_masked(visible, window, cx));
                },
            )
        };
        let body = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(36.0))
            .pr(px(8.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&state).appearance(false).bordered(false)),
            )
            .child(toggle);

        let meter = self.strength.then(|| {
            let score = strength_of(&value);
            let (word, color) = match score {
                0 => ("Use 8 or more characters", t.fg_subtle),
                1 => ("Weak", t.danger),
                2 => ("Fair", t.warning),
                3 => ("Good", t.info),
                _ => ("Strong", t.success),
            };
            let mut bars = div().flex().gap(px(4.0));
            for i in 0..4 {
                bars = bars.child(
                    div()
                        .flex_1()
                        .h(px(4.0))
                        .rounded(px(2.0))
                        .overflow_hidden()
                        .bg(t.surface_raised)
                        .child(div().h_full().rounded(px(2.0)).bg(color).with_spring(
                            sub_id(&id, format!("bar-{i}")),
                            motion::spring(SMOOTH, if i < score { 1.0 } else { 0.0 }),
                            |el, v| el.w(relative(v.clamp(0.0, 1.0))),
                        )),
                );
            }
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(bars)
                .child(div().text_size(px(11.0)).text_color(color).child(word))
        });

        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .w_full()
            .children(self.label.map(|l| caption(&t, l)))
            .child(div().relative().left(px(dx)).child(frame(
                sub_id(&id, "frame"),
                &t,
                focused,
                error.is_some(),
                body,
            )))
            .children(meter)
            .children(message(&id, &t, error, None))
    }
}

// ---------------------------------------------------------------------------
// SearchField
// ---------------------------------------------------------------------------

/// A pill shaped search box. Escape clears it.
#[derive(IntoElement)]
pub struct SearchField {
    id: ElementId,
    placeholder: SharedString,
    loading: bool,
    shortcut: Option<SharedString>,
    clear_when: Option<u64>,
    focus_when: Option<u64>,
    on_change: Option<ValueHandler<SharedString>>,
    on_submit: Option<ValueHandler<SharedString>>,
}

impl SearchField {
    pub fn new(id: impl Into<ElementId>) -> Self {
        SearchField {
            id: id.into(),
            placeholder: "Search".into(),
            loading: false,
            shortcut: None,
            clear_when: None,
            focus_when: None,
            on_change: None,
            on_submit: None,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Empty the box from outside: every time this number changes the text is cleared (and
    /// `on_change` hears of it). Count up, for example on a "reset filters" button.
    pub fn clear_when(mut self, token: u64) -> Self {
        self.clear_when = Some(token);
        self
    }

    /// Focus the box from outside: every time this number changes it takes the focus, for
    /// example from a keyboard shortcut.
    pub fn focus_when(mut self, token: u64) -> Self {
        self.focus_when = Some(token);
        self
    }

    /// A key hint shown while the box is empty. Binding the key is the app's job.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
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

impl RenderOnce for SearchField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let state = crate::input::text_state(sub_id(&id, "text"), self.placeholder, window, cx);
        let events = bridge(sub_id(&id, "events"), &state, read_line, window, cx);
        let (change, submit) = (self.on_change.clone(), self.on_submit);
        events.update(cx, |b, _| {
            b.change = change;
            b.submit = submit;
        });
        let value = state.read(cx).value();
        let focused = state.read(cx).focus_handle(cx).is_focused(window);

        // Tokens from outside: act once each time one changes.
        let seen = keyed(sub_id(&id, "tokens"), window, cx, || (self.clear_when, self.focus_when));
        let (was_clear, was_focus) = *seen.read(cx);
        if was_clear != self.clear_when || was_focus != self.focus_when {
            let (do_clear, do_focus) = (was_clear != self.clear_when, was_focus != self.focus_when);
            let next = (self.clear_when, self.focus_when);
            seen.update(cx, |s, _| *s = next);
            let (state, change) = (state.clone(), self.on_change.clone());
            window.defer(cx, move |window, cx| {
                if do_clear {
                    state.update(cx, |s, cx| s.set_value("", window, cx));
                    if let Some(change) = &change {
                        change(&SharedString::default(), window, cx);
                    }
                }
                if do_focus {
                    let handle = state.read(cx).focus_handle(cx);
                    handle.focus(window, cx);
                }
            });
        }

        let clear: Rc<dyn Fn(&mut Window, &mut App)> = {
            let (state, change) = (state.clone(), self.on_change);
            Rc::new(move |window, cx| {
                state.update(cx, |s, cx| s.set_value("", window, cx));
                if let Some(change) = &change {
                    change(&SharedString::default(), window, cx);
                }
            })
        };
        let tail = if self.loading {
            Some(
                Icon::new("loader-circle")
                    .size(14.0)
                    .color(t.fg_muted)
                    .spin()
                    .into_any_element(),
            )
        } else if !value.is_empty() {
            let clear = clear.clone();
            let button = mini(sub_id(&id, "clear"), "x", &t, move |w, cx| clear(w, cx));
            Some(motion::enter(sub_id(&id, "clear-in"), (6.0, 0.0), 180, button).into_any_element())
        } else {
            self.shortcut.map(|key| {
                div()
                    .px(px(6.0))
                    .rounded(px(5.0))
                    .border_1()
                    .border_color(t.border_strong)
                    .text_size(px(11.0))
                    .text_color(t.fg_subtle)
                    .child(key)
                    .into_any_element()
            })
        };

        let has_value = !value.is_empty();
        let body = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(36.0))
            .px(px(12.0))
            .child(
                Icon::new("search")
                    .size(15.0)
                    .color(if focused { t.accent } else { t.fg_subtle }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&state).appearance(false).bordered(false)),
            )
            .children(tail);

        div()
            .w_full()
            .capture_action(move |_: &Escape, window, cx| {
                if has_value {
                    clear(window, cx);
                    cx.stop_propagation();
                }
            })
            .child(search_frame(sub_id(&id, "frame"), &t, focused, body))
    }
}

/// Like [`frame`] but fully round.
fn search_frame(id: ElementId, t: &Theme, focused: bool, body: gpui::Div) -> impl IntoElement + use<> {
    let (rest, hot) = (t.border, t.accent);
    body.rounded_full().border_1().bg(t.surface).with_spring(
        id,
        motion::spring(SMOOTH, if focused { 1.0 } else { 0.0 }),
        move |el, v| {
            let v = v.clamp(0.0, 1.0);
            el.border_color(motion::mix(rest, hot, v))
        },
    )
}

// ---------------------------------------------------------------------------
// NumberField
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Range {
    min: f64,
    max: f64,
    step: f64,
    precision: usize,
    separator: Option<char>,
}

impl Range {
    fn parse(self, text: &str) -> Option<f64> {
        // Without grouping a comma is taken as the decimal point.
        let text = match self.separator {
            Some(separator) => text.trim().replace(separator, ""),
            None => text.trim().replace(',', "."),
        };
        text.parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
    }

    fn clamp(self, v: f64) -> f64 {
        v.max(self.min).min(self.max)
    }

    fn format(self, v: f64) -> SharedString {
        let plain = format!("{v:.*}", self.precision);
        match self.separator {
            Some(separator) => grouped(&plain, separator).into(),
            None => plain.into(),
        }
    }
}

/// Write `current + delta`, kept inside the range, into the field and report it.
fn step_number(
    state: &Entity<InputState>,
    range: Range,
    delta: f64,
    on_change: &Option<ValueHandler<f64>>,
    window: &mut Window,
    cx: &mut App,
) {
    let current = range.parse(&state.read(cx).value()).unwrap_or(0.0);
    let next = range.clamp(current + delta);
    state.update(cx, |s, cx| s.set_value(range.format(next), window, cx));
    if let Some(on_change) = on_change {
        on_change(&next, window, cx);
    }
}

/// A number you can type, or step with the buttons and the arrow keys.
#[derive(IntoElement)]
pub struct NumberField {
    id: ElementId,
    label: Option<SharedString>,
    suffix: Option<SharedString>,
    default_value: f64,
    value: Option<f64>,
    disabled: bool,
    readonly: bool,
    range: Range,
    on_change: Option<ValueHandler<f64>>,
}

impl NumberField {
    pub fn new(id: impl Into<ElementId>) -> Self {
        NumberField {
            id: id.into(),
            label: None,
            suffix: None,
            default_value: 0.0,
            value: None,
            disabled: false,
            readonly: false,
            range: Range {
                min: f64::MIN,
                max: f64::MAX,
                step: 1.0,
                precision: 0,
                separator: None,
            },
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A unit shown after the number, e.g. "kg".
    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn default_value(mut self, value: f64) -> Self {
        self.default_value = value;
        self
    }

    /// Set from the app: the field takes this number whenever it changes between renders.
    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    /// Greyed out; typing, buttons and arrows do nothing.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Keeps the look, but the number cannot be changed.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Group the thousands with this character, e.g. `,` or a space (not `.`).
    pub fn separator(mut self, separator: char) -> Self {
        self.range.separator = Some(separator);
        self
    }

    pub fn min(mut self, min: f64) -> Self {
        self.range.min = min;
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.range.max = max;
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.range.step = step;
        self
    }

    /// Digits after the point.
    pub fn precision(mut self, precision: usize) -> Self {
        self.range.precision = precision;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for NumberField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let range = self.range;
        let initial = range.format(range.clamp(self.value.unwrap_or(self.default_value)));
        let state = window.use_keyed_state(sub_id(&id, "text"), cx, move |window, cx| {
            let input = InputState::new(window, cx);
            match range.separator {
                Some(separator) => input.mask_pattern(MaskPattern::Number {
                    separator: Some(separator),
                    fraction: Some(range.precision),
                }),
                None => input,
            }
            .default_value(initial)
        });
        if let Some(value) = follow(sub_id(&id, "value"), &self.value, window, cx)
            // While the text already means this number, leave what is being typed alone.
            && range.parse(&state.read(cx).value()) != Some(value)
        {
            put_text(&state, range.format(range.clamp(value)), window, cx);
        }
        let (disabled, locked) = (self.disabled, self.disabled || self.readonly);
        let events = bridge(sub_id(&id, "events"), &state, read_line, window, cx);
        let change = self.on_change.clone().map(|f| {
            let handler: ValueHandler<SharedString> = Rc::new(move |text, window, cx| {
                if let Some(v) = range.parse(text).filter(|v| range.clamp(*v) == *v) {
                    f(&v, window, cx);
                }
            });
            handler
        });
        // Leaving the field tidies up whatever was typed.
        let blur: ValueHandler<SharedString> = {
            let (state, f) = (state.clone(), self.on_change.clone());
            Rc::new(move |_, window, cx| step_number(&state, range, 0.0, &f, window, cx))
        };
        events.update(cx, |b, _| {
            b.change = change;
            b.blur = (!locked).then(|| blur.clone());
            b.submit = (!locked).then_some(blur);
        });

        let focused = !disabled && state.read(cx).focus_handle(cx).is_focused(window);
        let current = range.parse(&state.read(cx).value()).unwrap_or(0.0);

        let stepper = |part: &str, icon: &'static str, delta: f64, off: bool| {
            let (state, f) = (state.clone(), self.on_change.clone());
            Button::new(sub_id(&id, part))
                .icon(icon)
                .variant(ButtonVariant::Ghost)
                .tone(Tone::Neutral)
                .size(Size::Sm)
                .disabled(off || locked)
                .on_click(move |_, window, cx| step_number(&state, range, delta, &f, window, cx))
        };
        let body = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(36.0))
            .px(px(4.0))
            .gap(px(2.0))
            .child(stepper("dec", "minus", -range.step, current <= range.min))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        Input::new(&state)
                            .appearance(false)
                            .bordered(false)
                            .disabled(disabled)
                            .readonly(self.readonly),
                    ),
            )
            .children(self.suffix.map(|s| {
                div()
                    .pr(px(6.0))
                    .text_size(px(12.0))
                    .text_color(t.fg_subtle)
                    .child(s)
            }))
            .child(stepper("inc", "plus", range.step, current >= range.max));

        let up = (state.clone(), self.on_change.clone());
        let down = (state.clone(), self.on_change.clone());
        div()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .w_full()
            .when(disabled, |d| d.opacity(0.5))
            .children(self.label.map(|l| caption(&t, l)))
            .capture_action(move |_: &MoveUp, window, cx| {
                if !locked {
                    step_number(&up.0, range, range.step, &up.1, window, cx);
                    cx.stop_propagation();
                }
            })
            .capture_action(move |_: &MoveDown, window, cx| {
                if !locked {
                    step_number(&down.0, range, -range.step, &down.1, window, cx);
                    cx.stop_propagation();
                }
            })
            .child(frame(sub_id(&id, "frame"), &t, focused, false, body))
    }
}

// ---------------------------------------------------------------------------
// PinInput
// ---------------------------------------------------------------------------

/// Boxes for a one time code. Type or paste; backspace removes.
#[derive(IntoElement)]
pub struct PinInput {
    id: ElementId,
    length: usize,
    masked: bool,
    digits_only: bool,
    error: bool,
    disabled: bool,
    default_value: SharedString,
    value: Option<SharedString>,
    group: usize,
    on_change: Option<ValueHandler<SharedString>>,
    on_complete: Option<ValueHandler<SharedString>>,
}

impl PinInput {
    pub fn new(id: impl Into<ElementId>) -> Self {
        PinInput {
            id: id.into(),
            length: 6,
            masked: false,
            digits_only: true,
            error: false,
            disabled: false,
            default_value: SharedString::default(),
            value: None,
            group: 0,
            on_change: None,
            on_complete: None,
        }
    }

    pub fn length(mut self, length: usize) -> Self {
        self.length = length.max(1);
        self
    }

    pub fn masked(mut self) -> Self {
        self.masked = true;
        self
    }

    pub fn alphanumeric(mut self) -> Self {
        self.digits_only = false;
        self
    }

    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }

    /// Greyed out and deaf to keys.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The code it starts with.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    /// Set from the app: the boxes take this code whenever it changes between renders.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// A dash after every `size` boxes, e.g. 3 for `123-456`.
    pub fn group(mut self, size: usize) -> Self {
        self.group = size;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn on_complete(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_complete = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for PinInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let (length, digits_only) = (self.length, self.digits_only);
        let fit = move |text: &str| -> String {
            let fits = |c: &char| {
                if digits_only {
                    c.is_ascii_digit()
                } else {
                    c.is_alphanumeric()
                }
            };
            text.chars().filter(fits).take(length).collect()
        };
        let initial = fit(self.value.as_ref().unwrap_or(&self.default_value));
        let code = keyed(sub_id(&id, "code"), window, cx, move || initial);
        if let Some(value) = follow(sub_id(&id, "value"), &self.value, window, cx) {
            let next = fit(&value);
            code.update(cx, |s, _| *s = next);
        }
        let disabled = self.disabled;
        let focus = window
            .use_keyed_state(sub_id(&id, "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let focused = !disabled && focus.is_focused(window);
        let chars: Vec<char> = code.read(cx).chars().collect();
        let error = self.error.then(|| SharedString::from("pin"));
        let dx = shake(sub_id(&id, "shake"), &error, window, cx);

        let mut boxes = div().flex().gap(px(8.0));
        for i in 0..length {
            if self.group > 0 && i > 0 && i % self.group == 0 {
                boxes = boxes.child(
                    div()
                        .flex()
                        .items_center()
                        .text_color(t.fg_subtle)
                        .child(Icon::new("minus").size(14.0).color(t.fg_subtle)),
                );
            }
            let ch = chars.get(i).copied();
            let active = focused && i == chars.len().min(length - 1);
            let shown = ch.map(|c| {
                let glyph = if self.masked {
                    "•".to_string()
                } else {
                    c.to_string()
                };
                motion::enter(sub_id(&id, format!("char-{i}-{c}")), (0.0, 8.0), 220, glyph).into_any_element()
            });
            let caret = (active && ch.is_none()).then(|| {
                div().w(px(2.0)).h(px(18.0)).bg(t.accent).with_animation(
                    sub_id(&id, "caret"),
                    motion::looping(1000),
                    |el, v| el.opacity(if v < 0.5 { 1.0 } else { 0.0 }),
                )
            });
            let cell = div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(40.0))
                .h(px(48.0))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .children(shown)
                .children(caret);
            boxes = boxes.child(frame(
                sub_id(&id, format!("cell-{i}")),
                &t,
                active,
                self.error,
                cell,
            ));
        }

        let (change, complete) = (self.on_change, self.on_complete);
        let click_focus = focus.clone();
        div()
            .id(id.clone())
            .relative()
            .left(px(dx))
            .flex()
            .when(disabled, |d| d.opacity(0.5))
            .when(!disabled, |d| {
                d.cursor_text()
                    .track_focus(&focus.clone().tab_index(0).tab_stop(true))
                    .on_click(move |_, window, cx| window.focus(&click_focus, cx))
            })
            .on_key_down(move |e: &KeyDownEvent, window, cx| {
                if disabled {
                    return;
                }
                let key = e.keystroke.key.as_str();
                let command = e.keystroke.modifiers.control || e.keystroke.modifiers.platform;
                let accepts = |c: &char| {
                    if digits_only {
                        c.is_ascii_digit()
                    } else {
                        c.is_alphanumeric()
                    }
                };
                let mut next = code.read(cx).clone();
                if key == "backspace" {
                    next.pop();
                } else if command && key == "v" {
                    let pasted = cx.read_from_clipboard().and_then(|i| i.text());
                    let Some(pasted) = pasted else { return };
                    next = pasted.chars().filter(accepts).take(length).collect();
                } else if !command {
                    let typed = e.keystroke.key_char.as_ref().and_then(|s| s.chars().next());
                    let Some(c) = typed.filter(accepts) else {
                        return;
                    };
                    if next.chars().count() >= length {
                        return;
                    }
                    next.push(c);
                } else {
                    return;
                }
                cx.stop_propagation();
                if next == *code.read(cx) {
                    return;
                }
                update(&code, cx, |s| *s = next.clone());
                let value = SharedString::from(next);
                if let Some(change) = &change {
                    change(&value, window, cx);
                }
                if value.chars().count() == length
                    && let Some(complete) = &complete
                {
                    complete(&value, window, cx);
                }
            })
            .child(boxes)
    }
}

// ---------------------------------------------------------------------------
// TagsInput
// ---------------------------------------------------------------------------

/// Add `text` to the list unless it is empty, already there or over the limit.
fn add_tag(tags: &mut Vec<SharedString>, text: &str, max: usize) -> bool {
    let text = text.trim().trim_end_matches(',').trim();
    if text.is_empty() || tags.len() >= max || tags.iter().any(|t| t.as_ref() == text) {
        return false;
    }
    tags.push(SharedString::from(text.to_string()));
    true
}

/// Type and press enter or comma to make a chip; backspace on empty removes one.
#[derive(IntoElement)]
pub struct TagsInput {
    id: ElementId,
    label: Option<SharedString>,
    placeholder: SharedString,
    default_tags: Vec<SharedString>,
    max: usize,
    on_change: Option<ValueHandler<Vec<SharedString>>>,
}

impl TagsInput {
    pub fn new(id: impl Into<ElementId>) -> Self {
        TagsInput {
            id: id.into(),
            label: None,
            placeholder: "Add a tag".into(),
            default_tags: Vec::new(),
            max: usize::MAX,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn default_tags<S: Into<SharedString>>(mut self, tags: impl IntoIterator<Item = S>) -> Self {
        self.default_tags = tags.into_iter().map(Into::into).collect();
        self
    }

    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for TagsInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let max = self.max;
        let default_tags = self.default_tags;
        let tags = keyed(sub_id(&id, "tags"), window, cx, move || default_tags);
        let state = crate::input::text_state(sub_id(&id, "text"), self.placeholder, window, cx);
        let events = bridge(sub_id(&id, "events"), &state, read_line, window, cx);
        let on_change = self.on_change;

        // Enter always commits; typing commits as soon as a comma appears.
        let commit = |only_with_comma: bool| {
            let (state, tags, on_change) = (state.clone(), tags.clone(), on_change.clone());
            let handler: ValueHandler<SharedString> = Rc::new(move |text, window, cx| {
                if only_with_comma && !text.contains(',') {
                    return;
                }
                let mut next = tags.read(cx).clone();
                let mut added = false;
                for part in text.split(',') {
                    added |= add_tag(&mut next, part, max);
                }
                state.update(cx, |s, cx| s.set_value("", window, cx));
                if added {
                    update(&tags, cx, |s| *s = next.clone());
                    if let Some(on_change) = &on_change {
                        on_change(&next, window, cx);
                    }
                }
            });
            handler
        };
        let (change, submit) = (commit(true), commit(false));
        events.update(cx, |b, _| {
            b.change = Some(change);
            b.submit = Some(submit);
        });

        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        let empty = state.read(cx).value().is_empty();
        let list = tags.read(cx).clone();

        let remove: Rc<dyn Fn(usize, &mut Window, &mut App)> = {
            let (tags, on_change) = (tags.clone(), on_change.clone());
            Rc::new(move |i, window, cx| {
                let mut next = tags.read(cx).clone();
                if i >= next.len() {
                    return;
                }
                next.remove(i);
                update(&tags, cx, |s| *s = next.clone());
                if let Some(on_change) = &on_change {
                    on_change(&next, window, cx);
                }
            })
        };

        let chips = list.iter().enumerate().map(|(i, tag)| {
            let remove = remove.clone();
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
                .child(tag.clone())
                .child(mini(
                    sub_id(&id, format!("remove-{tag}")),
                    "x",
                    &t,
                    move |window, cx| remove(i, window, cx),
                ));
            motion::enter(sub_id(&id, format!("tag-{tag}")), (-8.0, 0.0), 220, chip)
        });

        let body = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.0))
            .w_full()
            .min_h(px(36.0))
            .p(px(5.0))
            .children(chips)
            .child(
                div()
                    .flex_1()
                    .min_w(px(120.0))
                    .child(Input::new(&state).appearance(false).bordered(false)),
            );

        let count = list.len();
        div()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .w_full()
            .children(self.label.map(|l| caption(&t, l)))
            .capture_action(move |_: &Backspace, window, cx| {
                if empty && count > 0 {
                    remove(count - 1, window, cx);
                    cx.stop_propagation();
                }
            })
            .child(frame(sub_id(&id, "frame"), &t, focused, false, body))
    }
}

// ---------------------------------------------------------------------------
// InputGroup
// ---------------------------------------------------------------------------

/// A field with text or a button joined to its sides.
#[derive(IntoElement)]
pub struct InputGroup {
    id: ElementId,
    placeholder: SharedString,
    leading: Option<SharedString>,
    trailing: Option<SharedString>,
    action: Option<(SharedString, ValueHandler<SharedString>)>,
    disabled: bool,
    default_value: SharedString,
    value: Option<SharedString>,
    on_change: Option<ValueHandler<SharedString>>,
}

impl InputGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        InputGroup {
            id: id.into(),
            placeholder: SharedString::default(),
            leading: None,
            trailing: None,
            action: None,
            disabled: false,
            default_value: SharedString::default(),
            value: None,
            on_change: None,
        }
    }

    /// Greyed out; neither the field nor the button works.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The text it starts with.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    /// Set from the app: the field takes this text whenever it changes between renders.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The text was edited.
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// e.g. "https://".
    pub fn leading(mut self, text: impl Into<SharedString>) -> Self {
        self.leading = Some(text.into());
        self
    }

    /// e.g. ".com".
    pub fn trailing(mut self, text: impl Into<SharedString>) -> Self {
        self.trailing = Some(text.into());
        self
    }

    /// A joined button; it receives the current text, as does enter.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        f: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }
}

impl RenderOnce for InputGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let disabled = self.disabled;
        let placeholder = self.placeholder;
        let initial = self.value.clone().unwrap_or(self.default_value);
        let state = window.use_keyed_state(sub_id(&id, "text"), cx, move |window, cx| {
            InputState::new(window, cx)
                .placeholder(placeholder)
                .default_value(initial)
        });
        if let Some(text) = follow(sub_id(&id, "value"), &self.value, window, cx) {
            put_text(&state, text, window, cx);
        }
        let events = bridge(sub_id(&id, "events"), &state, read_line, window, cx);
        let submit = self.action.as_ref().map(|a| a.1.clone()).filter(|_| !disabled);
        let change = self.on_change;
        events.update(cx, |b, _| {
            b.submit = submit;
            b.change = change;
        });
        let focused = !disabled && state.read(cx).focus_handle(cx).is_focused(window);

        let addon = |text: SharedString| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .h_full()
                .px(px(10.0))
                .bg(t.surface_raised)
                .text_color(t.fg_muted)
                .child(text)
        };
        let action = self.action.map(|(label, f)| {
            let state = state.clone();
            div().flex_none().pr(px(3.0)).child(
                Button::new(sub_id(&id, "action"))
                    .label(label)
                    .size(Size::Sm)
                    .disabled(disabled)
                    .on_click(move |_, window, cx| {
                        let value = state.read(cx).value();
                        f(&value, window, cx)
                    }),
            )
        });
        let body = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(36.0))
            .overflow_hidden()
            .children(self.leading.map(|s| addon(s).border_r_1().border_color(t.border)))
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
            .children(
                self.trailing
                    .map(|s| addon(s).border_l_1().border_color(t.border)),
            )
            .children(action);

        div()
            .w_full()
            .when(disabled, |d| d.opacity(0.5))
            .child(frame(sub_id(&id, "frame"), &t, focused, false, body))
    }
}

// ---------------------------------------------------------------------------
// VanishingPlaceholderInput
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Vanish {
    index: usize,
    waiting: bool,
    /// The text that was just sent, on its way out.
    gone: Option<SharedString>,
    sent: usize,
}

/// A prompt box whose placeholders take turns; sent text floats away.
#[derive(IntoElement)]
pub struct VanishingPlaceholderInput {
    id: ElementId,
    placeholders: Vec<SharedString>,
    on_submit: Option<ValueHandler<SharedString>>,
}

impl VanishingPlaceholderInput {
    pub fn new<S: Into<SharedString>>(
        id: impl Into<ElementId>,
        placeholders: impl IntoIterator<Item = S>,
    ) -> Self {
        VanishingPlaceholderInput {
            id: id.into(),
            placeholders: placeholders.into_iter().map(Into::into).collect(),
            on_submit: None,
        }
    }

    pub fn on_submit(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for VanishingPlaceholderInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let count = self.placeholders.len();
        let vanish = keyed(sub_id(&id, "vanish"), window, cx, Vanish::default);
        let state = crate::input::text_state(sub_id(&id, "text"), "", window, cx);
        let events = bridge(sub_id(&id, "events"), &state, read_line, window, cx);

        let send: Rc<dyn Fn(&mut Window, &mut App)> = {
            let (state, vanish, on_submit) = (state.clone(), vanish.clone(), self.on_submit);
            Rc::new(move |window, cx| {
                let value = state.read(cx).value();
                if value.trim().is_empty() {
                    return;
                }
                state.update(cx, |s, cx| s.set_value("", window, cx));
                update(&vanish, cx, |s| {
                    s.gone = Some(value.clone());
                    s.sent += 1;
                });
                if let Some(on_submit) = &on_submit {
                    on_submit(&value, window, cx);
                }
            })
        };
        let submit: ValueHandler<SharedString> = {
            let send = send.clone();
            Rc::new(move |_, window, cx| send(window, cx))
        };
        events.update(cx, |b, _| b.submit = Some(submit));

        if count > 1 && !vanish.read(cx).waiting {
            vanish.update(cx, |s, _| s.waiting = true);
            let weak = vanish.downgrade();
            window
                .spawn(cx, async move |cx| {
                    cx.background_executor().timer(Duration::from_millis(2600)).await;
                    cx.update(|_, cx| {
                        weak.update(cx, |s, cx| {
                            s.waiting = false;
                            s.index += 1;
                            cx.notify();
                        })
                        .ok();
                    })
                    .ok();
                })
                .detach();
        }

        let value = state.read(cx).value();
        let focused = state.read(cx).focus_handle(cx).is_focused(window);
        let (index, sent, gone) = {
            let v = vanish.read(cx);
            (v.index, v.sent, v.gone.clone())
        };

        let overlay = |text: SharedString| {
            div()
                .absolute()
                .left(px(12.0))
                .top_0()
                .h_full()
                .flex()
                .items_center()
                .whitespace_nowrap()
                .child(text)
        };
        let placeholder = value
            .is_empty()
            .then(|| self.placeholders.get(index % count.max(1)).cloned())
            .flatten()
            .map(|text| {
                overlay(text).text_color(t.fg_subtle).with_animation(
                    sub_id(&id, format!("ph-{index}")),
                    motion::once(450),
                    |el, v| el.top(px(14.0 * (1.0 - v))).opacity(v),
                )
            });
        let leaving = gone.map(|text| {
            overlay(text).text_color(t.accent).with_animation(
                sub_id(&id, format!("gone-{sent}")),
                motion::linear(600),
                |el, v| {
                    el.left(px(12.0 + 60.0 * v * v))
                        .top(px(-18.0 * v))
                        .opacity(1.0 - v)
                },
            )
        });

        let button = {
            let send = send.clone();
            Button::new(sub_id(&id, "send"))
                .icon("arrow-up")
                .size(Size::Sm)
                .pill()
                .disabled(value.trim().is_empty())
                .on_click(move |_, window, cx| send(window, cx))
        };
        let body = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(44.0))
            .pr(px(8.0))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .child(
                        div()
                            .w_full()
                            .child(Input::new(&state).appearance(false).bordered(false)),
                    )
                    .children(placeholder)
                    .children(leaving),
            )
            .child(button);

        div()
            .w_full()
            .child(search_frame(sub_id(&id, "frame"), &t, focused, body))
    }
}

// ---------------------------------------------------------------------------
// Field, Fieldset, Form
// ---------------------------------------------------------------------------

/// Label, required mark, hint and error around any control.
#[derive(IntoElement)]
pub struct Field {
    id: ElementId,
    label: SharedString,
    required: bool,
    hint: Option<SharedString>,
    error: Option<SharedString>,
    horizontal: bool,
    label_width: f32,
    children: Vec<AnyElement>,
}

impl Field {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Field {
            id: id.into(),
            label: label.into(),
            required: false,
            hint: None,
            error: None,
            horizontal: false,
            label_width: 120.0,
            children: Vec::new(),
        }
    }

    /// The label sits to the left of the control.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// Width of the label column of a horizontal field; 120 unless set.
    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = width;
        self
    }

    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }
}

impl gpui::ParentElement for Field {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Field {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let label = div()
            .flex()
            .gap(px(3.0))
            .child(caption(&t, self.label))
            .when(self.required, |d| {
                d.child(div().text_size(px(12.0)).text_color(t.danger).child("*"))
            });
        let below = message(&self.id, &t, self.error, self.hint);
        if self.horizontal {
            return div()
                .flex()
                .items_start()
                .gap(px(10.0))
                .w_full()
                .child(label.flex_none().w(px(self.label_width)).pt(px(9.0)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap(px(5.0))
                        .children(self.children)
                        .children(below),
                );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .w_full()
            .child(label)
            .children(self.children)
            .children(below)
    }
}

/// A titled box around related fields.
#[derive(IntoElement)]
pub struct Fieldset {
    legend: SharedString,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl Fieldset {
    pub fn new(legend: impl Into<SharedString>) -> Self {
        Fieldset {
            legend: legend.into(),
            description: None,
            children: Vec::new(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl gpui::ParentElement for Fieldset {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Fieldset {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .w_full()
            .p(px(14.0))
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(self.legend))
                    .children(
                        self.description
                            .map(|d| div().text_size(px(12.0)).text_color(t.fg_muted).child(d)),
                    ),
            )
            .children(self.children)
    }
}

/// Stacks fields in one or more columns, with the actions at the bottom right.
#[derive(IntoElement)]
pub struct Form {
    columns: usize,
    horizontal: Option<f32>,
    children: Vec<AnyElement>,
    actions: Vec<AnyElement>,
}

impl Default for Form {
    fn default() -> Self {
        Self::new()
    }
}

impl Form {
    pub fn new() -> Self {
        Form {
            columns: 1,
            horizontal: None,
            children: Vec::new(),
            actions: Vec::new(),
        }
    }

    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }

    /// Labels of the fields added with [`Self::field`] sit on the left, this wide.
    /// Call it before adding the fields.
    pub fn horizontal(mut self, label_width: f32) -> Self {
        self.horizontal = Some(label_width);
        self
    }

    /// A [`Field`] that follows the form's label layout.
    pub fn field(mut self, field: Field) -> Self {
        let field = match self.horizontal {
            Some(width) => field.horizontal().label_width(width),
            None => field,
        };
        self.children.push(field.into_any_element());
        self
    }
}

impl gpui::ParentElement for Form {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Form {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut rows = div().flex().flex_col().gap(px(14.0)).w_full();
        let mut children = self.children.into_iter().peekable();
        while children.peek().is_some() {
            let mut row = div().flex().items_start().gap(px(14.0)).w_full();
            for _ in 0..self.columns {
                // Empty cells keep the last row's columns the same width.
                row = row.child(div().flex_1().min_w_0().children(children.next()));
            }
            rows = rows.child(row);
        }
        rows.when(!self.actions.is_empty(), |d| {
            d.child(div().flex().justify_end().gap(px(8.0)).children(self.actions))
        })
    }
}

// ---------------------------------------------------------------------------
// FileDropzone and FileList
// ---------------------------------------------------------------------------

fn accepted(paths: &[PathBuf], accept: &[SharedString], multiple: bool) -> Vec<PathBuf> {
    let fits = |path: &&PathBuf| {
        accept.is_empty()
            || path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| accept.iter().any(|a| a.eq_ignore_ascii_case(e)))
    };
    let limit = if multiple { usize::MAX } else { 1 };
    paths.iter().filter(fits).take(limit).cloned().collect()
}

/// Drop files on it, or click to choose them.
#[derive(IntoElement)]
pub struct FileDropzone {
    id: ElementId,
    title: SharedString,
    accept: Vec<SharedString>,
    multiple: bool,
    on_files: Option<ValueHandler<Vec<PathBuf>>>,
}

impl FileDropzone {
    pub fn new(id: impl Into<ElementId>) -> Self {
        FileDropzone {
            id: id.into(),
            title: "Drop files here or click to browse".into(),
            accept: Vec::new(),
            multiple: true,
            on_files: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// Allowed extensions without the dot; empty means any.
    pub fn accept<S: Into<SharedString>>(mut self, extensions: impl IntoIterator<Item = S>) -> Self {
        self.accept = extensions.into_iter().map(Into::into).collect();
        self
    }

    pub fn single(mut self) -> Self {
        self.multiple = false;
        self
    }

    pub fn on_files(mut self, f: impl Fn(&Vec<PathBuf>, &mut Window, &mut App) + 'static) -> Self {
        self.on_files = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for FileDropzone {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let hovered = keyed(sub_id(&id, "hover"), window, cx, || false);
        let hover = *hovered.read(cx);
        let multiple = self.multiple;
        let accept = self.accept;
        let note: SharedString = if accept.is_empty() {
            "Any file type".into()
        } else {
            accept.join(", ").into()
        };
        let take: Rc<dyn Fn(&[PathBuf], &mut Window, &mut App)> = {
            let on_files = self.on_files;
            Rc::new(move |paths, window, cx| {
                let paths = accepted(paths, &accept, multiple);
                if let (false, Some(on_files)) = (paths.is_empty(), &on_files) {
                    on_files(&paths, window, cx);
                }
            })
        };
        let dropped = take.clone();
        let (accent, soft) = (t.accent, t.soft(Tone::Accent));

        let badge = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .size(px(44.0))
            .rounded(px(22.0))
            .bg(soft)
            .child(Icon::new("cloud-upload").size(22.0).color(accent))
            .with_spring(
                sub_id(&id, "lift"),
                motion::spring(BOUNCY, if hover { 1.0 } else { 0.0 }),
                |el, v| el.top(px(-6.0 * v)),
            );

        div()
            .id(id.clone())
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .w_full()
            .h(px(150.0))
            .rounded(px(t.radius + 2.0))
            .border_2()
            .border_dashed()
            .border_color(t.border_strong)
            .bg(t.surface)
            .cursor_pointer()
            .hover(move |s| s.border_color(accent))
            .drag_over::<ExternalPaths>(move |s, _, _, _| s.border_color(accent).bg(soft))
            .on_hover(move |over, _, cx| {
                let over = *over;
                update(&hovered, cx, |h| *h = over);
            })
            .on_drop(move |paths: &ExternalPaths, window, cx| dropped(paths.paths(), window, cx))
            .on_click(move |_, window, cx| {
                let chosen = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple,
                    prompt: Some("Choose".into()),
                });
                let take = take.clone();
                window
                    .spawn(cx, async move |cx| {
                        if let Ok(Ok(Some(paths))) = chosen.await {
                            cx.update(|window, cx| take(&paths, window, cx)).ok();
                        }
                    })
                    .detach();
            })
            .child(badge)
            .child(div().font_weight(FontWeight::MEDIUM).child(self.title))
            .child(div().text_size(px(11.5)).text_color(t.fg_subtle).child(note))
    }
}

/// One row of a [`FileList`].
#[derive(Clone, Debug)]
pub struct FileItem {
    pub name: SharedString,
    /// Bytes.
    pub size: u64,
    /// 0 to 1; 1 means done.
    pub progress: f32,
    pub failed: bool,
}

impl FileItem {
    pub fn new(name: impl Into<SharedString>, size: u64) -> Self {
        FileItem {
            name: name.into(),
            size,
            progress: 1.0,
            failed: false,
        }
    }

    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress.clamp(0.0, 1.0);
        self
    }

    pub fn failed(mut self) -> Self {
        self.failed = true;
        self
    }
}

fn human_size(bytes: u64) -> String {
    let b = bytes as f64;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if b < 1024.0 * 1024.0 {
        format!("{:.0} KB", b / 1024.0)
    } else {
        format!("{:.1} MB", b / (1024.0 * 1024.0))
    }
}

/// Chosen or uploading files with a progress bar each.
#[derive(IntoElement)]
pub struct FileList {
    id: ElementId,
    items: Vec<FileItem>,
    on_remove: Option<ValueHandler<usize>>,
}

impl FileList {
    pub fn new(id: impl Into<ElementId>, items: Vec<FileItem>) -> Self {
        FileList {
            id: id.into(),
            items,
            on_remove: None,
        }
    }

    pub fn on_remove(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for FileList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let on_remove = self.on_remove;
        let rows = self.items.into_iter().enumerate().map(|(i, item)| {
            let done = item.progress >= 1.0;
            let color = if item.failed {
                t.danger
            } else if done {
                t.success
            } else {
                t.accent
            };
            let status = if item.failed {
                "Failed".to_string()
            } else if done {
                human_size(item.size)
            } else {
                format!("{} - {:.0}%", human_size(item.size), item.progress * 100.0)
            };
            let icon = if item.failed {
                "circle-alert"
            } else if done {
                "circle-check"
            } else {
                "file"
            };
            let name = item.name.clone();
            let remove = on_remove.clone().map(|f| {
                mini(
                    sub_id(&id, format!("remove-{name}")),
                    "x",
                    &t,
                    move |window, cx| f(&i, window, cx),
                )
            });
            let progress = item.progress;
            let row = div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .p(px(10.0))
                .rounded(px(t.radius - 2.0))
                .border_1()
                .border_color(t.border)
                .bg(t.surface)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(Icon::new(icon).color(color))
                        .child(div().flex_1().min_w_0().truncate().child(item.name))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(if item.failed { t.danger } else { t.fg_subtle })
                                .child(status),
                        )
                        .children(remove),
                )
                .when(!done && !item.failed, |d| {
                    d.child(
                        div()
                            .w_full()
                            .h(px(4.0))
                            .rounded(px(2.0))
                            .bg(t.surface_raised)
                            .child(div().h_full().rounded(px(2.0)).bg(color).with_spring(
                                sub_id(&id, format!("progress-{name}")),
                                motion::spring(SMOOTH, progress),
                                |el, v| el.w(relative(v.clamp(0.0, 1.0))),
                            )),
                    )
                });
            motion::enter(sub_id(&id, format!("file-{name}")), (0.0, 10.0), 260, row)
        });
        div().flex().flex_col().gap(px(6.0)).w_full().children(rows)
    }
}

// ---------------------------------------------------------------------------
// SignaturePad
// ---------------------------------------------------------------------------

/// Pen strokes, in pixels from the pad's top left corner.
pub type Strokes = Vec<Vec<(f32, f32)>>;

#[derive(Default)]
struct Pad {
    strokes: Strokes,
    drawing: bool,
}

/// Sign with the mouse. Undo removes the last stroke.
#[derive(IntoElement)]
pub struct SignaturePad {
    id: ElementId,
    height: f32,
    on_change: Option<ValueHandler<Strokes>>,
}

impl SignaturePad {
    pub fn new(id: impl Into<ElementId>) -> Self {
        SignaturePad {
            id: id.into(),
            height: 160.0,
            on_change: None,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Called when a stroke ends, and after undo or clear.
    pub fn on_change(mut self, f: impl Fn(&Strokes, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

fn paint_strokes(origin: Point<Pixels>, strokes: &Strokes, color: Hsla, window: &mut Window) {
    let at = |p: (f32, f32)| point(origin.x + px(p.0), origin.y + px(p.1));
    for stroke in strokes {
        if let [dot] = stroke.as_slice() {
            let corner = point(origin.x + px(dot.0 - 1.5), origin.y + px(dot.1 - 1.5));
            let bounds = Bounds::new(corner, size(px(3.0), px(3.0)));
            window.paint_quad(gpui::fill(bounds, color).corner_radii(px(1.5)));
            continue;
        }
        let Some(first) = stroke.first() else {
            continue;
        };
        let mut path = PathBuilder::stroke(px(2.2));
        path.move_to(at(*first));
        for p in &stroke[1..] {
            path.line_to(at(*p));
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }
}

impl RenderOnce for SignaturePad {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let pad = keyed(sub_id(&id, "pad"), window, cx, Pad::default);
        let area = crate::overlay::trigger_bounds(sub_id(&id, "area"), window, cx);
        let strokes = pad.read(cx).strokes.clone();
        let empty = strokes.is_empty();
        let on_change = self.on_change;

        let finish: Rc<dyn Fn(&mut Window, &mut App)> = {
            let (pad, on_change) = (pad.clone(), on_change.clone());
            Rc::new(move |window, cx| {
                if !pad.read(cx).drawing {
                    return;
                }
                update(&pad, cx, |p| p.drawing = false);
                if let Some(on_change) = &on_change {
                    let strokes = pad.read(cx).strokes.clone();
                    on_change(&strokes, window, cx);
                }
            })
        };
        let edit = |part: &str, label: &'static str, icon: &'static str, clear: bool| {
            let (pad, on_change) = (pad.clone(), on_change.clone());
            Button::new(sub_id(&id, part))
                .label(label)
                .icon(icon)
                .variant(ButtonVariant::Ghost)
                .tone(Tone::Neutral)
                .size(Size::Sm)
                .disabled(empty)
                .on_click(move |_, window, cx| {
                    update(&pad, cx, |p| {
                        if clear {
                            p.strokes.clear();
                        } else {
                            p.strokes.pop();
                        }
                    });
                    if let Some(on_change) = &on_change {
                        let strokes = pad.read(cx).strokes.clone();
                        on_change(&strokes, window, cx);
                    }
                })
        };

        let ink = t.fg;
        let start = (pad.clone(), area.clone());
        let moved = (pad.clone(), area.clone());
        let (up, up_out) = (finish.clone(), finish);
        let surface = div()
            .id(sub_id(&id, "surface"))
            .relative()
            .w_full()
            .h(px(self.height))
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .bg(t.surface_sunken)
            .overflow_hidden()
            .cursor_crosshair()
            .child(crate::overlay::probe(&area))
            .child(
                div()
                    .absolute()
                    .left(px(16.0))
                    .right(px(16.0))
                    .bottom(px(32.0))
                    .h(px(1.0))
                    .bg(t.border_strong),
            )
            .when(empty, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(18.0))
                        .bottom(px(10.0))
                        .text_size(px(11.0))
                        .text_color(t.fg_subtle)
                        .child("Sign above the line"),
                )
            })
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| paint_strokes(bounds.origin, &strokes, ink, window),
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .on_mouse_down(MouseButton::Left, move |e, _, cx| {
                let origin = start.1.read(cx).0.origin;
                let at = (
                    f32::from(e.position.x - origin.x),
                    f32::from(e.position.y - origin.y),
                );
                update(&start.0, cx, |p| {
                    p.drawing = true;
                    p.strokes.push(vec![at]);
                });
            })
            .on_mouse_move(move |e, _, cx| {
                if !moved.0.read(cx).drawing {
                    return;
                }
                let origin = moved.1.read(cx).0.origin;
                let at = (
                    f32::from(e.position.x - origin.x),
                    f32::from(e.position.y - origin.y),
                );
                update(&moved.0, cx, |p| {
                    if let Some(stroke) = p.strokes.last_mut() {
                        stroke.push(at);
                    }
                });
            })
            .on_mouse_up(MouseButton::Left, move |_, window, cx| up(window, cx))
            .on_mouse_up_out(MouseButton::Left, move |_, window, cx| up_out(window, cx));

        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .w_full()
            .child(surface)
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(4.0))
                    .child(edit("undo", "Undo", "undo-2", false))
                    .child(edit("clear", "Clear", "trash", true)),
            )
    }
}

// ---------------------------------------------------------------------------
// ColorPicker and ColorSwatches
// ---------------------------------------------------------------------------

/// Hue, saturation and value, each 0 to 1.
#[derive(Clone, Copy, PartialEq)]
struct Hsv {
    h: f32,
    s: f32,
    v: f32,
}

impl Hsv {
    fn to_color(self) -> Hsla {
        let h = self.h.rem_euclid(1.0) * 6.0;
        let c = self.v * self.s;
        let x = c * (1.0 - (h % 2.0 - 1.0).abs());
        let (r, g, b) = match h as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = self.v - c;
        Rgba {
            r: r + m,
            g: g + m,
            b: b + m,
            a: 1.0,
        }
        .into()
    }

    fn from_rgb(r: f32, g: f32, b: f32) -> Self {
        let max = r.max(g).max(b);
        let delta = max - r.min(g).min(b);
        let h = if delta <= f32::EPSILON {
            0.0
        } else if max == r {
            ((g - b) / delta).rem_euclid(6.0)
        } else if max == g {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        };
        Hsv {
            h: h / 6.0,
            s: if max <= 0.0 { 0.0 } else { delta / max },
            v: max,
        }
    }

    fn from_color(color: Hsla) -> Self {
        let c = color.to_rgb();
        Self::from_rgb(c.r, c.g, c.b)
    }

    /// The colour and, when the text has eight digits, its opacity.
    fn from_hex(text: &str) -> Option<(Self, Option<f32>)> {
        let hex = text.trim().trim_start_matches('#');
        if hex.len() != 6 && hex.len() != 8 {
            return None;
        }
        let n = u32::from_str_radix(&hex[..6], 16).ok()?;
        let part = |shift: u32| ((n >> shift) & 0xff) as f32 / 255.0;
        let alpha = match hex.get(6..).filter(|a| !a.is_empty()) {
            Some(a) => Some(u8::from_str_radix(a, 16).ok()? as f32 / 255.0),
            None => None,
        };
        Some((Self::from_rgb(part(16), part(8), part(0)), alpha))
    }
}

/// `#rrggbb` for a colour.
pub fn to_hex(color: Hsla) -> String {
    let c = color.to_rgb();
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(c.r), byte(c.g), byte(c.b))
}

/// `#rrggbbaa`: [`to_hex`] with the opacity.
pub fn to_hex_alpha(color: Hsla) -> String {
    format!("{}{:02x}", to_hex(color), (color.a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

const SQUARE: u8 = 0;
const HUE: u8 = 1;
const ALPHA: u8 = 2;

/// What is being dragged in a colour picker: which one, and which of its areas.
#[derive(Clone)]
struct ColorDrag {
    id: ElementId,
    part: u8,
}

impl Render for ColorDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn unit(position: Pixels, start: Pixels, length: Pixels) -> f32 {
    let length = f32::from(length);
    if length <= 0.0 {
        return 0.0;
    }
    (f32::from(position - start) / length).clamp(0.0, 1.0)
}

/// A saturation square, a hue bar, an optional opacity bar, a hex field and presets.
#[derive(IntoElement)]
pub struct ColorPicker {
    id: ElementId,
    default_color: Option<Hsla>,
    presets: Vec<Hsla>,
    value: Option<Hsla>,
    alpha: bool,
    popover: bool,
    disabled: bool,
    on_change: Option<ValueHandler<Hsla>>,
}

impl ColorPicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ColorPicker {
            id: id.into(),
            default_color: None,
            presets: Vec::new(),
            value: None,
            alpha: false,
            popover: false,
            disabled: false,
            on_change: None,
        }
    }

    pub fn default_color(mut self, color: Hsla) -> Self {
        self.default_color = Some(color);
        self
    }

    /// Set from the app: the picker takes this colour whenever it changes between renders.
    pub fn value(mut self, color: Hsla) -> Self {
        self.value = Some(color);
        self
    }

    /// Adds an opacity bar; the hex field then shows `#rrggbbaa`.
    pub fn alpha(mut self) -> Self {
        self.alpha = true;
        self
    }

    /// Show only a swatch button that opens the picker in a floating panel.
    pub fn popover(mut self) -> Self {
        self.popover = true;
        self
    }

    /// Greyed out and not clickable.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn presets(mut self, presets: impl IntoIterator<Item = Hsla>) -> Self {
        self.presets = presets.into_iter().collect();
        self
    }

    pub fn on_change(mut self, f: impl Fn(&Hsla, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

const PICKER_WIDTH: f32 = 240.0;
const SQUARE_HEIGHT: f32 = 150.0;

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id = self.id;
        let (with_alpha, disabled) = (self.alpha, self.disabled);
        let first = self.value.or(self.default_color).unwrap_or(t.accent);
        let initial = (Hsv::from_color(first), if with_alpha { first.a } else { 1.0 });
        let text_of = move |color: Hsla| {
            if with_alpha {
                to_hex_alpha(color)
            } else {
                to_hex(color)
            }
        };
        let picked = keyed(sub_id(&id, "hsv"), window, cx, move || initial);
        let hex = window.use_keyed_state(sub_id(&id, "hex"), cx, move |window, cx| {
            InputState::new(window, cx).default_value(text_of(first))
        });
        if let Some(color) = follow(sub_id(&id, "value"), &self.value, window, cx) {
            let (hsv, alpha) = *picked.read(cx);
            let mut now = hsv.to_color();
            now.a = alpha;
            // The same colour keeps its hue, which black and grey would lose.
            if text_of(now) != text_of(color) {
                let next = (Hsv::from_color(color), if with_alpha { color.a } else { 1.0 });
                picked.update(cx, |p, _| *p = next);
                put_text(&hex, text_of(color).into(), window, cx);
            }
        }
        let events = bridge(sub_id(&id, "events"), &hex, read_line, window, cx);
        let square_area = crate::overlay::trigger_bounds(sub_id(&id, "sv-area"), window, cx);
        let hue_area = crate::overlay::trigger_bounds(sub_id(&id, "hue-area"), window, cx);
        let alpha_area = crate::overlay::trigger_bounds(sub_id(&id, "alpha-area"), window, cx);
        let button_area = crate::overlay::trigger_bounds(sub_id(&id, "button-area"), window, cx);
        let open = keyed(sub_id(&id, "open"), window, cx, || false);
        let on_change = self.on_change;

        // Every way of choosing ends here; `write_hex` is off while the hex field is typed in.
        let set: Rc<dyn Fn(Hsv, f32, bool, &mut Window, &mut App)> = {
            let (picked, hex) = (picked.clone(), hex.clone());
            Rc::new(move |next, alpha, write_hex, window, cx| {
                if disabled || *picked.read(cx) == (next, alpha) {
                    return;
                }
                update(&picked, cx, |s| *s = (next, alpha));
                let mut color = next.to_color();
                color.a = alpha;
                if write_hex {
                    hex.update(cx, |s, cx| s.set_value(text_of(color), window, cx));
                }
                if let Some(on_change) = &on_change {
                    on_change(&color, window, cx);
                }
            })
        };
        let typed: ValueHandler<SharedString> = {
            let (set, picked) = (set.clone(), picked.clone());
            Rc::new(move |text, window, cx| {
                if let Some((next, alpha)) = Hsv::from_hex(text) {
                    let alpha = alpha.filter(|_| with_alpha).unwrap_or(picked.read(cx).1);
                    set(next, alpha, false, window, cx);
                }
            })
        };
        events.update(cx, |b, _| b.change = Some(typed));

        let (now, alpha) = *picked.read(cx);
        let solid = now.to_color();
        let mut color = solid;
        color.a = alpha;
        let pure = Hsv {
            h: now.h,
            s: 1.0,
            v: 1.0,
        }
        .to_color();
        let white = hsla(0.0, 0.0, 1.0, 1.0);
        let black = hsla(0.0, 0.0, 0.0, 1.0);
        let layer = || div().absolute().top_0().left_0().size_full();
        let knob = |left: f32, top: f32| {
            div()
                .absolute()
                .left(px(left - 7.0))
                .top(px(top - 7.0))
                .size(px(14.0))
                .rounded(px(7.0))
                .border_2()
                .border_color(white)
                .shadow(t.shadow_sm())
        };

        // Turns a window position into a new colour, for the square and both bars.
        let pick: Rc<dyn Fn(u8, Point<Pixels>, &mut Window, &mut App)> = {
            let (picked, set) = (picked.clone(), set.clone());
            let (square_area, hue_area, alpha_area) =
                (square_area.clone(), hue_area.clone(), alpha_area.clone());
            Rc::new(move |part, at, window, cx| {
                let (mut next, mut alpha) = *picked.read(cx);
                match part {
                    HUE => {
                        let b = hue_area.read(cx).0;
                        next.h = unit(at.x, b.origin.x, b.size.width).min(0.999);
                    }
                    ALPHA => {
                        let b = alpha_area.read(cx).0;
                        alpha = unit(at.x, b.origin.x, b.size.width);
                    }
                    _ => {
                        let b = square_area.read(cx).0;
                        next.s = unit(at.x, b.origin.x, b.size.width);
                        next.v = 1.0 - unit(at.y, b.origin.y, b.size.height);
                    }
                }
                set(next, alpha, true, window, cx);
            })
        };
        let area = |part: u8| {
            let (down, drag, own) = (pick.clone(), pick.clone(), id.clone());
            let marker = ColorDrag { id: id.clone(), part };
            div()
                .id(sub_id(&id, format!("area-{part}")))
                .relative()
                .w_full()
                .cursor_crosshair()
                .on_mouse_down(MouseButton::Left, move |e, window, cx| {
                    down(part, e.position, window, cx)
                })
                .on_drag(marker, |m, _, _, cx| cx.new(|_| m.clone()))
                .on_drag_move::<ColorDrag>(move |e, window, cx| {
                    let marker = e.drag(cx);
                    if marker.id == own && marker.part == part {
                        drag(part, e.event.position, window, cx);
                    }
                })
        };

        let square = area(SQUARE)
            .h(px(SQUARE_HEIGHT))
            .child(crate::overlay::probe(&square_area))
            .child(layer().bg(linear_gradient(
                90.0,
                linear_color_stop(white, 0.0),
                linear_color_stop(pure, 1.0),
            )))
            .child(layer().bg(linear_gradient(
                180.0,
                linear_color_stop(black.opacity(0.0), 0.0),
                linear_color_stop(black, 1.0),
            )))
            .child(knob(now.s * PICKER_WIDTH, (1.0 - now.v) * SQUARE_HEIGHT));

        let mut bar = div().flex().w_full().h_full();
        for i in 0..6 {
            let at = |k: i32| {
                Hsv {
                    h: k as f32 / 6.0,
                    s: 1.0,
                    v: 1.0,
                }
                .to_color()
            };
            bar = bar.child(div().flex_1().h_full().bg(linear_gradient(
                90.0,
                linear_color_stop(at(i), 0.0),
                linear_color_stop(at(i + 1), 1.0),
            )));
        }
        let hue = area(HUE)
            .h(px(12.0))
            .child(crate::overlay::probe(&hue_area))
            .child(bar)
            .child(knob(now.h * PICKER_WIDTH, 6.0));
        let opacity = with_alpha.then(|| {
            area(ALPHA)
                .h(px(12.0))
                .bg(t.surface_sunken)
                .child(crate::overlay::probe(&alpha_area))
                .child(layer().bg(linear_gradient(
                    90.0,
                    linear_color_stop(solid.opacity(0.0), 0.0),
                    linear_color_stop(solid, 1.0),
                )))
                .child(knob(alpha * PICKER_WIDTH, 6.0))
        });

        let hex_focused = hex.read(cx).focus_handle(cx).is_focused(window);
        let hex_row = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .flex_none()
                    .size(px(34.0))
                    .rounded(px(t.radius - 2.0))
                    .bg(color),
            )
            .child(
                div().flex_1().child(frame(
                    sub_id(&id, "hex-frame"),
                    &t,
                    hex_focused,
                    false,
                    div().h(px(34.0)).flex().items_center().child(
                        Input::new(&hex)
                            .appearance(false)
                            .bordered(false)
                            .disabled(disabled),
                    ),
                )),
            );

        let presets = (!self.presets.is_empty()).then(|| {
            let set = set.clone();
            ColorSwatches::new(sub_id(&id, "presets"), self.presets)
                .size(18.0)
                .on_change_color(move |c, window, cx| {
                    set(Hsv::from_color(*c), alpha, true, window, cx)
                })
        });

        let body = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(10.0))
            .w(px(PICKER_WIDTH + 2.0))
            .child(square)
            .child(hue)
            .children(opacity)
            .child(hex_row)
            .children(presets);
        if !self.popover {
            return body.when(disabled, |d| d.opacity(0.5)).into_any_element();
        }

        let trigger = button_area.read(cx).0;
        let toggle = open.clone();
        let button = div()
            .id(sub_id(&id, "open-button"))
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.0))
            .h(px(36.0))
            .px(px(8.0))
            .rounded(px(t.radius - 2.0))
            .border_1()
            .border_color(t.border_strong)
            .bg(t.surface)
            .child(crate::overlay::probe(&button_area))
            .child(div().size(px(20.0)).rounded(px(5.0)).bg(color))
            .child(div().font_family(t.mono_family.clone()).child(text_of(color)))
            .when(disabled, |d| d.opacity(0.5))
            .when(!disabled, |d| {
                d.cursor_pointer()
                    .tab_index(0)
                    .on_click(move |_, _, cx| update(&toggle, cx, |o| *o = !*o))
            });
        let close = open.clone();
        let panel = (*open.read(cx) && !disabled).then(|| {
            let panel = div()
                .p(px(10.0))
                .rounded(px(t.radius))
                .border_1()
                .border_color(t.border_strong)
                .bg(t.surface_raised)
                .shadow(t.shadow_lg())
                .text_color(t.fg)
                .text_size(px(13.0))
                .on_mouse_down_out(move |e, _, cx| {
                    // The button closes the panel itself.
                    if !trigger.contains(&e.position) {
                        update(&close, cx, |o| *o = false);
                    }
                })
                .child(body);
            crate::overlay::floating(
                trigger,
                gpui::Anchor::TopLeft,
                gpui::Anchor::BottomLeft,
                6.0,
                motion::enter(sub_id(&id, "panel-in"), (0.0, -6.0), 180, panel),
            )
        });
        div()
            .flex_none()
            .child(button)
            .children(panel)
            .into_any_element()
    }
}

/// A row of colour dots; the chosen one gets a ring.
#[derive(IntoElement)]
pub struct ColorSwatches {
    id: ElementId,
    colors: Vec<Hsla>,
    selected: Option<usize>,
    size: f32,
    on_change: Option<ValueHandler<usize>>,
    on_color: Option<ValueHandler<Hsla>>,
}

impl ColorSwatches {
    pub fn new(id: impl Into<ElementId>, colors: impl IntoIterator<Item = Hsla>) -> Self {
        ColorSwatches {
            id: id.into(),
            colors: colors.into_iter().collect(),
            selected: None,
            size: 24.0,
            on_change: None,
            on_color: None,
        }
    }

    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Like [`Self::on_change`] but with the colour itself.
    pub fn on_change_color(mut self, f: impl Fn(&Hsla, &mut Window, &mut App) + 'static) -> Self {
        self.on_color = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for ColorSwatches {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let dot = self.size;
        let selected = self.selected;
        let dots = self.colors.into_iter().enumerate().map(|(i, color)| {
            let (on_change, on_color) = (self.on_change.clone(), self.on_color.clone());
            let on = selected == Some(i);
            let ring = div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .rounded_full()
                .border_2()
                .with_spring(
                    sub_id(&id, format!("ring-{i}")),
                    motion::spring(BOUNCY, if on { 1.0 } else { 0.0 }),
                    move |el, v| el.border_color(color.opacity(v.clamp(0.0, 1.0))),
                );
            div()
                .id(sub_id(&id, format!("swatch-{i}")))
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(dot + 8.0))
                .cursor_pointer()
                .active(|s| s.opacity(0.7))
                .child(div().size(px(dot)).rounded_full().bg(color))
                .child(ring)
                .on_click(move |_, window, cx| {
                    if let Some(f) = &on_change {
                        f(&i, window, cx);
                    }
                    if let Some(f) = &on_color {
                        f(&color, window, cx);
                    }
                })
        });
        div().flex().flex_wrap().gap(px(4.0)).children(dots)
    }
}
