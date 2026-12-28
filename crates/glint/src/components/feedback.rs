//! Telling the user what is going on: messages, progress, loading and empty states.

use std::f32::consts::{PI, TAU};
use std::rc::Rc;

use gpui::{AnimationExt as _, Div};

use crate::components::button::Size;
use crate::components::charts::draw::{self, canvas_of, dims, pt};
use crate::components::layout::{appear, arrive, arrived, pop_icon};
use crate::prelude::*;
use crate::presence::presence;
use crate::reveal::{Entrance, Motion, defaults, on_view};
use crate::state::sub_id;

fn tone_icon(tone: Tone) -> &'static str {
    match tone {
        Tone::Success => "circle-check",
        Tone::Warning => "triangle-alert",
        Tone::Danger => "octagon-alert",
        Tone::Neutral | Tone::Accent | Tone::Info => "info",
    }
}

type Grown = Rc<dyn Fn(Div, f32) -> Div>;

/// Draw `value` into `base`: from zero when first scrolled into view, then springing to each
/// new value. `draw` is given the share to show.
fn grow(
    id: &ElementId,
    motion: Option<Motion>,
    value: f32,
    base: Div,
    draw: Grown,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let how = motion.unwrap_or_else(|| defaults(cx));
    let view = on_view(id, window, cx);
    let shown = view.shown;
    let spring_id = sub_id(id, "value");
    base.relative()
        .child(view.probe())
        .child(
            div()
                .size_full()
                .with_animation(view.key.clone(), how.animation(1), move |d, t| {
                    let p = arrived(how, shown, t, 0, 1);
                    let draw = draw.clone();
                    d.child(div().size_full().with_spring(
                        spring_id.clone(),
                        motion::spring(motion::GENTLE, value),
                        move |d, v| draw(d, v * p),
                    ))
                }),
        )
}

// ---------------------------------------------------------------------------
// Alert and callout
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AlertVariant {
    /// A tinted fill and border.
    #[default]
    Soft,
    /// Filled with the tone.
    Solid,
    /// A border only.
    Outline,
    /// A coloured spine on a plain surface.
    Accent,
}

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
    variant: AlertVariant,
    radius: Option<f32>,
    compact: bool,
    motion: Option<Motion>,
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
            variant: AlertVariant::Soft,
            radius: None,
            compact: false,
            motion: None,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Less space inside.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let icon = self.icon.unwrap_or_else(|| tone_icon(self.tone).into());
        let close_id = sub_id(&self.id, "close");
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let solid = self.variant == AlertVariant::Solid;
        let (ink, mark) = if solid {
            (t.accent_fg, t.accent_fg)
        } else {
            (t.fg, color)
        };
        let muted = if solid {
            t.accent_fg.opacity(0.85)
        } else {
            t.fg_muted
        };
        let body = div()
            .relative()
            .flex()
            .w_full()
            .items_start()
            .gap(px(10.0))
            .p(px(if self.compact { 8.0 } else { 12.0 }))
            .rounded(px(self.radius.unwrap_or(t.radius)))
            .border_1()
            .text_color(ink)
            .map(|d| match self.variant {
                AlertVariant::Soft => d.border_color(color.opacity(0.35)).bg(t.soft(self.tone)),
                AlertVariant::Solid => d.border_color(color).bg(color),
                AlertVariant::Outline => d.border_color(color.opacity(0.7)),
                AlertVariant::Accent => d.border_color(t.border).border_l(px(4.0)).bg(t.surface),
            })
            .child(view.probe())
            .child(pop_icon(&view, how, "icon", icon, 17.0, mark))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(self.title))
                    .when_some(self.description, |d, text| {
                        d.child(div().text_color(muted).child(text))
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
                        .child(Icon::new("x").size(14.0).color(muted))
                        .on_click(move |_, window, cx| close(window, cx)),
                )
            });
        arrive(&view, how, "in", 0, 1, body)
    }
}

/// A quieter note set into running text, with a coloured spine.
#[derive(IntoElement)]
pub struct Callout {
    tone: Tone,
    title: Option<SharedString>,
    icon: Option<SharedString>,
    arrival: Option<(ElementId, Option<Motion>)>,
    children: Vec<AnyElement>,
}

impl Callout {
    pub fn new(tone: Tone) -> Self {
        Callout {
            tone,
            title: None,
            icon: None,
            arrival: None,
            children: Vec::new(),
        }
    }

    /// Play an entrance, following the app-wide motion. Callouts have none without an id.
    pub fn animated(mut self, id: impl Into<ElementId>) -> Self {
        self.arrival = Some((id.into(), None));
        self
    }

    /// Play this entrance.
    pub fn motion(mut self, id: impl Into<ElementId>, motion: Motion) -> Self {
        self.arrival = Some((id.into(), Some(motion)));
        self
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
        let note = div()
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
            );
        match self.arrival {
            Some((id, motion)) => appear(id, motion, 0, 1).child(note).into_any_element(),
            None => note.into_any_element(),
        }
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
    radius: Option<f32>,
    thickness: Option<f32>,
    motion: Option<Motion>,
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
            radius: None,
            thickness: None,
            motion: None,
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

    /// Corner radius; a pill without one.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// An exact height, over the one `size` gives.
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = Some(thickness);
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let height = self.thickness.unwrap_or(match self.size {
            Size::Sm => 4.0,
            Size::Md => 8.0,
            Size::Lg => 14.0,
        });
        let radius = self.radius.unwrap_or(height / 2.0).min(height / 2.0);
        let track = div()
            .relative()
            .w_full()
            .h(px(height))
            .rounded(px(radius))
            .bg(t.surface_raised);
        let striped = self.striped;
        let track = if self.indeterminate {
            track.child(
                div()
                    .absolute()
                    .top_0()
                    .h_full()
                    .rounded(px(radius))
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
            let fill: Grown = Rc::new(move |d, v| {
                let d = d.w(relative(v.clamp(0.0, 1.0))).rounded(px(radius)).bg(color);
                if striped {
                    d.child(div().size_full().with_animation(
                        stripe_id.clone(),
                        motion::looping(700),
                        |d, p| d.child(stripes(p)),
                    ))
                } else {
                    d
                }
            });
            grow(&self.id, self.motion, self.value, track, fill, window, cx)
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
    track: bool,
    motion: Option<Motion>,
    indeterminate: bool,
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
            track: true,
            motion: None,
            indeterminate: false,
        }
    }

    /// Work of unknown length: a piece of the ring goes round, and no percentage is shown.
    pub fn indeterminate(mut self) -> Self {
        self.indeterminate = true;
        self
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

    /// Show the unfilled part of the ring.
    pub fn track(mut self, track: bool) -> Self {
        self.track = track;
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }
}

impl RenderOnce for RingProgress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let track = self.track.then_some(t.surface_raised);
        let (diameter, thickness, label) = (self.diameter, self.thickness, self.label);
        if self.indeterminate {
            let still = cx.reduce_motion();
            return div()
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(diameter))
                .child(
                    div().absolute().top_0().left_0().size_full().with_animation(
                        sub_id(&self.id, "turn"),
                        motion::looping(1100),
                        move |d, clock| {
                            let from = if still { 0.0 } else { clock * TAU };
                            d.child(canvas_of(move |b, window, _| {
                                let c = b.center();
                                let r = (diameter - thickness) / 2.0;
                                let half = thickness / 2.0;
                                if let Some(track) = track {
                                    draw::sector(window, c, (r - half, r + half), (0.0, TAU), track);
                                }
                                let span = (from, from + TAU * 0.28);
                                draw::round_arc(window, c, r, thickness, span, color);
                            }))
                        },
                    ),
                )
                .when_some(label, |d, label| {
                    d.child(div().text_size(px(11.0)).text_color(t.fg_muted).child(label))
                })
                .into_any_element();
        }
        let ring: Grown = Rc::new(move |d, v| {
            d.relative()
                .child(canvas_of(move |b, window, _| {
                    let c = b.center();
                    let r = (diameter - thickness) / 2.0;
                    let half = thickness / 2.0;
                    if let Some(track) = track {
                        draw::sector(window, c, (r - half, r + half), (0.0, TAU), track);
                    }
                    draw::round_arc(
                        window,
                        c,
                        r,
                        thickness,
                        (0.0, v.clamp(0.0, 1.0) * TAU * 0.999),
                        color,
                    );
                }))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(arc_caption(v.clamp(0.0, 1.0), label.clone(), diameter, &t)),
                )
        });
        let base = div().flex_none().size(px(diameter));
        grow(&self.id, self.motion, self.value, base, ring, window, cx).into_any_element()
    }
}

/// Half a ring, for dashboards.
#[derive(IntoElement)]
pub struct SemiCircleProgress {
    id: ElementId,
    value: f32,
    tone: Tone,
    width: f32,
    thickness: Option<f32>,
    label: Option<SharedString>,
    motion: Option<Motion>,
}

impl SemiCircleProgress {
    pub fn new(id: impl Into<ElementId>) -> Self {
        SemiCircleProgress {
            id: id.into(),
            value: 0.0,
            tone: Tone::Accent,
            width: 160.0,
            thickness: None,
            label: None,
            motion: None,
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

    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = Some(thickness);
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }
}

impl RenderOnce for SemiCircleProgress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let track = t.surface_raised;
        let (width, label) = (self.width, self.label);
        let thickness = self.thickness.unwrap_or(width * 0.09);
        let height = width / 2.0 + thickness / 2.0;
        let arc: Grown = Rc::new(move |d, v| {
            d.relative()
                .child(canvas_of(move |b, window, _| {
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
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .flex()
                        .justify_center()
                        .child(arc_caption(v.clamp(0.0, 1.0), label.clone(), width, &t)),
                )
        });
        let base = div().flex_none().w(px(width)).h(px(height));
        grow(&self.id, self.motion, self.value, base, arc, window, cx)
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
    height: f32,
    gap: f32,
    radius: f32,
    tone: Option<Tone>,
    motion: Option<Motion>,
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
            height: 16.0,
            gap: 3.0,
            radius: 2.0,
            tone: None,
            motion: None,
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

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Space between segments.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// One colour for every segment, instead of the thresholds.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }
}

impl RenderOnce for Meter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (segments, warn, danger) = (self.segments, self.warn, self.danger);
        let single = self.tone.map(|tone| t.tone(tone));
        let (good, mid, bad, off) = (
            single.unwrap_or(t.success),
            single.unwrap_or(t.warning),
            single.unwrap_or(t.danger),
            t.surface_raised,
        );
        let (height, gap, radius) = (self.height, self.gap, self.radius);
        let cells: Grown = Rc::new(move |d, v| {
            d.flex().gap(px(gap)).children((0..segments).map(|i| {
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
                    .h(px(height))
                    .rounded(px(radius))
                    .bg(if at <= v { lit } else { off })
            }))
        });
        let bar = grow(
            &self.id,
            self.motion,
            self.value,
            div().w_full(),
            cells,
            window,
            cx,
        );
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
            .child(bar)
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
    bordered: bool,
    size: Size,
    tone: Tone,
    motion: Option<Motion>,
}

impl EmptyState {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        EmptyState {
            id: id.into(),
            icon: "inbox".into(),
            title: title.into(),
            description: None,
            action: None,
            bordered: true,
            size: Size::Md,
            tone: Tone::Neutral,
            motion: None,
        }
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The colour of the icon and its disc.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let (pad, disc, glyph) = match self.size {
            Size::Sm => (16.0, 40.0, 19.0),
            Size::Md => (28.0, 52.0, 24.0),
            Size::Lg => (44.0, 72.0, 34.0),
        };
        let back = if self.tone == Tone::Neutral {
            t.surface_raised
        } else {
            t.soft(self.tone)
        };
        let mark = pop_icon(&view, how, "icon", self.icon, glyph, t.tone(self.tone));
        let mut parts: Vec<AnyElement> = vec![
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(disc))
                .rounded_full()
                .bg(back)
                .child(mark)
                .into_any_element(),
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(self.title)
                .into_any_element(),
        ];
        if let Some(text) = self.description {
            parts.push(div().text_color(t.fg_muted).child(text).into_any_element());
        }
        if let Some(action) = self.action {
            parts.push(div().pt(px(6.0)).child(action).into_any_element());
        }
        let count = parts.len();
        div()
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .p(px(pad))
            .w_full()
            .rounded(px(t.radius))
            .when(self.bordered, |d| {
                d.border_1().border_dashed().border_color(t.border_strong)
            })
            .child(view.probe())
            .children(parts.into_iter().enumerate().map(|(ix, part)| {
                let wrap = div().relative().flex().flex_col().items_center().child(part);
                arrive(&view, how, format!("part-{ix}"), ix, count, wrap)
            }))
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
    diameter: f32,
    motion: Option<Motion>,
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
            diameter: 72.0,
            motion: None,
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

    /// The size of the mark.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    /// How the words arrive; the mark takes its speed from the duration too.
    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let shown = view.shown;
        let still = how.entrance == Entrance::None;
        let diameter = self.diameter;
        let tone = self.tone;
        let color = t.tone(tone);
        let soft = t.soft(tone);
        let mark = div().flex_none().size(px(diameter)).with_animation(
            sub_id(&view.key, "mark"),
            motion::linear(how.duration_ms.max(1) * 3 / 2),
            move |d, p| {
                let p = if still {
                    1.0
                } else if shown {
                    p
                } else {
                    0.0
                };
                d.child(canvas_of(move |b, window, _| {
                    let k = diameter / 72.0;
                    let c = b.center();
                    let ring = motion::ease_out_cubic(p / 0.55);
                    let pen = motion::ease_out_cubic((p - 0.4) / 0.6);
                    draw::disc(
                        window,
                        c,
                        34.0 * k * motion::ease_out_back((p / 0.5).min(1.0)),
                        soft,
                    );
                    draw::round_arc(window, c, 33.0 * k, 3.0 * k, (0.0, ring * TAU * 0.999), color);
                    let at = |x: f32, y: f32| point(c.x + px(x * k), c.y + px(y * k));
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
                    draw_strokes(window, &strokes, pen, 4.5 * k, color);
                }))
            },
        );
        let mut parts: Vec<AnyElement> = vec![
            div()
                .text_size(px(18.0))
                .font_weight(FontWeight::BOLD)
                .child(self.title)
                .into_any_element(),
        ];
        if let Some(text) = self.description {
            parts.push(div().text_color(t.fg_muted).child(text).into_any_element());
        }
        if let Some(action) = self.action {
            parts.push(div().pt(px(6.0)).child(action).into_any_element());
        }
        // The words follow once the mark is mostly drawn.
        let words = how.delay(how.delay_ms + how.duration_ms / 2).stagger(90);
        let count = parts.len();
        div()
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.0))
            .p(px(20.0))
            .child(view.probe())
            .child(mark)
            .children(parts.into_iter().enumerate().map(|(ix, part)| {
                let wrap = div().relative().flex().flex_col().items_center().child(part);
                arrive(&view, words, format!("part-{ix}"), ix, count, wrap)
            }))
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
    motion: Option<Motion>,
}

impl MultiStepLoader {
    pub fn new<T: Into<SharedString>>(id: impl Into<ElementId>, steps: impl IntoIterator<Item = T>) -> Self {
        MultiStepLoader {
            id: id.into(),
            steps: steps.into_iter().map(Into::into).collect(),
            current: 0,
            motion: None,
        }
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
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
        let arrival = appear(sub_id(&self.id, "appear"), self.motion, 0, 1);
        let window_of_steps = div()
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
            ));
        arrival.child(window_of_steps)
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
    motion: Option<Motion>,
}

impl LiquidGauge {
    pub fn new(id: impl Into<ElementId>) -> Self {
        LiquidGauge {
            id: id.into(),
            value: 0.0,
            tone: Tone::Info,
            diameter: 120.0,
            motion: None,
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

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let back = t.surface_raised;
        let diameter = self.diameter;
        let wave_id = sub_id(&self.id, "wave");
        let vessel: Grown = Rc::new(move |d, level| {
            let level = level.clamp(0.0, 1.0);
            d.relative()
                .child(div().size_full().with_animation(
                    wave_id.clone(),
                    motion::looping(2200),
                    move |d, p| {
                        d.child(canvas_of(move |b, window, _| {
                            let c = b.center();
                            let r = diameter / 2.0;
                            draw::disc(window, c, r, back);
                            wave(window, c, r - 5.0, level, p * 2.0 + 0.8, color.opacity(0.45));
                            wave(window, c, r - 5.0, level, -p * 2.0, color.opacity(0.85));
                            draw::sector(window, c, (r - 2.5, r), (0.0, TAU), color);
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
                        .text_size(px(diameter * 0.2))
                        .font_weight(FontWeight::BOLD)
                        .child(format!("{:.0}%", level * 100.0)),
                )
        });
        let base = div().flex_none().size(px(diameter));
        grow(&self.id, self.motion, self.value, base, vessel, window, cx)
    }
}
