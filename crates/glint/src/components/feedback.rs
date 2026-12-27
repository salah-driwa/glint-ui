//! Telling the user what is going on: messages, progress, loading and empty states.

use std::f32::consts::{PI, TAU};
use std::rc::Rc;

use gpui::{AnimationExt as _, Div};

use crate::components::button::Size;
use crate::components::charts::draw::{self, canvas_of, dims, pt};
use crate::prelude::*;
use crate::presence::presence;
use crate::state::sub_id;

fn tone_icon(tone: Tone) -> &'static str {
    match tone {
        Tone::Success => "circle-check",
        Tone::Warning => "triangle-alert",
        Tone::Danger => "octagon-alert",
        Tone::Neutral | Tone::Accent | Tone::Info => "info",
    }
}

// ---------------------------------------------------------------------------
// Alert and callout
// ---------------------------------------------------------------------------

/// A boxed message with an icon, optionally dismissible.
#[derive(IntoElement)]
pub struct Alert {
    id: ElementId,
    tone: Tone,
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<SharedString>,
    action: Option<AnyElement>,
    on_close: Option<Handler>,
}

impl Alert {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Alert {
            id: id.into(),
            tone: Tone::Info,
            title: title.into(),
            description: None,
            icon: None,
            action: None,
            on_close: None,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let icon = self.icon.unwrap_or_else(|| tone_icon(self.tone).into());
        let close_id = sub_id(&self.id, "close");
        let body = div()
            .flex()
            .w_full()
            .items_start()
            .gap(px(10.0))
            .p(px(12.0))
            .rounded(px(t.radius))
            .border_1()
            .border_color(color.opacity(0.35))
            .bg(t.soft(self.tone))
            .child(Icon::new(icon).size(17.0).color(color))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(self.title))
                    .when_some(self.description, |d, text| {
                        d.child(div().text_color(t.fg_muted).child(text))
                    }),
            )
            .when_some(self.action, |d, action| d.child(action))
            .when_some(self.on_close, |d, close| {
                d.child(
                    div()
                        .id(close_id)
                        .p(px(2.0))
                        .rounded(px(5.0))
                        .cursor_pointer()
                        .hover(|s| s.bg(color.opacity(0.18)))
                        .child(Icon::new("x").size(14.0).color(t.fg_muted))
                        .on_click(move |_, window, cx| close(window, cx)),
                )
            });
        motion::enter(self.id, (0.0, -8.0), motion::SLOW, body)
    }
}

/// A quieter note set into running text, with a coloured spine.
#[derive(IntoElement)]
pub struct Callout {
    tone: Tone,
    title: Option<SharedString>,
    icon: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl Callout {
    pub fn new(tone: Tone) -> Self {
        Callout {
            tone,
            title: None,
            icon: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

impl ParentElement for Callout {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Callout {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let icon = self.icon.unwrap_or_else(|| tone_icon(self.tone).into());
        div()
            .flex()
            .w_full()
            .rounded(px(t.radius))
            .bg(t.surface_raised)
            .child(div().flex_none().w(px(3.0)).rounded(px(2.0)).bg(color))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .px(px(12.0))
                    .py(px(10.0))
                    .when_some(self.title, |d, title| {
                        d.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(color)
                                .child(Icon::new(icon).size(14.0).color(color))
                                .child(title),
                        )
                    })
                    .children(self.children),
            )
    }
}

// ---------------------------------------------------------------------------
// Progress
// ---------------------------------------------------------------------------

/// A bar from 0 to 1 that springs to its value. Can be striped or indeterminate.
#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    value: f32,
    tone: Tone,
    size: Size,
    label: Option<SharedString>,
    show_value: bool,
    striped: bool,
    indeterminate: bool,
}

impl Progress {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Progress {
            id: id.into(),
            value: 0.0,
            tone: Tone::Accent,
            size: Size::Md,
            label: None,
            show_value: false,
            striped: false,
            indeterminate: false,
        }
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0.0, 1.0);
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

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }
}

/// Slanted bands that travel along the fill, kept inside the round ends.
fn stripes(phase: f32) -> impl IntoElement {
    canvas_of(move |b, window, _| {
        let (w, h) = dims(b);
        let step = (h * 2.0).max(10.0);
        let inside = Bounds {
            origin: pt(b, h / 2.0, 0.0),
            size: size(px((w - h).max(0.0)), b.size.height),
        };
        window.with_content_mask(Some(gpui::ContentMask { bounds: inside }), |window| {
            let mut x = -step + phase * step;
            while x < w + h {
                draw::polygon(
                    window,
                    &[
                        pt(b, x, h),
                        pt(b, x + h, 0.0),
                        pt(b, x + h + step / 2.0, 0.0),
                        pt(b, x + step / 2.0, h),
                    ],
                    hsla(0.0, 0.0, 1.0, 0.2),
                );
                x += step;
            }
        });
    })
}

impl RenderOnce for Progress {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let height = match self.size {
            Size::Sm => 4.0,
            Size::Md => 8.0,
            Size::Lg => 14.0,
        };
        let track = div()
            .relative()
            .w_full()
            .h(px(height))
            .rounded_full()
            .bg(t.surface_raised);
        let striped = self.striped;
        let track = if self.indeterminate {
            track.child(
                div()
                    .absolute()
                    .top_0()
                    .h_full()
                    .rounded_full()
                    .bg(color)
                    .with_animation(sub_id(&self.id, "loop"), motion::looping(1400), |d, p| {
                        let start = lerp(-0.4, 1.0, motion::ease_in_out_cubic(p));
                        let from = start.max(0.0);
                        let to = (start + 0.4).min(1.0);
                        d.left(relative(from)).w(relative((to - from).max(0.0)))
                    }),
            )
        } else {
            let stripe_id = sub_id(&self.id, "stripes");
            track.child(div().h_full().with_spring(
                sub_id(&self.id, "fill"),
                motion::spring(motion::GENTLE, self.value).from(0.0),
                move |d, v| {
                    let d = d.w(relative(v.clamp(0.0, 1.0))).rounded_full().bg(color);
                    if striped {
                        d.child(
                            div()
                                .size_full()
                                .with_animation(stripe_id, motion::looping(700), |d, p| d.child(stripes(p))),
                        )
                    } else {
                        d
                    }
                },
            ))
        };
        let value = (!self.indeterminate && self.show_value)
            .then(|| SharedString::from(format!("{:.0}%", self.value * 100.0)));
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(6.0))
            .when(self.label.is_some() || value.is_some(), |d| {
                d.child(
                    div()
                        .flex()
                        .justify_between()
                        .text_size(px(12.0))
                        .child(div().child(self.label.unwrap_or_default()))
                        .child(div().text_color(t.fg_muted).children(value)),
                )
            })
            .child(track)
    }
}

/// The value written in the middle of an arc.
fn arc_caption(value: f32, label: Option<SharedString>, diameter: f32, t: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .text_size(px(diameter * 0.18))
                .font_weight(FontWeight::BOLD)
                .child(format!("{:.0}%", value * 100.0)),
        )
        .when_some(label, |d, label| {
            d.child(div().text_size(px(11.0)).text_color(t.fg_muted).child(label))
        })
}

/// A circular progress ring.
#[derive(IntoElement)]
pub struct RingProgress {
    id: ElementId,
    value: f32,
    tone: Tone,
    diameter: f32,
    thickness: f32,
    label: Option<SharedString>,
}

impl RingProgress {
    pub fn new(id: impl Into<ElementId>) -> Self {
        RingProgress {
            id: id.into(),
            value: 0.0,
            tone: Tone::Accent,
            diameter: 96.0,
            thickness: 9.0,
            label: None,
        }
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0.0, 1.0);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for RingProgress {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let track = t.surface_raised;
        let (diameter, thickness) = (self.diameter, self.thickness);
        div()
            .relative()
            .flex_none()
            .size(px(diameter))
            .child(div().size_full().with_spring(
                self.id,
                motion::spring(motion::GENTLE, self.value).from(0.0),
                move |d, v| {
                    d.child(canvas_of(move |b, window, _| {
                        let c = b.center();
                        let r = (diameter - thickness) / 2.0;
                        let half = thickness / 2.0;
                        draw::sector(window, c, (r - half, r + half), (0.0, TAU), track);
                        draw::round_arc(
                            window,
                            c,
                            r,
                            thickness,
                            (0.0, v.clamp(0.0, 1.0) * TAU * 0.999),
                            color,
                        );
                    }))
                },
            ))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(arc_caption(self.value, self.label, diameter, &t)),
            )
    }
}

/// Half a ring, for dashboards.
#[derive(IntoElement)]
pub struct SemiCircleProgress {
    id: ElementId,
    value: f32,
    tone: Tone,
    width: f32,
    label: Option<SharedString>,
}

impl SemiCircleProgress {
    pub fn new(id: impl Into<ElementId>) -> Self {
        SemiCircleProgress {
            id: id.into(),
            value: 0.0,
            tone: Tone::Accent,
            width: 160.0,
            label: None,
        }
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0.0, 1.0);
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

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for SemiCircleProgress {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let track = t.surface_raised;
        let width = self.width;
        let thickness = width * 0.09;
        let height = width / 2.0 + thickness / 2.0;
        div()
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .child(div().size_full().with_spring(
                self.id,
                motion::spring(motion::GENTLE, self.value).from(0.0),
                move |d, v| {
                    d.child(canvas_of(move |b, window, _| {
                        let c = pt(b, width / 2.0, width / 2.0);
                        let r = (width - thickness) / 2.0;
                        let from = -PI / 2.0;
                        draw::round_arc(window, c, r, thickness, (from, PI / 2.0), track);
                        draw::round_arc(
                            window,
                            c,
                            r,
                            thickness,
                            (from, from + PI * v.clamp(0.0, 1.0)),
                            color,
                        );
                    }))
                },
            ))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .flex()
                    .justify_center()
                    .child(arc_caption(self.value, self.label, width, &t)),
            )
    }
}

/// A row of segments that light up; the colour changes past the thresholds.
#[derive(IntoElement)]
pub struct Meter {
    id: ElementId,
    value: f32,
    segments: usize,
    warn: f32,
    danger: f32,
    label: Option<SharedString>,
}

impl Meter {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Meter {
            id: id.into(),
            value: 0.0,
            segments: 24,
            warn: 0.65,
            danger: 0.85,
            label: None,
        }
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0.0, 1.0);
        self
    }

    pub fn segments(mut self, segments: usize) -> Self {
        self.segments = segments.max(1);
        self
    }

    /// Where the warning and danger colours begin, from 0 to 1.
    pub fn thresholds(mut self, warn: f32, danger: f32) -> Self {
        self.warn = warn;
        self.danger = danger;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for Meter {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (segments, warn, danger) = (self.segments, self.warn, self.danger);
        let (good, mid, bad, off) = (t.success, t.warning, t.danger, t.surface_raised);
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(6.0))
            .when_some(self.label, |d, label| {
                d.child(
                    div()
                        .flex()
                        .justify_between()
                        .text_size(px(12.0))
                        .child(label)
                        .child(
                            div()
                                .text_color(t.fg_muted)
                                .child(format!("{:.0}%", self.value * 100.0)),
                        ),
                )
            })
            .child(div().w_full().with_spring(
                self.id,
                motion::spring(motion::GENTLE, self.value).from(0.0),
                move |d, v| {
                    d.flex().gap(px(3.0)).children((0..segments).map(|i| {
                        let at = (i as f32 + 0.5) / segments as f32;
                        let lit = if at >= danger {
                            bad
                        } else if at >= warn {
                            mid
                        } else {
                            good
                        };
                        div()
                            .flex_1()
                            .h(px(16.0))
                            .rounded(px(2.0))
                            .bg(if at <= v { lit } else { off })
                    }))
                },
            ))
    }
}

// ---------------------------------------------------------------------------
// Spinners
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SpinnerKind {
    #[default]
    Ring,
    Dots,
    Bars,
    Pulse,
    Orbit,
}

#[derive(IntoElement)]
pub struct Spinner {
    id: ElementId,
    kind: SpinnerKind,
    diameter: f32,
    color: Option<Hsla>,
}

impl Spinner {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Spinner {
            id: id.into(),
            kind: SpinnerKind::Ring,
            diameter: 24.0,
            color: None,
        }
    }

    pub fn kind(mut self, kind: SpinnerKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

fn spinner_frame(kind: SpinnerKind, b: Bounds<Pixels>, p: f32, color: Hsla, window: &mut Window) {
    let (w, h) = dims(b);
    let c = b.center();
    match kind {
        SpinnerKind::Ring => {
            let width = w * 0.11;
            let r = (w - width) / 2.0;
            draw::sector(
                window,
                c,
                (r - width / 2.0, r + width / 2.0),
                (0.0, TAU),
                color.opacity(0.18),
            );
            // The head runs ahead while the tail catches up.
            let start = p * TAU;
            let span = (0.18 + 0.5 * (p * PI).sin()) * PI;
            draw::round_arc(window, c, r, width, (start, start + span), color);
        }
        SpinnerKind::Dots => {
            let r = w * 0.12;
            for i in 0..3 {
                let wave = (((p - i as f32 * 0.16) * TAU).sin()).max(0.0);
                draw::disc(
                    window,
                    pt(b, r + (w - 2.0 * r) * i as f32 / 2.0, h / 2.0 - wave * h * 0.22),
                    r,
                    color.opacity(0.45 + 0.55 * wave),
                );
            }
        }
        SpinnerKind::Bars => {
            let bar = w / 7.0;
            for i in 0..4 {
                let wave = 0.5 + 0.5 * ((p - i as f32 * 0.14) * TAU).sin();
                let tall = h * (0.3 + 0.7 * wave);
                draw::rect(
                    window,
                    Bounds {
                        origin: pt(b, i as f32 * bar * 2.0, (h - tall) / 2.0),
                        size: size(px(bar), px(tall)),
                    },
                    bar / 2.0,
                    color,
                );
            }
        }
        SpinnerKind::Pulse => {
            for offset in [0.0, 0.5] {
                let q = (p + offset) % 1.0;
                draw::disc(window, c, w / 2.0 * q, color.opacity((1.0 - q) * 0.7));
            }
            draw::disc(window, c, w * 0.14, color);
        }
        SpinnerKind::Orbit => {
            let r = w * 0.38;
            draw::sector(window, c, (r - 0.75, r + 0.75), (0.0, TAU), color.opacity(0.2));
            draw::disc(window, c, w * 0.14, color);
            draw::disc(window, draw::polar(c, r, p * TAU), w * 0.1, color);
            draw::disc(
                window,
                draw::polar(c, r, p * TAU + PI),
                w * 0.06,
                color.opacity(0.55),
            );
        }
    }
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().accent);
        let kind = self.kind;
        let period = match kind {
            SpinnerKind::Ring => 900,
            SpinnerKind::Dots | SpinnerKind::Bars => 1000,
            SpinnerKind::Pulse => 1400,
            SpinnerKind::Orbit => 1200,
        };
        div().flex_none().size(px(self.diameter)).with_animation(
            self.id,
            motion::looping(period),
            move |d, p| {
                d.child(canvas_of(move |b, window, _| {
                    spinner_frame(kind, b, p, color, window)
                }))
            },
        )
    }
}

// ---------------------------------------------------------------------------
// Skeleton and loading overlay
// ---------------------------------------------------------------------------

/// A placeholder shape with a light sweeping over it.
#[derive(IntoElement)]
pub struct Skeleton {
    id: ElementId,
    width: Option<f32>,
    height: f32,
    radius: f32,
}

impl Skeleton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Skeleton {
            id: id.into(),
            width: None,
            height: 14.0,
            radius: 6.0,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn circle(mut self, diameter: f32) -> Self {
        self.width = Some(diameter);
        self.height = diameter;
        self.radius = diameter / 2.0;
        self
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let base = t.surface_raised;
        let shine = t.fg.opacity(if t.is_dark() { 0.09 } else { 0.06 });
        let radius = self.radius;
        div()
            .map(|d| match self.width {
                Some(w) => d.flex_none().w(px(w)),
                None => d.w_full(),
            })
            .h(px(self.height))
            .with_animation(self.id, motion::looping(1500), move |d, p| {
                d.child(canvas_of(move |b, window, _| {
                    let (w, h) = dims(b);
                    let r = radius.min(w / 2.0).min(h / 2.0).max(0.0);
                    draw::rect(window, b, r, base);
                    // Thin upright slices, each cut to the rounded outline.
                    let band = (w * 0.35).clamp(30.0, 180.0);
                    let middle = lerp(-band, w + band, p);
                    let mut x = (middle - band).max(0.0);
                    while x < (middle + band).min(w) {
                        let near = 1.0 - ((x - middle) / band).abs();
                        let edge = x.min(w - x - 2.0).max(0.0);
                        let inset = if edge < r {
                            r - (r * r - (r - edge) * (r - edge)).max(0.0).sqrt()
                        } else {
                            0.0
                        };
                        draw::rect(
                            window,
                            Bounds {
                                origin: pt(b, x, inset),
                                size: size(px(2.0f32.min(w - x)), px((h - inset * 2.0).max(0.0))),
                            },
                            0.0,
                            shine.opacity(near.max(0.0)),
                        );
                        x += 2.0;
                    }
                }))
            })
    }
}

/// Dims its children and blocks them while `loading`.
#[derive(IntoElement)]
pub struct LoadingOverlay {
    id: ElementId,
    loading: bool,
    label: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl LoadingOverlay {
    pub fn new(id: impl Into<ElementId>) -> Self {
        LoadingOverlay {
            id: id.into(),
            loading: false,
            label: None,
            children: Vec::new(),
        }
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl ParentElement for LoadingOverlay {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for LoadingOverlay {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let exit = std::time::Duration::from_millis(motion::BASE);
        let phase = presence(sub_id(&self.id, "presence"), self.loading, exit, window, cx);
        div()
            .relative()
            .w_full()
            .children(self.children)
            .when_some(phase, |d, phase| {
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .occlude()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(10.0))
                        .rounded(px(t.radius))
                        .bg(t.surface.opacity(0.82))
                        .child(Spinner::new(sub_id(&self.id, "spinner")).diameter(30.0))
                        .when_some(self.label, |d, label| {
                            d.child(div().text_color(t.fg_muted).child(label))
                        })
                        .with_animation(
                            sub_id(&self.id, phase.key()),
                            motion::once(motion::BASE),
                            move |d, p| d.opacity(phase.visibility(p)),
                        ),
                )
            })
    }
}

// ---------------------------------------------------------------------------
// Empty state and result
// ---------------------------------------------------------------------------

/// Nothing here yet, and what to do about it.
#[derive(IntoElement)]
pub struct EmptyState {
    id: ElementId,
    icon: SharedString,
    title: SharedString,
    description: Option<SharedString>,
    action: Option<AnyElement>,
}

impl EmptyState {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        EmptyState {
            id: id.into(),
            icon: "inbox".into(),
            title: title.into(),
            description: None,
            action: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let body = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .p(px(28.0))
            .w_full()
            .rounded(px(t.radius))
            .border_1()
            .border_dashed()
            .border_color(t.border_strong)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(52.0))
                    .rounded_full()
                    .bg(t.surface_raised)
                    .child(Icon::new(self.icon).size(24.0).color(t.fg_muted)),
            )
            .child(div().font_weight(FontWeight::SEMIBOLD).child(self.title))
            .when_some(self.description, |d, text| {
                d.child(div().text_color(t.fg_muted).child(text))
            })
            .when_some(self.action, |d, action| d.child(div().pt(px(6.0)).child(action)));
        motion::enter(self.id, (0.0, 10.0), motion::SLOW, body)
    }
}

/// The outcome of an action, with a mark that draws itself. Change the id to replay.
#[derive(IntoElement)]
pub struct ResultView {
    id: ElementId,
    tone: Tone,
    title: SharedString,
    description: Option<SharedString>,
    action: Option<AnyElement>,
}

impl ResultView {
    /// `tone` picks the mark: Success a tick, Danger a cross, Warning `!`, the rest `i`.
    pub fn new(id: impl Into<ElementId>, tone: Tone, title: impl Into<SharedString>) -> Self {
        ResultView {
            id: id.into(),
            tone,
            title: title.into(),
            description: None,
            action: None,
        }
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

/// Stroke `strokes` one after another, showing the first `t` (0 to 1) of their length.
fn draw_strokes(window: &mut Window, strokes: &[[Point<Pixels>; 2]], t: f32, width: f32, color: Hsla) {
    let each = 1.0 / strokes.len() as f32;
    for (i, [from, to]) in strokes.iter().enumerate() {
        let part = ((t - each * i as f32) / each).clamp(0.0, 1.0);
        if part <= 0.0 {
            continue;
        }
        let end = point(from.x + (to.x - from.x) * part, from.y + (to.y - from.y) * part);
        draw::line(window, &[*from, end], width, color);
        draw::disc(window, *from, width / 2.0, color);
        draw::disc(window, end, width / 2.0, color);
    }
}

impl RenderOnce for ResultView {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let tone = self.tone;
        let color = t.tone(tone);
        let soft = t.soft(tone);
        let mark = div().flex_none().size(px(72.0)).with_animation(
            sub_id(&self.id, "mark"),
            motion::linear(900),
            move |d, p| {
                d.child(canvas_of(move |b, window, _| {
                    let c = b.center();
                    let ring = motion::ease_out_cubic(p / 0.55);
                    let pen = motion::ease_out_cubic((p - 0.4) / 0.6);
                    draw::disc(window, c, 34.0 * motion::ease_out_back((p / 0.5).min(1.0)), soft);
                    draw::round_arc(window, c, 33.0, 3.0, (0.0, ring * TAU * 0.999), color);
                    let at = |x: f32, y: f32| point(c.x + px(x), c.y + px(y));
                    let strokes: Vec<[Point<Pixels>; 2]> = match tone {
                        Tone::Success => {
                            vec![[at(-14.0, 1.0), at(-4.0, 11.0)], [at(-4.0, 11.0), at(15.0, -9.0)]]
                        }
                        Tone::Danger => vec![
                            [at(-11.0, -11.0), at(11.0, 11.0)],
                            [at(11.0, -11.0), at(-11.0, 11.0)],
                        ],
                        Tone::Warning => vec![[at(0.0, -15.0), at(0.0, 4.0)], [at(0.0, 13.0), at(0.0, 13.2)]],
                        _ => vec![[at(0.0, -13.0), at(0.0, -12.8)], [at(0.0, -3.0), at(0.0, 14.0)]],
                    };
                    draw_strokes(window, &strokes, pen, 4.5, color);
                }))
            },
        );
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.0))
            .p(px(20.0))
            .child(mark)
            .child(
                div()
                    .text_size(px(18.0))
                    .font_weight(FontWeight::BOLD)
                    .child(self.title),
            )
            .when_some(self.description, |d, text| {
                d.child(div().text_color(t.fg_muted).child(text))
            })
            .when_some(self.action, |d, action| d.child(div().pt(px(6.0)).child(action)))
    }
}

// ---------------------------------------------------------------------------
// Multi step loader, status dot, liquid gauge
// ---------------------------------------------------------------------------

const STEP: f32 = 34.0;

/// A list of stages that scrolls as they complete. Set `current` to the one in progress;
/// a value equal to the number of steps means all are done.
#[derive(IntoElement)]
pub struct MultiStepLoader {
    id: ElementId,
    steps: Vec<SharedString>,
    current: usize,
}

impl MultiStepLoader {
    pub fn new<T: Into<SharedString>>(id: impl Into<ElementId>, steps: impl IntoIterator<Item = T>) -> Self {
        MultiStepLoader {
            id: id.into(),
            steps: steps.into_iter().map(Into::into).collect(),
            current: 0,
        }
    }

    pub fn current(mut self, current: usize) -> Self {
        self.current = current;
        self
    }
}

impl RenderOnce for MultiStepLoader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let current = self.current;
        let focus = current.min(self.steps.len().saturating_sub(1)) as f32;
        let steps = self.steps;
        let id = self.id.clone();
        let visible = 5.0;
        div()
            .relative()
            .w_full()
            .h(px(STEP * visible))
            .overflow_hidden()
            .child(div().absolute().left_0().right_0().with_spring(
                self.id,
                motion::spring(motion::SMOOTH, focus),
                move |d, at| {
                    d.top(px(STEP * (visible / 2.0 - 0.5 - at)))
                        .children(steps.into_iter().enumerate().map(|(i, step)| {
                            let fade = (1.0 - (i as f32 - at).abs() * 0.3).clamp(0.1, 1.0);
                            let mark = if i < current {
                                Icon::new("circle-check")
                                    .size(18.0)
                                    .color(t.success)
                                    .into_any_element()
                            } else if i == current {
                                Spinner::new(sub_id(&id, "spin"))
                                    .diameter(18.0)
                                    .into_any_element()
                            } else {
                                Icon::new("circle-dashed")
                                    .size(18.0)
                                    .color(t.fg_subtle)
                                    .into_any_element()
                            };
                            div()
                                .h(px(STEP))
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .opacity(fade)
                                .when(i == current, |d| d.font_weight(FontWeight::SEMIBOLD))
                                .child(mark)
                                .child(step)
                        }))
                },
            ))
    }
}

/// A small dot, with a ripple while something is live.
#[derive(IntoElement)]
pub struct StatusDot {
    id: ElementId,
    tone: Tone,
    pulse: bool,
    label: Option<SharedString>,
}

impl StatusDot {
    pub fn new(id: impl Into<ElementId>, tone: Tone) -> Self {
        StatusDot {
            id: id.into(),
            tone,
            pulse: false,
            label: None,
        }
    }

    pub fn pulse(mut self, pulse: bool) -> Self {
        self.pulse = pulse;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for StatusDot {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = cx.theme().tone(self.tone);
        let pulse = self.pulse;
        let dot = div().flex_none().size(px(18.0));
        let paint = move |d: Div, p: f32| {
            d.child(canvas_of(move |b, window, _| {
                let c = b.center();
                if pulse {
                    draw::disc(window, c, 4.5 + 4.5 * p, color.opacity(0.5 * (1.0 - p)));
                }
                draw::disc(window, c, 4.5, color);
            }))
        };
        let dot = if pulse {
            dot.with_animation(self.id, motion::looping(1500), paint)
                .into_any_element()
        } else {
            paint(dot, 0.0).into_any_element()
        };
        div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(dot)
            .children(self.label)
    }
}

/// A round vessel filled to `value` with a moving wave.
#[derive(IntoElement)]
pub struct LiquidGauge {
    id: ElementId,
    value: f32,
    tone: Tone,
    diameter: f32,
}

impl LiquidGauge {
    pub fn new(id: impl Into<ElementId>) -> Self {
        LiquidGauge {
            id: id.into(),
            value: 0.0,
            tone: Tone::Info,
            diameter: 120.0,
        }
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0.0, 1.0);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }
}

/// One wave filling a circle of radius `r` up to `level`, cut to the circle.
fn wave(window: &mut Window, c: Point<Pixels>, r: f32, level: f32, shift: f32, color: Hsla) {
    let surface = r - 2.0 * r * level;
    let height = r * 0.07 * (level * PI).sin();
    let mut top = Vec::new();
    let mut bottom = Vec::new();
    for i in 0..=64 {
        let x = -r + 2.0 * r * i as f32 / 64.0;
        let chord = (r * r - x * x).max(0.0).sqrt();
        let y = surface + height * ((x / r * 1.3 + shift) * PI).sin();
        let y = y.clamp(-chord, chord);
        top.push(point(c.x + px(x), c.y + px(y)));
        bottom.push(point(c.x + px(x), c.y + px(chord)));
    }
    bottom.reverse();
    top.extend(bottom);
    draw::polygon(window, &top, color);
}

impl RenderOnce for LiquidGauge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let back = t.surface_raised;
        let diameter = self.diameter;
        let wave_id = sub_id(&self.id, "wave");
        div()
            .relative()
            .flex_none()
            .size(px(diameter))
            .child(div().size_full().with_spring(
                self.id,
                motion::spring(motion::GENTLE, self.value).from(0.0),
                move |d, level| {
                    let level = level.clamp(0.0, 1.0);
                    d.child(
                        div()
                            .size_full()
                            .with_animation(wave_id, motion::looping(2200), move |d, p| {
                                d.child(canvas_of(move |b, window, _| {
                                    let c = b.center();
                                    let r = diameter / 2.0;
                                    draw::disc(window, c, r, back);
                                    wave(window, c, r - 5.0, level, p * 2.0 + 0.8, color.opacity(0.45));
                                    wave(window, c, r - 5.0, level, -p * 2.0, color.opacity(0.85));
                                    draw::sector(window, c, (r - 2.5, r), (0.0, TAU), color);
                                }))
                            }),
                    )
                },
            ))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(diameter * 0.2))
                    .font_weight(FontWeight::BOLD)
                    .child(format!("{:.0}%", self.value * 100.0)),
            )
    }
}
