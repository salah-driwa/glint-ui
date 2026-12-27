//! Animated text.
//!
//! Effects that play once start when first drawn; give them a new id to replay.
//! With reduced motion every effect shows its finished, still form.

use std::time::Instant;

use gpui::{AnimationExt as _, HighlightStyle, StyledText};

use crate::prelude::*;
use crate::state::{keyed, sub_id};

/// Seconds since the element with this id was first drawn.
pub(crate) fn clock(id: &ElementId, window: &mut Window, cx: &mut App) -> f32 {
    let start = keyed(sub_id(id, "clock"), window, cx, Instant::now);
    start.read(cx).elapsed().as_secs_f32()
}

/// Ask for another frame, unless the user wants things still.
pub(crate) fn next_frame(window: &mut Window, cx: &App) {
    if !cx.reduce_motion() {
        window.request_animation_frame();
    }
}

/// A repeatable pseudo-random number from 0 to 1.
pub(crate) fn noise(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297a_2d39);
    x ^= x >> 15;
    (x % 10_000) as f32 / 10_000.0
}

/// One text element with a colour per character; it still wraps like normal text.
fn colored(text: &str, color: impl Fn(usize, char) -> Option<Hsla>) -> StyledText {
    let highlights: Vec<_> = text
        .char_indices()
        .enumerate()
        .filter_map(|(ix, (at, ch))| {
            color(ix, ch).map(|color| {
                (
                    at..at + ch.len_utf8(),
                    HighlightStyle {
                        color: Some(color),
                        ..Default::default()
                    },
                )
            })
        })
        .collect();
    StyledText::new(SharedString::from(text.to_string())).with_highlights(highlights)
}

/// Words wrap as units; `letter` draws each character, numbered across the whole text.
fn by_letter(text: &str, size: f32, letter: impl Fn(usize, char) -> AnyElement) -> gpui::Div {
    let mut row = div()
        .flex()
        .flex_wrap()
        .gap_x(px(size * 0.28))
        .text_size(px(size))
        .line_height(px(size * 1.35));
    let mut ix = 0;
    for word in text.split_whitespace() {
        let mut group = div().flex().flex_none();
        for ch in word.chars() {
            group = group.child(letter(ix, ch));
            ix += 1;
        }
        row = row.child(group);
    }
    row
}

// Typewriter

/// Types one phrase, or types and deletes several in turn.
#[derive(IntoElement)]
pub struct Typewriter {
    id: ElementId,
    phrases: Vec<SharedString>,
    speed: f32,
    pause: f32,
    looping: bool,
    size: f32,
}

impl Typewriter {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Typewriter {
            id: id.into(),
            phrases: Vec::new(),
            speed: 18.0,
            pause: 1.4,
            looping: false,
            size: 20.0,
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.phrases.push(text.into());
        self
    }

    /// Characters typed per second.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed.max(1.0);
        self
    }

    /// Seconds a finished phrase stays before it is deleted.
    pub fn pause(mut self, seconds: f32) -> Self {
        self.pause = seconds;
        self
    }

    pub fn looping(mut self) -> Self {
        self.looping = true;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The phrase showing at `t`, how many characters of it, and whether anything is still to come.
    fn at(&self, t: f32) -> (usize, usize, bool) {
        let count = self.phrases.len();
        let lengths: Vec<usize> = self.phrases.iter().map(|p| p.chars().count()).collect();
        let span = |ix: usize| {
            let typed = lengths[ix] as f32 / self.speed;
            let last = ix + 1 == count && !self.looping;
            let after = if last {
                0.0
            } else {
                self.pause + typed / 2.0 + 0.25
            };
            typed + after
        };
        let total: f32 = (0..count).map(span).sum();
        let mut t = if self.looping && total > 0.0 { t % total } else { t };
        for ix in 0..count {
            let typed = lengths[ix] as f32 / self.speed;
            let last = ix + 1 == count && !self.looping;
            if t < typed {
                return (ix, (t * self.speed) as usize, true);
            }
            if last {
                return (ix, lengths[ix], false);
            }
            if t < typed + self.pause {
                return (ix, lengths[ix], true);
            }
            if t < span(ix) {
                let gone = ((t - typed - self.pause) * self.speed * 2.0) as usize;
                return (ix, lengths[ix].saturating_sub(gone), true);
            }
            t -= span(ix);
        }
        (count - 1, lengths[count - 1], false)
    }
}

impl RenderOnce for Typewriter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let elapsed = clock(&self.id, window, cx);
        let shown: String = if self.phrases.is_empty() {
            String::new()
        } else if cx.reduce_motion() {
            self.phrases[0].to_string()
        } else {
            let (ix, chars, more) = self.at(elapsed);
            if more {
                window.request_animation_frame();
            }
            self.phrases[ix].chars().take(chars).collect()
        };
        div()
            .flex()
            .items_center()
            .h(px(self.size * 1.5))
            .text_size(px(self.size))
            .child(shown)
            .child(
                div()
                    .ml(px(2.0))
                    .w(px(2.0))
                    .h(px(self.size * 1.1))
                    .bg(t.accent)
                    .with_animation(sub_id(&self.id, "caret"), motion::looping(1060), |el, t| {
                        el.opacity(if t < 0.5 { 1.0 } else { 0.0 })
                    }),
            )
    }
}

// TextGenerate

/// Words fade and rise into place one after another.
#[derive(IntoElement)]
pub struct TextGenerate {
    id: ElementId,
    text: SharedString,
    word_delay: f32,
    size: f32,
}

impl TextGenerate {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        TextGenerate {
            id: id.into(),
            text: text.into(),
            word_delay: 70.0,
            size: 16.0,
        }
    }

    /// Milliseconds between words.
    pub fn word_delay(mut self, ms: u64) -> Self {
        self.word_delay = ms as f32;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for TextGenerate {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        const FADE: f32 = 420.0;
        let count = self.text.split_whitespace().count();
        let total = self.word_delay * count as f32 + FADE;
        let delay = self.word_delay;
        let mut row = div()
            .flex()
            .flex_wrap()
            .gap_x(px(self.size * 0.28))
            .text_size(px(self.size))
            .line_height(px(self.size * 1.5));
        for (ix, word) in self.text.split_whitespace().enumerate() {
            row = row.child(div().relative().child(word.to_string()).with_animation(
                sub_id(&self.id, ix),
                motion::linear(total as u64),
                move |el, t| {
                    let p = motion::ease_out_cubic((t * total - delay * ix as f32) / FADE);
                    el.opacity(p).top(px(8.0 * (1.0 - p)))
                },
            ));
        }
        row
    }
}

// FlipWords

/// Cycles through words; the new one rises in letter by letter while the old one leaves upward.
#[derive(IntoElement)]
pub struct FlipWords {
    id: ElementId,
    words: Vec<SharedString>,
    interval: f32,
    size: f32,
}

impl FlipWords {
    pub fn new(id: impl Into<ElementId>, words: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        FlipWords {
            id: id.into(),
            words: words.into_iter().map(Into::into).collect(),
            interval: 2.2,
            size: 24.0,
        }
    }

    /// Seconds each word stays.
    pub fn interval(mut self, seconds: f32) -> Self {
        self.interval = seconds.max(0.8);
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for FlipWords {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let size = self.size;
        let elapsed = clock(&self.id, window, cx);
        let root = div()
            .relative()
            .flex_none()
            .text_size(px(size))
            .line_height(px(size * 1.4))
            .font_weight(FontWeight::BOLD)
            .text_color(t.accent);
        let count = self.words.len();
        if count == 0 {
            return root;
        }
        // The longest word, unseen, reserves the room.
        let longest = self
            .words
            .iter()
            .max_by_key(|w| w.chars().count())
            .cloned()
            .unwrap_or_default();
        let root = root.child(div().invisible().whitespace_nowrap().child(longest));
        let layer = || div().absolute().left_0().top_0().flex().whitespace_nowrap();
        if cx.reduce_motion() {
            return root.child(layer().child(self.words[0].clone()));
        }
        window.request_animation_frame();

        let step = (elapsed / self.interval) as usize;
        let local = elapsed - step as f32 * self.interval;
        let leave = motion::ease_out_cubic(local / 0.3);
        let mut incoming = layer();
        for (ix, ch) in self.words[step % count].chars().enumerate() {
            let p = ((local - 0.035 * ix as f32) / 0.35).clamp(0.0, 1.0);
            incoming = incoming.child(
                div()
                    .relative()
                    .top(px(size * 0.7 * (1.0 - motion::ease_out_back(p))))
                    .opacity(p)
                    .child(ch.to_string()),
            );
        }
        root.when(step > 0 && leave < 1.0, |d| {
            d.child(
                layer()
                    .top(px(-size * 0.8 * leave))
                    .opacity(1.0 - leave)
                    .child(self.words[(step - 1) % count].clone()),
            )
        })
        .child(incoming)
    }
}

// NumberTicker

fn format_number(value: f32, decimals: usize, grouped: bool) -> String {
    let raw = format!("{:.*}", decimals, value.abs());
    let (whole, fraction) = match raw.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (raw.as_str(), None),
    };
    let mut out = String::new();
    if value < 0.0 && raw.chars().any(|c| c != '0' && c != '.') {
        out.push('-');
    }
    for (ix, ch) in whole.chars().enumerate() {
        if grouped && ix > 0 && (whole.len() - ix) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if let Some(fraction) = fraction {
        out.push('.');
        out.push_str(fraction);
    }
    out
}

/// A number that counts to its value, and on to each new one.
#[derive(IntoElement)]
pub struct NumberTicker {
    id: ElementId,
    value: f32,
    decimals: usize,
    prefix: SharedString,
    suffix: SharedString,
    size: f32,
}

impl NumberTicker {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        NumberTicker {
            id: id.into(),
            value,
            decimals: 0,
            prefix: SharedString::default(),
            suffix: SharedString::default(),
            size: 28.0,
        }
    }

    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    pub fn prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.prefix = prefix.into();
        self
    }

    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = suffix.into();
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for NumberTicker {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (decimals, prefix, suffix) = (self.decimals, self.prefix, self.suffix);
        div()
            .text_size(px(self.size))
            .font_weight(FontWeight::BOLD)
            .with_spring(
                sub_id(&self.id, "value"),
                motion::spring(motion::GENTLE, self.value).from(0.0),
                move |el, v| el.child(format!("{prefix}{}{suffix}", format_number(v, decimals, true))),
            )
    }
}

// RollingDigits

/// An odometer: each digit rolls to its new place.
#[derive(IntoElement)]
pub struct RollingDigits {
    id: ElementId,
    value: u64,
    min_digits: usize,
    size: f32,
}

impl RollingDigits {
    pub fn new(id: impl Into<ElementId>, value: u64) -> Self {
        RollingDigits {
            id: id.into(),
            value,
            min_digits: 1,
            size: 28.0,
        }
    }

    pub fn min_digits(mut self, digits: usize) -> Self {
        self.min_digits = digits;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for RollingDigits {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let text = format!("{:0width$}", self.value, width = self.min_digits);
        let count = text.len();
        let height = (self.size * 1.25).round();
        let width = self.size * 0.62;
        let mut row = div()
            .flex()
            .text_size(px(self.size))
            .line_height(px(height))
            .font_weight(FontWeight::BOLD);
        for (ix, ch) in text.chars().enumerate() {
            // Numbered from the right, so a new leading digit does not shift the others.
            let place = count - ix;
            if place < count && place % 3 == 0 {
                row = row.child(div().child(","));
            }
            let digit = ch.to_digit(10).unwrap_or(0) as f32;
            let mut strip = div().absolute().left_0().flex().flex_col();
            for n in 0..10 {
                strip = strip.child(
                    div()
                        .flex()
                        .flex_none()
                        .justify_center()
                        .w(px(width))
                        .h(px(height))
                        .child(n.to_string()),
                );
            }
            row = row.child(
                div()
                    .relative()
                    .w(px(width))
                    .h(px(height))
                    .overflow_hidden()
                    .child(strip.with_spring(
                        sub_id(&self.id, place),
                        motion::spring(motion::SMOOTH, digit).from(0.0),
                        move |el, v| el.top(px(-v * height)),
                    )),
            );
        }
        row
    }
}

// SplitText

/// Letters rise into place one after another, with a small overshoot.
#[derive(IntoElement)]
pub struct SplitText {
    id: ElementId,
    text: SharedString,
    step: f32,
    size: f32,
}

impl SplitText {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        SplitText {
            id: id.into(),
            text: text.into(),
            step: 30.0,
            size: 26.0,
        }
    }

    /// Milliseconds between letters.
    pub fn step(mut self, ms: u64) -> Self {
        self.step = ms as f32;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for SplitText {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        const RISE: f32 = 480.0;
        let (id, size, step) = (self.id, self.size, self.step);
        let total = step * self.text.chars().count() as f32 + RISE;
        by_letter(&self.text, size, |ix, ch| {
            div()
                .relative()
                .child(ch.to_string())
                .with_animation(sub_id(&id, ix), motion::linear(total as u64), move |el, t| {
                    let p = ((t * total - step * ix as f32) / RISE).clamp(0.0, 1.0);
                    el.top(px(size * 0.7 * (1.0 - motion::ease_out_back(p))))
                        .opacity(motion::ease_out_cubic(p))
                })
                .into_any_element()
        })
        .font_weight(FontWeight::BOLD)
    }
}

// GradientText

/// A gradient over the theme colours, optionally drifting.
#[derive(IntoElement)]
pub struct GradientText {
    id: ElementId,
    text: SharedString,
    animated: bool,
    size: f32,
}

impl GradientText {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        GradientText {
            id: id.into(),
            text: text.into(),
            animated: false,
            size: 28.0,
        }
    }

    pub fn animated(mut self) -> Self {
        self.animated = true;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for GradientText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let stops = [t.accent, t.info, t.series(6), t.series(7)];
        let mut drift = 0.0;
        if self.animated && !cx.reduce_motion() {
            drift = clock(&self.id, window, cx) * 0.2;
            window.request_animation_frame();
        }
        let count = self.text.chars().count().max(2);
        // A moving gradient uses the whole loop of colours; a still one does not come back round.
        let span = if self.animated { 1.0 } else { 0.74 };
        div()
            .text_size(px(self.size))
            .line_height(px(self.size * 1.35))
            .font_weight(FontWeight::BOLD)
            .child(colored(&self.text, |ix, _| {
                let at = (ix as f32 / (count - 1) as f32 * span - drift).rem_euclid(1.0) * 4.0;
                let from = at as usize % 4;
                Some(motion::mix(stops[from], stops[(from + 1) % 4], at.fract()))
            }))
    }
}

// ShinyText

/// Muted text with a band of light passing over it.
#[derive(IntoElement)]
pub struct ShinyText {
    id: ElementId,
    text: SharedString,
    period: f32,
    size: f32,
}

impl ShinyText {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        ShinyText {
            id: id.into(),
            text: text.into(),
            period: 2.6,
            size: 18.0,
        }
    }

    /// Seconds per pass.
    pub fn period(mut self, seconds: f32) -> Self {
        self.period = seconds.max(0.5);
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for ShinyText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let elapsed = clock(&self.id, window, cx);
        let center = if cx.reduce_motion() {
            -1.0
        } else {
            window.request_animation_frame();
            (elapsed / self.period).fract() * 1.8 - 0.4
        };
        let count = self.text.chars().count().max(2);
        div()
            .text_size(px(self.size))
            .line_height(px(self.size * 1.4))
            .text_color(t.fg_subtle)
            .child(colored(&self.text, |ix, _| {
                let x = ix as f32 / (count - 1) as f32;
                let lit = (1.0 - (x - center).abs() / 0.22).max(0.0);
                Some(motion::mix(t.fg_subtle, t.fg, lit))
            }))
    }
}

// GlitchText

/// Short bursts of colour split and sliced, shifted lines.
#[derive(IntoElement)]
pub struct GlitchText {
    id: ElementId,
    text: SharedString,
    size: f32,
    background: Option<Hsla>,
}

impl GlitchText {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        GlitchText {
            id: id.into(),
            text: text.into(),
            size: 32.0,
            background: None,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The colour behind the text, which the shifted slices cover it with. Default: surface.
    pub fn background(mut self, color: Hsla) -> Self {
        self.background = Some(color);
        self
    }
}

impl RenderOnce for GlitchText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let elapsed = clock(&self.id, window, cx);
        let size = self.size;
        let line = (size * 1.3).round();
        let background = self.background.unwrap_or(t.surface);
        let text = self.text;
        let layer = |dx: f32, dy: f32| {
            div()
                .absolute()
                .left(px(dx))
                .top(px(dy))
                .whitespace_nowrap()
                .child(text.clone())
        };
        next_frame(window, cx);
        let glitching = !cx.reduce_motion() && (elapsed % 2.2) < 0.38;
        let frame = (elapsed * 18.0) as u32;
        let jitter = |k: u32| (noise(frame * 13 + k) - 0.5) * 2.0;

        let mut root = div()
            .relative()
            .flex_none()
            .h(px(line))
            .text_size(px(size))
            .line_height(px(line))
            .font_weight(FontWeight::BOLD);
        if glitching {
            root = root
                .child(layer(-2.0 - 2.0 * jitter(1).abs(), jitter(2)).text_color(t.danger.opacity(0.8)))
                .child(layer(2.0 + 2.0 * jitter(3).abs(), jitter(4)).text_color(t.info.opacity(0.8)));
        }
        root = root.child(div().relative().whitespace_nowrap().child(text.clone()));
        if glitching {
            for k in 0..2u32 {
                let top = noise(frame * 7 + k) * line * 0.75;
                let height = 2.0 + noise(frame * 11 + k) * line * 0.2;
                root = root.child(
                    div()
                        .absolute()
                        .left(px(-8.0))
                        .right(px(-8.0))
                        .top(px(top))
                        .h(px(height))
                        .overflow_hidden()
                        .bg(background)
                        .child(layer(8.0 + jitter(5 + k) * 8.0, -top)),
                );
            }
        }
        root
    }
}

// DecryptedText

const CIPHER: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ0123456789#$%&*+=?<>/";

/// Scrambled characters settle into the text from left to right.
#[derive(IntoElement)]
pub struct DecryptedText {
    id: ElementId,
    text: SharedString,
    duration: f32,
    size: f32,
}

impl DecryptedText {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        DecryptedText {
            id: id.into(),
            text: text.into(),
            duration: 1.4,
            size: 18.0,
        }
    }

    /// Seconds until the whole text is readable.
    pub fn duration(mut self, seconds: f32) -> Self {
        self.duration = seconds.max(0.1);
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for DecryptedText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let elapsed = clock(&self.id, window, cx);
        let count = self.text.chars().count();
        let shown = if cx.reduce_motion() || elapsed >= self.duration {
            count
        } else {
            window.request_animation_frame();
            (elapsed / self.duration * count as f32) as usize
        };
        let frame = (elapsed * 20.0) as u32;
        let scrambled: String = self
            .text
            .chars()
            .enumerate()
            .map(|(ix, ch)| {
                if ix < shown || ch.is_whitespace() {
                    ch
                } else {
                    let pick = noise(frame.wrapping_mul(131).wrapping_add(ix as u32)) * CIPHER.len() as f32;
                    CIPHER[(pick as usize).min(CIPHER.len() - 1)] as char
                }
            })
            .collect();
        div()
            .font_family(t.mono_family.clone())
            .text_size(px(self.size))
            .line_height(px(self.size * 1.4))
            .child(colored(&scrambled, |ix, _| (ix >= shown).then_some(t.accent)))
    }
}

// WaveText

/// Letters bob in a travelling wave.
#[derive(IntoElement)]
pub struct WaveText {
    id: ElementId,
    text: SharedString,
    amplitude: f32,
    size: f32,
}

impl WaveText {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        WaveText {
            id: id.into(),
            text: text.into(),
            amplitude: 5.0,
            size: 24.0,
        }
    }

    pub fn amplitude(mut self, pixels: f32) -> Self {
        self.amplitude = pixels;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for WaveText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let elapsed = clock(&self.id, window, cx);
        let amplitude = if cx.reduce_motion() {
            0.0
        } else {
            window.request_animation_frame();
            self.amplitude
        };
        by_letter(&self.text, self.size, |ix, ch| {
            div()
                .relative()
                .top(px((elapsed * 5.0 - ix as f32 * 0.5).sin() * amplitude))
                .child(ch.to_string())
                .into_any_element()
        })
        .py(px(self.amplitude))
        .font_weight(FontWeight::SEMIBOLD)
    }
}

// MarkerHighlight

/// A marker stroke, or an underline, drawn across a short phrase.
#[derive(IntoElement)]
pub struct MarkerHighlight {
    id: ElementId,
    text: SharedString,
    tone: Tone,
    underline: bool,
    delay: f32,
    size: f32,
}

impl MarkerHighlight {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        MarkerHighlight {
            id: id.into(),
            text: text.into(),
            tone: Tone::Accent,
            underline: false,
            delay: 0.0,
            size: 18.0,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    /// Milliseconds before the stroke starts.
    pub fn delay(mut self, ms: u64) -> Self {
        self.delay = ms as f32;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for MarkerHighlight {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        const DRAW: f32 = 700.0;
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let delay = self.delay;
        let total = delay + DRAW;
        let underline = self.underline;
        let stroke = div()
            .absolute()
            .left_0()
            .bottom_0()
            .rounded(px(if underline { 2.0 } else { 5.0 }))
            .map(|d| {
                if underline {
                    d.h(px(3.0)).bg(color)
                } else {
                    d.h(px(self.size * 1.35)).bg(color.opacity(0.32))
                }
            })
            .with_animation(
                sub_id(&self.id, "stroke"),
                motion::linear(total as u64),
                move |el, t| el.w(relative(motion::ease_in_out_cubic((t * total - delay) / DRAW))),
            );
        div()
            .relative()
            .flex_none()
            .px(px(4.0))
            .text_size(px(self.size))
            .line_height(px(self.size * 1.35))
            .whitespace_nowrap()
            .child(stroke)
            .child(div().relative().child(self.text))
    }
}

// SparklesText

/// Text with small sparkles twinkling around it.
#[derive(IntoElement)]
pub struct SparklesText {
    id: ElementId,
    text: SharedString,
    count: usize,
    size: f32,
}

impl SparklesText {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        SparklesText {
            id: id.into(),
            text: text.into(),
            count: 8,
            size: 30.0,
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for SparklesText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let elapsed = clock(&self.id, window, cx);
        let elapsed = if cx.reduce_motion() { 0.0 } else { elapsed };
        next_frame(window, cx);
        let mut root = div()
            .relative()
            .flex_none()
            .px(px(10.0))
            .py(px(8.0))
            .text_size(px(self.size))
            .line_height(px(self.size * 1.3))
            .font_weight(FontWeight::BOLD)
            .whitespace_nowrap()
            .child(self.text);
        for ix in 0..self.count as u32 {
            let life = elapsed / (1.1 + noise(ix) * 0.9) + noise(ix + 100);
            let round = life as u32;
            let seed = round.wrapping_mul(977) + ix * 31;
            let size = (life.fract() * std::f32::consts::PI).sin() * (10.0 + noise(ix + 7) * 9.0);
            if size < 1.0 {
                continue;
            }
            let color = if ix % 2 == 0 { t.warning } else { t.accent };
            root = root.child(
                div()
                    .absolute()
                    .left(relative(noise(seed)))
                    .top(relative(noise(seed + 1)))
                    .ml(px(-size / 2.0))
                    .mt(px(-size / 2.0))
                    .child(Icon::new("sparkle").size(size).color(color)),
            );
        }
        root
    }
}

// SplitFlap

const FLAPS: &str = " ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,:-!?/";
const FLAP_STEP: f32 = 0.055;
const FLAP_LAG: f32 = 0.05;

struct Board {
    target: SharedString,
    from: Vec<char>,
    start: Instant,
}

fn flap_index(ch: char) -> usize {
    FLAPS.chars().position(|c| c == ch).unwrap_or(0)
}

/// The character in cell `ix` at `t`, the one coming next, and how far the flap has fallen.
fn flap_at(from: char, to: char, t: f32, ix: usize) -> (char, char, Option<f32>) {
    let count = FLAPS.chars().count();
    let nth = |n: usize| FLAPS.chars().nth(n % count).unwrap_or(' ');
    let start = flap_index(from);
    let steps = (flap_index(to) + count - start) % count;
    let progress = ((t - ix as f32 * FLAP_LAG) / FLAP_STEP).max(0.0);
    let step = progress as usize;
    if step >= steps {
        (to, to, None)
    } else {
        (nth(start + step), nth(start + step + 1), Some(progress.fract()))
    }
}

/// Half of a character cell, the top or the bottom, showing `height` pixels next to the hinge.
fn half(ch: char, top: bool, width: f32, full: f32, height: f32, fill: Hsla) -> gpui::Div {
    let offset = if top { height - full / 2.0 } else { -full / 2.0 };
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .overflow_hidden()
        .bg(fill)
        .child(
            div()
                .absolute()
                .left_0()
                .top(px(offset))
                .w(px(width))
                .h(px(full))
                .flex()
                .items_center()
                .justify_center()
                .child(ch.to_string()),
        )
}

/// A departure board: each cell flips through the alphabet to its letter.
#[derive(IntoElement)]
pub struct SplitFlap {
    id: ElementId,
    text: SharedString,
    cells: usize,
    size: f32,
}

impl SplitFlap {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        SplitFlap {
            id: id.into(),
            text: text.into(),
            cells: 0,
            size: 24.0,
        }
    }

    /// Keep at least this many cells, so the board does not change width.
    pub fn cells(mut self, cells: usize) -> Self {
        self.cells = cells;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for SplitFlap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let target: SharedString = self.text.to_uppercase().into();
        let board = keyed(sub_id(&self.id, "board"), window, cx, || Board {
            target: target.clone(),
            from: Vec::new(),
            start: Instant::now(),
        });
        if board.read(cx).target != target {
            board.update(cx, |b, _| {
                // Carry on from whatever is showing right now.
                let elapsed = b.start.elapsed().as_secs_f32();
                let width = b.from.len().max(b.target.chars().count());
                let showing = (0..width)
                    .map(|ix| {
                        let from = b.from.get(ix).copied().unwrap_or(' ');
                        let to = b.target.chars().nth(ix).unwrap_or(' ');
                        flap_at(from, to, elapsed, ix).0
                    })
                    .collect();
                b.from = showing;
                b.target = target.clone();
                b.start = Instant::now();
            });
        }
        let (from, elapsed) = {
            let b = board.read(cx);
            (b.from.clone(), b.start.elapsed().as_secs_f32())
        };

        let cells = self.cells.max(target.chars().count());
        let width = (self.size * 0.95).round();
        let full = (self.size * 1.6 / 2.0).round() * 2.0;
        let mid = full / 2.0;
        let fill = t.surface_sunken;
        let mut row = div()
            .flex()
            .flex_wrap()
            .gap(px(3.0))
            .text_size(px(self.size))
            .line_height(px(full))
            .font_family(t.mono_family.clone())
            .font_weight(FontWeight::BOLD);
        let mut moving = false;
        for ix in 0..cells {
            let to = target.chars().nth(ix).unwrap_or(' ');
            let before = from.get(ix).copied().unwrap_or(' ');
            let (now, next, fall) = if cx.reduce_motion() {
                (to, to, None)
            } else {
                flap_at(before, to, elapsed, ix)
            };
            moving |= now != to;
            let mut cell = div()
                .relative()
                .flex()
                .flex_col()
                .flex_none()
                .w(px(width))
                .h(px(full))
                .rounded(px(4.0))
                .child(half(next, true, width, full, mid, fill))
                .child(half(now, false, width, full, mid, fill));
            if let Some(f) = fall {
                let (ch, top, height) = if f < 0.5 {
                    (now, true, mid * (1.0 - 2.0 * f))
                } else {
                    (next, false, mid * (2.0 * f - 1.0))
                };
                cell = cell.child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(if top { mid - height } else { mid }))
                        .child(half(ch, top, width, full, height, t.surface_raised)),
                );
            }
            row = row.child(
                cell.child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(mid))
                        .w(px(width))
                        .h(px(1.0))
                        .bg(t.border_strong),
                ),
            );
        }
        if moving {
            window.request_animation_frame();
        }
        row
    }
}
