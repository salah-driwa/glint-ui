//! Charts that draw themselves in and answer to the pointer.
//!
//! Every chart takes an id, its data and a few builders. The entrance is chosen with
//! `.motion(Motion)` and plays when the chart scrolls into view (change the id to play it
//! again). New data glides from the old values.
//!
//! What each entrance does: `Grow` builds the chart shape by shape, `Rise`, `Drop` and the
//! slides build it while it moves into place, `Wipe` uncovers it from the left, `Fade` fades
//! the parts in one after another and `None` shows it at once.

use std::f32::consts::{PI, TAU};
use std::rc::Rc;
use std::time::Duration;
use web_time::Instant;

use gpui::{
    Animation, AnimationExt as _, Background, ContentMask, Div, MouseMoveEvent, PathBuilder, Stateful,
    TextAlign, TextRun, fill,
};

use gpui_kit::component::{chart::SankeyChart, plot::shape::SankeyLink};

use crate::overlay::{TriggerBounds, probe, trigger_bounds};
use crate::prelude::*;
use crate::reveal::{Easing, Entrance, Motion, OnView, defaults, on_view};
use crate::state::{keyed, sub_id, update};

/// Drawing helpers shared with the feedback and date components.
pub(crate) mod draw {
    use super::*;

    /// A full-size canvas that only paints.
    pub fn canvas_of(f: impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) + 'static) -> impl IntoElement {
        canvas(|_, _, _| (), move |b, _, window, cx| f(b, window, cx)).size_full()
    }

    /// A point `(x, y)` pixels from the top left of `b`.
    pub fn pt(b: Bounds<Pixels>, x: f32, y: f32) -> Point<Pixels> {
        point(b.origin.x + px(x), b.origin.y + px(y))
    }

    pub fn dims(b: Bounds<Pixels>) -> (f32, f32) {
        (f32::from(b.size.width), f32::from(b.size.height))
    }

    pub fn rect(window: &mut Window, b: Bounds<Pixels>, radius: f32, color: impl Into<Background>) {
        window.paint_quad(fill(b, color).corner_radii(px(radius)));
    }

    pub fn disc(window: &mut Window, c: Point<Pixels>, r: f32, color: Hsla) {
        if r <= 0.0 {
            return;
        }
        let b = Bounds {
            origin: point(c.x - px(r), c.y - px(r)),
            size: size(px(r * 2.0), px(r * 2.0)),
        };
        rect(window, b, r, color);
    }

    pub fn line(window: &mut Window, points: &[Point<Pixels>], width: f32, color: Hsla) {
        if points.len() < 2 {
            return;
        }
        let mut path = PathBuilder::stroke(px(width));
        path.move_to(points[0]);
        for p in &points[1..] {
            path.line_to(*p);
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }

    pub fn polygon(window: &mut Window, points: &[Point<Pixels>], color: impl Into<Background>) {
        if points.len() < 3 {
            return;
        }
        let mut path = PathBuilder::fill();
        path.add_polygon(points, true);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }

    /// The point at `angle` radians, clockwise from 12 o'clock.
    pub fn polar(c: Point<Pixels>, r: f32, angle: f32) -> Point<Pixels> {
        point(c.x + px(r * angle.sin()), c.y - px(r * angle.cos()))
    }

    pub fn arc_points(c: Point<Pixels>, r: f32, from: f32, to: f32) -> Vec<Point<Pixels>> {
        let steps = (((to - from).abs() / TAU * 120.0).ceil() as usize).max(2);
        (0..=steps)
            .map(|i| polar(c, r, from + (to - from) * i as f32 / steps as f32))
            .collect()
    }

    /// A slice of a ring between two radii and two angles.
    pub fn sector(
        window: &mut Window,
        c: Point<Pixels>,
        (inner, outer): (f32, f32),
        (from, to): (f32, f32),
        color: Hsla,
    ) {
        if (to - from).abs() < 0.001 {
            return;
        }
        let mut points = arc_points(c, outer, from, to);
        if inner > 0.0 {
            points.extend(arc_points(c, inner, to, from));
        } else if (to - from).abs() < TAU - 0.001 {
            points.push(c);
        }
        polygon(window, &points, color);
    }

    /// An arc stroked `width` thick with round ends, centred on radius `r`.
    pub fn round_arc(
        window: &mut Window,
        c: Point<Pixels>,
        r: f32,
        width: f32,
        (from, to): (f32, f32),
        color: Hsla,
    ) {
        if to - from < 0.001 {
            return;
        }
        sector(window, c, (r - width / 2.0, r + width / 2.0), (from, to), color);
        if to - from < TAU - 0.001 {
            disc(window, polar(c, r, from), width / 2.0, color);
            disc(window, polar(c, r, to), width / 2.0, color);
        }
    }
}

use draw::*;

/// Short form for axis labels and tooltips: `12.5k`, `3.2M`.
pub fn fmt_num(v: f32) -> String {
    let a = v.abs();
    if a >= 1.0e6 {
        format!("{:.1}M", v / 1.0e6)
    } else if a >= 1.0e4 {
        format!("{:.1}k", v / 1.0e3)
    } else if (v - v.round()).abs() < 0.005 {
        format!("{}", v.round() as i64)
    } else {
        format!("{v:.1}")
    }
}

/// A round number at or above `v`, for the top of an axis.
fn nice_ceil(v: f32) -> f32 {
    if v <= 0.0 {
        return 0.0;
    }
    let mag = 10f32.powf(v.log10().floor());
    let n = v / mag;
    let step = [1.0, 2.0, 2.5, 4.0, 5.0, 8.0, 10.0]
        .into_iter()
        .find(|s| n <= *s + 0.0001)
        .unwrap_or(10.0);
    step * mag
}

/// The axis range for values that should include zero.
fn zero_range(values: impl Iterator<Item = f32>) -> (f32, f32) {
    let (mut lo, mut hi) = (0.0f32, 0.0f32);
    for v in values {
        lo = lo.min(v);
        hi = hi.max(v);
    }
    let lo = -nice_ceil(-lo);
    let hi = nice_ceil(hi);
    if hi - lo <= 0.0 { (0.0, 1.0) } else { (lo, hi) }
}

/// The axis range that hugs the data, with a little room.
fn tight_range(values: impl Iterator<Item = f32>) -> (f32, f32) {
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for v in values {
        lo = lo.min(v);
        hi = hi.max(v);
    }
    if lo > hi {
        return (0.0, 1.0);
    }
    let pad = ((hi - lo) * 0.08).max(0.5);
    (lo - pad, hi + pad)
}

// ---------------------------------------------------------------------------
// Shared pieces
// ---------------------------------------------------------------------------

/// How a line travels between its points.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Curve {
    #[default]
    Smooth,
    Linear,
    Step,
}

impl Curve {
    pub const ALL: [Curve; 3] = [Curve::Smooth, Curve::Linear, Curve::Step];

    pub fn name(self) -> &'static str {
        match self {
            Curve::Smooth => "Smooth",
            Curve::Linear => "Linear",
            Curve::Step => "Step",
        }
    }
}

/// Plain builder methods, one per field.
macro_rules! setters {
    ($chart:ty { $($(#[$doc:meta])* $name:ident: $kind:ty),* $(,)? }) => {
        impl $chart {
            $($(#[$doc])* pub fn $name(mut self, $name: $kind) -> Self {
                self.$name = $name;
                self
            })*

            /// The entrance played when the chart scrolls into view.
            pub fn motion(mut self, motion: Motion) -> Self {
                self.motion = Some(motion);
                self
            }

            /// Replace the theme's series colours; wraps around.
            pub fn colors(mut self, colors: impl IntoIterator<Item = Hsla>) -> Self {
                self.colors = colors.into_iter().collect();
                self
            }
        }
    };
}

fn palette(colors: &[Hsla], ix: usize, t: &Theme) -> Hsla {
    if colors.is_empty() {
        t.series(ix)
    } else {
        colors[ix % colors.len()]
    }
}

/// The entrance of one chart: `count` parts, then `tail` milliseconds for late details.
#[derive(Clone, Copy)]
struct Timing {
    how: Motion,
    count: usize,
    tail: f32,
}

/// Where an entrance is right now.
#[derive(Clone, Copy)]
struct Beat {
    timing: Timing,
    now: f32,
}

impl Timing {
    fn new(mut how: Motion, count: usize) -> Self {
        let count = count.max(1);
        // Many parts share the wait, so long charts do not take seconds.
        if count > 1 {
            how.stagger_ms = how.stagger_ms.min(900 / (count as u64 - 1).max(1));
        }
        Timing {
            how,
            count,
            tail: 0.0,
        }
    }

    fn tail(mut self, ms: f32) -> Self {
        self.tail = ms;
        self
    }

    /// Milliseconds from the start until the last part has landed.
    fn parts_ms(&self) -> f32 {
        (self.how.delay_ms + self.how.duration_ms + self.how.stagger_ms * (self.count as u64 - 1)) as f32
    }

    fn total_ms(&self) -> f32 {
        (self.parts_ms() + self.tail).max(1.0)
    }

    fn animation(&self) -> Animation {
        Animation::new(Duration::from_millis(self.total_ms() as u64))
    }

    /// The beat when the clock reads `t`; before the chart is seen nothing has happened.
    fn beat(self, t: f32, shown: bool) -> Beat {
        let now = if self.how.entrance == Entrance::None {
            f32::MAX
        } else if shown {
            t * self.total_ms()
        } else {
            0.0
        };
        Beat { timing: self, now }
    }
}

impl Beat {
    fn entrance(&self) -> Entrance {
        self.timing.how.entrance
    }

    /// Linear 0 to 1 over `len` milliseconds from `start`.
    fn raw(&self, start: f32, len: f32) -> f32 {
        ((self.now - start) / len.max(1.0)).clamp(0.0, 1.0)
    }

    fn start(&self, ix: usize) -> f32 {
        let how = self.timing.how;
        (how.delay_ms + how.stagger_ms * ix as u64) as f32
    }

    /// Eased progress of part `ix`; may pass 1 with a springy easing.
    fn item(&self, ix: usize) -> f32 {
        let how = self.timing.how;
        how.easing.apply(self.raw(self.start(ix), how.duration_ms as f32))
    }

    /// How much of its size part `ix` has; full for entrances that do not reshape.
    fn grow(&self, ix: usize) -> f32 {
        match self.entrance() {
            Entrance::Fade | Entrance::Wipe => 1.0,
            _ => self.item(ix),
        }
    }

    /// Opacity of part `ix`.
    fn alpha(&self, ix: usize) -> f32 {
        match self.entrance() {
            Entrance::Fade => self.item(ix).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }

    /// A small detail popping in at `start` milliseconds, with a little overshoot.
    fn pop(&self, start: f32) -> f32 {
        motion::ease_out_back(self.raw(start, 280.0))
    }

    /// Move the whole drawing for the entrances that travel.
    fn frame<E: Styled>(&self, el: E) -> E {
        match self.entrance() {
            Entrance::Rise | Entrance::Drop | Entrance::SlideLeft | Entrance::SlideRight => {
                self.timing.how.style(el, self.item(0))
            }
            _ => el,
        }
    }

    /// Run `paint`, uncovered from the left when the entrance is a wipe.
    fn wiped(&self, b: Bounds<Pixels>, window: &mut Window, paint: impl FnOnce(&mut Window)) {
        if self.entrance() != Entrance::Wipe {
            paint(window);
            return;
        }
        let delay = self.timing.how.delay_ms as f32;
        let share = self
            .timing
            .how
            .easing
            .apply(self.raw(delay, self.timing.parts_ms() - delay));
        let mut mask = b.dilate(px(40.0));
        mask.size.width *= share;
        window.with_content_mask(Some(ContentMask { bounds: mask }), paint);
    }
}

type Paint = Rc<dyn Fn(&Beat, Bounds<Pixels>, &mut Window, &mut App)>;

/// A full-size canvas repainted through the entrance.
fn stage(
    view: &OnView,
    timing: Timing,
    paint: impl Fn(&Beat, Bounds<Pixels>, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let shown = view.shown;
    let paint: Paint = Rc::new(paint);
    div()
        .relative()
        .size_full()
        .with_animation(view.key.clone(), timing.animation(), move |d, t| {
            let beat = timing.beat(t, shown);
            let paint = paint.clone();
            beat.frame(d).child(canvas_of(move |b, window, cx| {
                beat.wiped(b, window, |window| paint(&beat, b, window, cx));
            }))
        })
}

struct Tween {
    from: Vec<f32>,
    to: Vec<f32>,
    at: Option<Instant>,
}

/// The numbers to show this frame: they glide from the old ones whenever `target` changes.
fn tween(
    id: ElementId,
    target: Vec<f32>,
    ms: u64,
    easing: Easing,
    window: &mut Window,
    cx: &mut App,
) -> Vec<f32> {
    let state = keyed(id, window, cx, || Tween {
        from: target.clone(),
        to: target.clone(),
        at: None,
    });
    let (current, running, changed) = {
        let s = state.read(cx);
        let t =
            s.at.map_or(1.0, |at| at.elapsed().as_secs_f32() * 1000.0 / ms.max(1) as f32);
        let current: Vec<f32> = if t >= 1.0 {
            s.to.clone()
        } else {
            let v = easing.apply(t);
            s.from
                .iter()
                .zip(&s.to)
                .map(|(a, b)| motion::lerp(*a, *b, v))
                .collect()
        };
        (current, t < 1.0, s.to != target)
    };
    if !changed {
        if running {
            window.request_animation_frame();
        }
        return current;
    }
    let from: Vec<f32> = target
        .iter()
        .enumerate()
        .map(|(i, v)| current.get(i).copied().unwrap_or(*v))
        .collect();
    let shown = from.clone();
    state.update(cx, |s, _| {
        s.from = from;
        s.to = target;
        s.at = Some(Instant::now());
    });
    window.request_animation_frame();
    shown
}

/// Opacity of each of `n` parts while part `active` is emphasised.
fn emphasis(id: &ElementId, n: usize, active: Option<usize>, window: &mut Window, cx: &mut App) -> Vec<f32> {
    let target = (0..n)
        .map(|i| match active {
            Some(a) if a != i => 0.25,
            _ => 1.0,
        })
        .collect();
    tween(sub_id(id, "emphasis"), target, 200, Easing::Smooth, window, cx)
}

/// Text painted on a canvas; `align` is the share of its width left of `at`.
fn label_at(
    window: &mut Window,
    cx: &mut App,
    text: String,
    at: Point<Pixels>,
    size: f32,
    align: f32,
    color: Hsla,
) {
    if text.is_empty() || color.a <= 0.01 {
        return;
    }
    let run = TextRun {
        len: text.len(),
        font: window.text_style().font(),
        color,
        ..Default::default()
    };
    let line = window
        .text_system()
        .shape_line(text.into(), px(size), &[run], None);
    let origin = point(at.x - line.width * align, at.y - px(size * 0.65));
    line.paint(origin, px(size * 1.3), TextAlign::Left, None, window, cx)
        .ok();
}

/// Turns a value into what axes, tooltips and value labels show.
type Format = Rc<dyn Fn(f32) -> String>;
type TipDraw = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

fn say(format: &Option<Format>, v: f32) -> String {
    format.as_ref().map_or_else(|| fmt_num(v), |f| f(v))
}

/// A horizontal line across a chart, at a target or an average.
#[derive(Clone)]
struct Reference {
    value: f32,
    label: SharedString,
}

/// A level or upright line of `width` by `height`, broken into dashes when `dashed`.
fn rule(window: &mut Window, b: Bounds<Pixels>, x: f32, y: f32, width: f32, height: f32, dashed: bool, color: Hsla) {
    let upright = height > width;
    let length = if upright { height } else { width };
    let (dash, skip) = if dashed { (4.0, 4.0) } else { (length, 0.0) };
    let mut at = 0.0;
    while at < length && dash > 0.0 {
        let run = dash.min(length - at);
        let (dx, dy, w, h) = if upright {
            (0.0, at, width, run)
        } else {
            (at, 0.0, run, height)
        };
        let piece = Bounds {
            origin: pt(b, x + dx, y + dy),
            size: size(px(w), px(h)),
        };
        rect(window, piece, 0.0, color);
        at += dash + skip;
    }
}

/// `fn` items every chart with a value axis has.
macro_rules! axis_setters {
    ($chart:ty) => {
        impl $chart {
            /// How values read on the axis, in the tooltip and above the marks:
            /// `.format(|v| format!("{v:.0} ms"))`.
            pub fn format(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
                self.format = Some(Rc::new(f));
                self
            }

            /// Fix the value axis instead of fitting it to the data.
            pub fn y_domain(mut self, lo: f32, hi: f32) -> Self {
                self.domain = Some((lo.min(hi), lo.max(hi)));
                self
            }

            /// How many steps the value axis is cut into (4 by default).
            pub fn ticks(mut self, ticks: usize) -> Self {
                self.ticks = ticks.max(1);
                self
            }

            /// Room for the value labels; widen it for long formatted values.
            pub fn axis_width(mut self, width: f32) -> Self {
                self.axis_width = width;
                self
            }

            /// Dash the grid lines.
            pub fn dashed_grid(mut self) -> Self {
                self.dashed = true;
                self
            }

            /// A dashed line at `value` with a name, such as a target. May be given more than once.
            pub fn reference_line(mut self, value: f32, label: impl Into<SharedString>) -> Self {
                self.references.push(Reference {
                    value,
                    label: label.into(),
                });
                self
            }

            /// A dashed line at the mean of every value, named `label`: `.average_line("avg")`.
            pub fn average_line(mut self, label: impl Into<SharedString>) -> Self {
                self.average = Some(label.into());
                self
            }

            /// Play the entrance again whenever `key` changes, for example when a tab switches
            /// the data: `.replay_on(tab.to_string())`.
            pub fn replay_on(mut self, key: impl Into<SharedString>) -> Self {
                self.replay = Some(key.into());
                self
            }

            /// Short for `.motion(Motion::new(Entrance::Fade))`: the parts fade in one after another.
            pub fn fade_in(mut self) -> Self {
                self.motion = Some(self.motion.unwrap_or_default().entrance(Entrance::Fade));
                self
            }

            /// Add the average line now that the data is known.
            fn put_average(&mut self) {
                let Some(label) = self.average.take() else { return };
                let all: Vec<f32> = self.series.iter().flat_map(|s| s.values.iter().copied()).collect();
                if all.is_empty() {
                    return;
                }
                let mean = all.iter().sum::<f32>() / all.len() as f32;
                self.references.push(Reference {
                    value: mean,
                    label: format!("{label} {}", say(&self.format, mean)).into(),
                });
            }

            /// Draw the tooltip of the column at this position yourself.
            pub fn tooltip_content<E: IntoElement>(
                mut self,
                f: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
            ) -> Self {
                self.tip = Some(Rc::new(move |i, window: &mut Window, cx: &mut App| {
                    f(i, window, cx).into_any_element()
                }));
                self
            }
        }
    };
}

/// The reference lines and their names.
fn references(window: &mut Window, cx: &mut App, b: Bounds<Pixels>, scale: Scale, lines: &[Reference], color: Hsla) {
    let (w, h) = dims(b);
    for line in lines {
        if line.value < scale.lo || line.value > scale.hi {
            continue;
        }
        let y = scale.y(line.value, h);
        rule(window, b, 0.0, y, w, 1.0, true, color);
        label_at(
            window,
            cx,
            line.label.to_string(),
            pt(b, w - 2.0, y - 8.0),
            10.0,
            1.0,
            color,
        );
    }
}

/// The box around a tooltip the app drew.
fn tip_frame(content: AnyElement, t: &Theme) -> Div {
    div()
        .px(px(10.0))
        .py(px(7.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(t.border_strong)
        .bg(t.surface_raised)
        .shadow(t.shadow_md())
        .text_size(px(11.0))
        .child(content)
}

/// Evenly spaced grid lines.
fn grid_of(window: &mut Window, b: Bounds<Pixels>, top: f32, color: Hsla, ticks: usize, dashed: bool) {
    let (w, h) = dims(b);
    for i in 0..=ticks {
        let y = top + (h - top - PAD) * i as f32 / ticks as f32;
        rule(window, b, 0.0, y, w, 1.0, dashed, color);
    }
}

fn y_axis_of(scale: Scale, height: f32, t: &Theme, ticks: usize, width: f32, format: &Option<Format>) -> Div {
    let mut axis = div()
        .relative()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .text_size(px(10.0))
        .text_color(t.fg_subtle);
    for i in 0..=ticks {
        let f = i as f32 / ticks as f32;
        axis = axis.child(
            div()
                .absolute()
                .right(px(6.0))
                .top(px(scale.top + (height - scale.top - PAD) * f - 7.0))
                .child(say(format, scale.hi - (scale.hi - scale.lo) * f)),
        );
    }
    axis
}

const GRID_LINES: usize = 4;
/// Room left above and below the plotted area.
const PAD: f32 = 8.0;

/// The vertical scale of a plot: the value range and the room above it.
#[derive(Clone, Copy)]
struct Scale {
    lo: f32,
    hi: f32,
    top: f32,
}

impl Scale {
    fn new((lo, hi): (f32, f32), labelled: bool) -> Self {
        Scale {
            lo,
            hi,
            top: if labelled { 20.0 } else { PAD },
        }
    }

    fn y(&self, v: f32, h: f32) -> f32 {
        let span = (self.hi - self.lo).max(0.0001);
        self.top + (h - self.top - PAD) * (1.0 - (v - self.lo) / span)
    }
}

fn grid(window: &mut Window, b: Bounds<Pixels>, top: f32, color: Hsla) {
    let (w, h) = dims(b);
    for i in 0..=GRID_LINES {
        let y = top + (h - top - PAD) * i as f32 / GRID_LINES as f32;
        rect(
            window,
            Bounds {
                origin: pt(b, 0.0, y),
                size: size(px(w), px(1.0)),
            },
            0.0,
            color,
        );
    }
}

fn y_axis(scale: Scale, height: f32, t: &Theme) -> Div {
    let mut axis = div()
        .relative()
        .flex_none()
        .w(px(36.0))
        .h(px(height))
        .text_size(px(10.0))
        .text_color(t.fg_subtle);
    for i in 0..=GRID_LINES {
        let f = i as f32 / GRID_LINES as f32;
        axis = axis.child(
            div()
                .absolute()
                .right(px(6.0))
                .top(px(scale.top + (height - scale.top - PAD) * f - 7.0))
                .child(fmt_num(scale.hi - (scale.hi - scale.lo) * f)),
        );
    }
    axis
}

fn x_axis(labels: &[SharedString], left: f32, t: &Theme) -> Div {
    let every = (labels.len() / 12).max(1);
    div()
        .flex()
        .pl(px(left))
        .text_size(px(10.0))
        .text_color(t.fg_subtle)
        .children(labels.iter().enumerate().map(|(i, l)| {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .justify_center()
                .whitespace_nowrap()
                .when(i % every == 0, |d| d.child(l.clone()))
        }))
}

fn tooltip_box(title: SharedString, rows: Vec<(Hsla, SharedString, SharedString)>, t: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(3.0))
        .px(px(10.0))
        .py(px(7.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(t.border_strong)
        .bg(t.surface_raised)
        .shadow(t.shadow_md())
        .text_size(px(11.0))
        .whitespace_nowrap()
        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
        .children(rows.into_iter().map(|(color, name, value)| {
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(div().size(px(7.0)).rounded_full().bg(color))
                .child(div().text_color(t.fg_muted).child(name))
                .child(div().flex_1())
                .child(div().font_weight(FontWeight::MEDIUM).child(value))
        }))
}

/// A tooltip that glides to `fraction` of the plot width, on whichever side has room.
fn gliding_tooltip(id: ElementId, fraction: f32, content: Div) -> impl IntoElement {
    let flip = fraction > 0.55;
    let fade = sub_id(&id, "fade");
    div()
        .absolute()
        .top(px(4.0))
        .left_0()
        .right_0()
        .child(div().relative().child(content).with_spring(
            id,
            motion::spring(motion::SNAPPY, fraction),
            move |d, v| {
                if flip {
                    d.flex().justify_end().mr(relative(1.0 - v)).pr(px(10.0))
                } else {
                    d.flex().ml(relative(v)).pl(px(10.0))
                }
            },
        ))
        .with_animation(fade, motion::once(180), |d, v| d.opacity(v))
}

/// The series key; pointing at an entry emphasises that series.
fn legend(id: &ElementId, items: Vec<(Hsla, SharedString)>, focus: &Entity<Option<usize>>, t: &Theme) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(px(12.0))
        .text_size(px(11.0))
        .text_color(t.fg_muted)
        .children(items.into_iter().enumerate().map(|(i, (color, name))| {
            let focus = focus.clone();
            div()
                .id(sub_id(id, format!("key-{i}")))
                .flex()
                .items_center()
                .gap(px(5.0))
                .cursor_pointer()
                .child(div().size(px(8.0)).rounded(px(2.0)).bg(color))
                .child(name)
                .on_hover(move |inside, _, cx| {
                    let next = inside.then_some(i);
                    if *inside || *focus.read(cx) == Some(i) {
                        update(&focus, cx, |f| *f = next);
                    }
                })
        }))
}

fn focus_state(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<Option<usize>> {
    keyed(sub_id(id, "focus"), window, cx, || None::<usize>)
}

fn hover_state<T: Default + 'static>(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<T> {
    keyed(sub_id(id, "hover"), window, cx, T::default)
}

/// The plot box: records its bounds and reports what the pointer `(x, y, width, height)` is on.
fn plot<T: Clone + PartialEq + Default + 'static>(
    id: &ElementId,
    store: &Entity<TriggerBounds>,
    hover: &Entity<T>,
    pick: impl Fn(f32, f32, f32, f32) -> T + 'static,
) -> Stateful<Div> {
    let (read, over, leave) = (store.clone(), hover.clone(), hover.clone());
    div()
        .id(sub_id(id, "plot"))
        .relative()
        .child(probe(store))
        .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
            let b = read.read(cx).0;
            let (w, h) = dims(b);
            let x = f32::from(event.position.x - b.origin.x);
            let y = f32::from(event.position.y - b.origin.y);
            let next = pick(x, y, w, h);
            if *over.read(cx) != next {
                update(&over, cx, |v| *v = next);
            }
        })
        .on_hover(move |inside, _, cx| {
            if !*inside {
                update(&leave, cx, |v| *v = T::default());
            }
        })
}

/// The equal column under `x`.
fn column_at(x: f32, w: f32, count: usize) -> Option<usize> {
    (count > 0 && w > 0.0).then(|| ((x / w * count as f32).floor().max(0.0) as usize).min(count - 1))
}

/// A named run of numbers.
#[derive(Clone)]
pub struct Series {
    pub name: SharedString,
    pub values: Vec<f32>,
    pub color: Option<Hsla>,
}

impl Series {
    pub fn new(name: impl Into<SharedString>, values: impl Into<Vec<f32>>) -> Self {
        Series {
            name: name.into(),
            values: values.into(),
            color: None,
        }
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

fn series_colors(series: &[Series], colors: &[Hsla], t: &Theme) -> Vec<Hsla> {
    series
        .iter()
        .enumerate()
        .map(|(i, s)| s.color.unwrap_or_else(|| palette(colors, i, t)))
        .collect()
}

/// Glide every series from its old values to its new ones.
fn glide(id: &ElementId, series: &mut [Series], how: Motion, window: &mut Window, cx: &mut App) {
    for (i, s) in series.iter_mut().enumerate() {
        s.values = tween(
            sub_id(id, format!("data-{i}")),
            std::mem::take(&mut s.values),
            how.duration_ms,
            how.easing,
            window,
            cx,
        );
    }
}

fn owned<T: Into<SharedString>>(items: impl IntoIterator<Item = T>) -> Vec<SharedString> {
    items.into_iter().map(Into::into).collect()
}

/// The column tooltip shared by the line and bar charts.
fn column_rows(
    data: &[Series],
    colors: &[Hsla],
    i: usize,
    format: &Option<Format>,
) -> Vec<(Hsla, SharedString, SharedString)> {
    data.iter()
        .enumerate()
        .filter_map(|(s, series)| {
            let v = series.values.get(i)?;
            Some((colors[s], series.name.clone(), say(format, *v).into()))
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Line and area
// ---------------------------------------------------------------------------

/// Lines over evenly spaced labels; `.area(true)` fills under them.
#[derive(IntoElement)]
pub struct LineChart {
    id: ElementId,
    labels: Vec<SharedString>,
    series: Vec<Series>,
    motion: Option<Motion>,
    colors: Vec<Hsla>,
    height: f32,
    area: bool,
    curve: Curve,
    stroke: f32,
    dots: bool,
    grid: bool,
    axis: bool,
    legend: bool,
    tooltip: bool,
    values: bool,
    fill_opacity: f32,
    format: Option<Format>,
    domain: Option<(f32, f32)>,
    ticks: usize,
    axis_width: f32,
    dashed: bool,
    references: Vec<Reference>,
    tip: Option<TipDraw>,
    average: Option<SharedString>,
    replay: Option<SharedString>,
}

axis_setters!(LineChart);

setters!(LineChart {
    height: f32,
    area: bool,
    curve: Curve,
    /// Line width in pixels.
    stroke: f32,
    dots: bool,
    grid: bool,
    /// Numbers up the side and labels underneath.
    axis: bool,
    legend: bool,
    tooltip: bool,
    /// Write each value above its point.
    values: bool,
    /// Strength of the area fill at the top, 0 to 1.
    fill_opacity: f32,
});

impl LineChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        LineChart {
            id: id.into(),
            labels: Vec::new(),
            series: Vec::new(),
            motion: None,
            colors: Vec::new(),
            height: 200.0,
            area: false,
            curve: Curve::Smooth,
            stroke: 2.0,
            dots: false,
            grid: true,
            axis: true,
            legend: true,
            tooltip: true,
            values: false,
            fill_opacity: 0.34,
            format: None,
            domain: None,
            ticks: GRID_LINES,
            axis_width: 36.0,
            dashed: false,
            references: Vec::new(),
            tip: None,
            average: None,
            replay: None,
        }
    }

    pub fn labels<T: Into<SharedString>>(mut self, labels: impl IntoIterator<Item = T>) -> Self {
        self.labels = owned(labels);
        self
    }

    pub fn series(mut self, series: Series) -> Self {
        self.series.push(series);
        self
    }

    /// Short for `curve(Curve::Smooth)` or `curve(Curve::Linear)`.
    pub fn smooth(mut self, smooth: bool) -> Self {
        self.curve = if smooth { Curve::Smooth } else { Curve::Linear };
        self
    }
}

/// A [`LineChart`] with the area filled.
pub struct AreaChart;

impl AreaChart {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(id: impl Into<ElementId>) -> LineChart {
        LineChart::new(id).area(true)
    }
}

/// Add the segments through `points` (after the first, where the pen already is).
fn trace(path: &mut PathBuilder, points: &[Point<Pixels>], curve: Curve) {
    for i in 1..points.len() {
        let (p1, p2) = (points[i - 1], points[i]);
        match curve {
            Curve::Linear => path.line_to(p2),
            Curve::Step => {
                let middle = (p1.x + p2.x) * 0.5;
                path.line_to(point(middle, p1.y));
                path.line_to(point(middle, p2.y));
                path.line_to(p2);
            }
            Curve::Smooth => {
                let p0 = points[i.saturating_sub(2)];
                let p3 = points[(i + 1).min(points.len() - 1)];
                let lo = p1.y.min(p2.y);
                let hi = p1.y.max(p2.y);
                let mut a = point(
                    p1.x + (p2.x - p0.x) * (1.0 / 6.0),
                    p1.y + (p2.y - p0.y) * (1.0 / 6.0),
                );
                let mut b = point(
                    p2.x - (p3.x - p1.x) * (1.0 / 6.0),
                    p2.y - (p3.y - p1.y) * (1.0 / 6.0),
                );
                // Keep the curve between its two points so it never overshoots the data.
                a.y = a.y.max(lo).min(hi);
                b.y = b.y.max(lo).min(hi);
                path.cubic_bezier_to(p2, a, b);
            }
        }
    }
}

fn stroke_curve(window: &mut Window, points: &[Point<Pixels>], curve: Curve, width: f32, color: Hsla) {
    if points.len() < 2 || width <= 0.0 {
        return;
    }
    let mut path = PathBuilder::stroke(px(width));
    path.move_to(points[0]);
    trace(&mut path, points, curve);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn fill_curve(
    window: &mut Window,
    points: &[Point<Pixels>],
    curve: Curve,
    base: Pixels,
    color: impl Into<Background>,
) {
    if points.len() < 2 {
        return;
    }
    let mut path = PathBuilder::fill();
    path.move_to(point(points[0].x, base));
    path.line_to(points[0]);
    trace(&mut path, points, curve);
    path.line_to(point(points[points.len() - 1].x, base));
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

impl RenderOnce for LineChart {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        self.put_average();
        let view = on_view(&self.id, window, cx).replayed(&self.replay);
        let hover: Entity<(Option<usize>, Option<usize>)> = hover_state(&self.id, window, cx);
        let focus = focus_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let count = self
            .series
            .iter()
            .map(|s| s.values.len())
            .max()
            .unwrap_or(0)
            .max(self.labels.len());
        let values = self
            .series
            .iter()
            .flat_map(|s| s.values.iter().copied())
            .chain(self.references.iter().map(|r| r.value));
        let range = self.domain.unwrap_or_else(|| {
            if self.area {
                zero_range(values)
            } else {
                tight_range(values)
            }
        });
        let range = tween(
            sub_id(&self.id, "range"),
            vec![range.0, range.1],
            how.duration_ms,
            how.easing,
            window,
            cx,
        );
        let scale = Scale::new((range[0], range[1]), self.values);
        glide(&self.id, &mut self.series, how, window, cx);

        let column = hover.read(cx).0.filter(|i| *i < count);
        let n = self.series.len();
        let active = focus.read(cx).or(hover.read(cx).1).filter(|i| *i < n);
        let strength = emphasis(&self.id, n, active, window, cx);

        // Points sit in the middle of equal columns, matching the x labels.
        let fx = move |i: usize| (i as f32 + 0.5) / count.max(1) as f32;
        let colors = series_colors(&self.series, &self.colors, &t);
        let data: Rc<Vec<Series>> = Rc::new(self.series);
        let (height, area, curve, stroke) = (self.height, self.area, self.curve, self.stroke);
        let (dots, show_grid, show_values, fill_top) = (self.dots, self.grid, self.values, self.fill_opacity);
        let (grid_color, surface, guide, ink) = (t.border, t.surface, t.border_strong, t.fg);
        let (format, ticks, dashed, fixed) = (self.format, self.ticks, self.dashed, self.domain.is_some());
        let (lines, muted) = (self.references, t.fg_muted);

        // Dots and values follow their line, one after another.
        let step = (500.0 / count.max(1) as f32).min(55.0);
        let timing = Timing::new(how, n);
        let timing = if dots || show_values {
            timing.tail(step * count as f32 + 280.0)
        } else {
            timing
        };

        let drawing = {
            let (data, colors) = (data.clone(), colors.clone());
            let format = format.clone();
            stage(&view, timing, move |beat, b, window, cx| {
                let (w, h) = dims(b);
                if show_grid {
                    grid_of(window, b, scale.top, grid_color, ticks, dashed);
                }
                if let Some(i) = column {
                    rect(
                        window,
                        Bounds {
                            origin: pt(b, fx(i) * w, scale.top),
                            size: size(px(1.0), px(h - scale.top - PAD)),
                        },
                        0.0,
                        guide,
                    );
                }
                let base = b.origin.y + px(scale.y(scale.lo.max(0.0), h));
                // The emphasised series is painted last, on top.
                let mut order: Vec<usize> = (0..data.len()).collect();
                order.sort_by_key(|s| Some(*s) == active);
                for s in order {
                    let alpha = beat.alpha(s) * strength[s];
                    let color = colors[s].opacity(alpha);
                    let rises = area && !matches!(beat.entrance(), Entrance::Fade | Entrance::Wipe);
                    let grown = if rises { beat.item(s) } else { 1.0 };
                    let points: Vec<_> = data[s]
                        .values
                        .iter()
                        .enumerate()
                        .map(|(i, v)| {
                            let y = b.origin.y + px(scale.y(*v, h));
                            point(b.origin.x + px(fx(i) * w), base + (y - base) * grown)
                        })
                        .collect();
                    // A line draws itself along.
                    let drawn = match beat.entrance() {
                        Entrance::Fade | Entrance::Wipe | Entrance::None => 1.0,
                        _ if area => 1.0,
                        _ => beat.item(s).clamp(0.0, 1.0),
                    };
                    let mut mask = b.dilate(px(8.0));
                    mask.size.width = px((w + 16.0) * drawn);
                    // Nothing is drawn past the ends of a fixed axis.
                    if fixed {
                        mask.origin.y = b.origin.y + px(scale.top - stroke);
                        mask.size.height = px((h - scale.top - PAD + 2.0 * stroke).max(0.0));
                    }
                    window.with_content_mask(Some(ContentMask { bounds: mask }), |window| {
                        if area {
                            fill_curve(
                                window,
                                &points,
                                curve,
                                base,
                                linear_gradient(
                                    180.0,
                                    linear_color_stop(colors[s].opacity(fill_top * alpha), 0.0),
                                    linear_color_stop(colors[s].opacity(0.02 * alpha), 1.0),
                                ),
                            );
                        }
                        let width = if Some(s) == active { stroke + 1.0 } else { stroke };
                        stroke_curve(window, &points, curve, width, color);
                    });
                    let line_done = beat.start(s) + how.duration_ms as f32 * 0.75;
                    for (i, p) in points.iter().enumerate() {
                        let pop = beat.pop(line_done + step * i as f32);
                        if data[s].values[i] < scale.lo || data[s].values[i] > scale.hi {
                            continue;
                        }
                        if dots {
                            let r = (stroke * 0.5 + 2.5) * pop;
                            disc(window, *p, r, color);
                            disc(window, *p, r - stroke.max(1.5), surface);
                        }
                        if show_values {
                            label_at(
                                window,
                                cx,
                                say(&format, data[s].values[i]),
                                point(p.x, p.y - px(11.0)),
                                10.0,
                                0.5,
                                ink.opacity(alpha * pop.clamp(0.0, 1.0)),
                            );
                        }
                    }
                }
                references(window, cx, b, scale, &lines, muted);
                if let Some(i) = column {
                    for (s, series) in data.iter().enumerate() {
                        if let Some(v) = series.values.get(i).filter(|v| (scale.lo..=scale.hi).contains(*v)) {
                            let p = pt(b, fx(i) * w, scale.y(*v, h));
                            let color = colors[s].opacity(strength[s]);
                            disc(window, p, 7.0, color.opacity(0.3 * strength[s]));
                            disc(window, p, 3.5, color);
                        }
                    }
                }
            })
        };

        let pick_data = data.clone();
        let area_box = plot(&self.id, &store, &hover, move |x, y, w, h| {
            let column = column_at(x, w, count);
            let series = column.and_then(|i| {
                pick_data
                    .iter()
                    .enumerate()
                    .filter_map(|(s, series)| Some((s, (scale.y(*series.values.get(i)?, h) - y).abs())))
                    .filter(|(_, d)| *d < 16.0)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(s, _)| s)
            });
            (column, series)
        })
        .flex_1()
        .h(px(height))
        .child(drawing)
        .when_some(column.filter(|_| self.tooltip), |d, i| {
            let title = self.labels.get(i).cloned().unwrap_or_default();
            let content = match &self.tip {
                Some(draw) => tip_frame(draw(i, window, cx), &t),
                None => tooltip_box(title, column_rows(&data, &colors, i, &format), &t),
            };
            d.child(gliding_tooltip(sub_id(&self.id, "tip"), fx(i), content))
        });

        div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(8.0))
            .child(view.probe())
            .child(
                div()
                    .flex()
                    .when(self.axis, |d| {
                        d.child(y_axis_of(scale, height, &t, ticks, self.axis_width, &format))
                    })
                    .child(area_box),
            )
            .when(self.axis, |d| d.child(x_axis(&self.labels, self.axis_width, &t)))
            .when(self.legend && n > 1, |d| {
                let items = data
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (colors[i], s.name.clone()))
                    .collect();
                d.child(legend(&self.id, items, &focus, &t))
            })
    }
}

// ---------------------------------------------------------------------------
// Bars
// ---------------------------------------------------------------------------

/// Columns per label: side by side, or `.stacked(true)`.
#[derive(IntoElement)]
pub struct BarChart {
    id: ElementId,
    labels: Vec<SharedString>,
    series: Vec<Series>,
    motion: Option<Motion>,
    colors: Vec<Hsla>,
    height: f32,
    stacked: bool,
    radius: f32,
    gap: f32,
    group_width: f32,
    grid: bool,
    axis: bool,
    legend: bool,
    tooltip: bool,
    values: bool,
    horizontal: bool,
    color_by: Option<ColorBy>,
    format: Option<Format>,
    domain: Option<(f32, f32)>,
    ticks: usize,
    axis_width: f32,
    dashed: bool,
    references: Vec<Reference>,
    tip: Option<TipDraw>,
    average: Option<SharedString>,
    replay: Option<SharedString>,
    fill: BarFill,
}

axis_setters!(BarChart);

type ColorBy = Rc<dyn Fn(usize, usize, f32) -> Option<Hsla>>;

/// How the bars of a [`BarChart`] are filled.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BarFill {
    #[default]
    Solid,
    /// The colour fades towards the foot of the bar.
    Gradient,
    /// Diagonal hatching.
    Hatched,
    /// Hatched, except the column under the pointer, which fills with a gradient.
    HatchedFocus,
}

fn bar_paint(color: Hsla, fill: BarFill, active: bool) -> Background {
    let gradient = || {
        linear_gradient(
            180.0,
            linear_color_stop(color, 0.0),
            linear_color_stop(color.opacity(color.a * 0.35), 1.0),
        )
    };
    match fill {
        BarFill::Solid => color.into(),
        BarFill::Gradient => gradient(),
        BarFill::Hatched => gpui::pattern_slash(color.opacity(color.a * 0.55), 1.4, 5.0),
        BarFill::HatchedFocus if active => gradient(),
        BarFill::HatchedFocus => gpui::pattern_slash(color.opacity(color.a * 0.55), 1.4, 5.0),
    }
}

/// A [`BarChart`] with its series piled up.
pub struct StackedBar;

impl StackedBar {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(id: impl Into<ElementId>) -> BarChart {
        BarChart::new(id).stacked(true)
    }
}

setters!(BarChart {
    height: f32,
    stacked: bool,
    /// Corner radius of the bars.
    radius: f32,
    /// Pixels between neighbouring bars, or between stacked pieces.
    gap: f32,
    /// Share of each column the bars fill, 0 to 1.
    group_width: f32,
    grid: bool,
    axis: bool,
    legend: bool,
    tooltip: bool,
    /// Write each value above its bar.
    values: bool,
    /// Solid, gradient or hatched bars.
    fill: BarFill,
});

impl BarChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        BarChart {
            id: id.into(),
            labels: Vec::new(),
            series: Vec::new(),
            motion: None,
            colors: Vec::new(),
            height: 200.0,
            stacked: false,
            radius: 4.0,
            gap: 2.0,
            group_width: 0.68,
            grid: true,
            axis: true,
            legend: true,
            tooltip: true,
            values: false,
            horizontal: false,
            color_by: None,
            format: None,
            domain: None,
            ticks: GRID_LINES,
            axis_width: 36.0,
            dashed: false,
            references: Vec::new(),
            tip: None,
            average: None,
            replay: None,
            fill: BarFill::Solid,
        }
    }

    /// The names under the columns.
    pub fn labels<T: Into<SharedString>>(mut self, labels: impl IntoIterator<Item = T>) -> Self {
        self.labels = owned(labels);
        self
    }

    /// Add a series: one bar in every column.
    pub fn series(mut self, series: Series) -> Self {
        self.series.push(series);
        self
    }

    /// Run the bars sideways, with the labels down the left. Good for long names; give
    /// [`BarChart::axis_width`] enough room for them (the default is 90 here).
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        if self.axis_width == 36.0 {
            self.axis_width = 90.0;
        }
        self
    }

    /// Colour single bars: called with the series, the column and the value; `None` keeps the
    /// series colour.
    pub fn color_by(mut self, f: impl Fn(usize, usize, f32) -> Option<Hsla> + 'static) -> Self {
        self.color_by = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for BarChart {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        self.put_average();
        let view = on_view(&self.id, window, cx).replayed(&self.replay);
        let hover: Entity<Option<usize>> = hover_state(&self.id, window, cx);
        let focus = focus_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let count = self
            .series
            .iter()
            .map(|s| s.values.len())
            .max()
            .unwrap_or(0)
            .max(self.labels.len());
        let stacked = self.stacked;
        let marks = self.references.iter().map(|r| r.value);
        let range = self.domain.unwrap_or_else(|| {
            if stacked {
                // Stacks only add up positive values.
                let sums = (0..count).map(|i| {
                    self.series
                        .iter()
                        .filter_map(|s| s.values.get(i))
                        .map(|v| v.max(0.0))
                        .sum()
                });
                zero_range(sums.chain(marks))
            } else {
                zero_range(self.series.iter().flat_map(|s| s.values.iter().copied()).chain(marks))
            }
        });
        let range = tween(
            sub_id(&self.id, "range"),
            vec![range.0, range.1],
            how.duration_ms,
            how.easing,
            window,
            cx,
        );
        let scale = Scale::new((range[0], range[1]), self.values);
        glide(&self.id, &mut self.series, how, window, cx);

        let hovered = hover.read(cx).filter(|i| *i < count);
        let n = self.series.len();
        let focused = focus.read(cx).filter(|i| *i < n);
        let by_series = emphasis(&self.id, n, focused, window, cx);
        let by_column = emphasis(&sub_id(&self.id, "columns"), count, hovered, window, cx);
        let colors = series_colors(&self.series, &self.colors, &t);
        let data: Rc<Vec<Series>> = Rc::new(self.series);
        let height = self.height;
        let (radius, gap, group_width) = (self.radius, self.gap, self.group_width);
        let (show_grid, show_values) = (self.grid, self.values);
        let (grid_color, shade, ink) = (t.border, t.fg.opacity(0.06), t.fg);
        let (format, ticks, dashed) = (self.format, self.ticks, self.dashed);
        let (lines, muted) = (self.references, t.fg_muted);
        let (color_by, sideways) = (self.color_by, self.horizontal);
        let fill_style = self.fill;

        let drawing = {
            let (data, colors) = (data.clone(), colors.clone());
            let format = format.clone();
            let lag = 70.0 * n.saturating_sub(1) as f32;
            stage(
                &view,
                Timing::new(how, count).tail(lag),
                move |beat, b, window, cx| {
                    let (w, h) = dims(b);
                    // Along the values, and the start of them: up from the bottom, or right.
                    let span = (scale.hi - scale.lo).max(0.0001);
                    let across = |v: f32| (v - scale.lo) / span * (w - PAD);
                    let base = 0f32.clamp(scale.lo, scale.hi);
                    if show_grid && sideways {
                        for i in 0..=ticks {
                            let x = (w - PAD) * i as f32 / ticks as f32;
                            rule(window, b, x, 0.0, 1.0, h, dashed, grid_color);
                        }
                    } else if show_grid {
                        grid_of(window, b, scale.top, grid_color, ticks, dashed);
                    }
                    // The room along the labels, shared by the columns (or rows).
                    let column = if sideways { h } else { w } / count.max(1) as f32;
                    if let Some(i) = hovered {
                        let (origin, extent) = if sideways {
                            (pt(b, 0.0, column * i as f32 + 1.0), size(px(w), px(column - 2.0)))
                        } else {
                            (
                                pt(b, column * i as f32 + 2.0, scale.top),
                                size(px(column - 4.0), px(h - scale.top - PAD)),
                            )
                        };
                        rect(window, Bounds { origin, size: extent }, 6.0, shade);
                    }
                    let group = column * group_width.clamp(0.05, 1.0);
                    let lanes = if stacked { 1 } else { data.len().max(1) };
                    let bar = ((group - gap * (lanes as f32 - 1.0)) / lanes as f32).max(1.0);
                    for i in 0..count {
                        // Neighbouring series start a beat apart inside their column.
                        let grown = |s: usize| {
                            if stacked {
                                beat.grow(i)
                            } else {
                                match beat.entrance() {
                                    Entrance::Fade | Entrance::Wipe | Entrance::None => 1.0,
                                    _ => how.easing.apply(
                                        beat.raw(beat.start(i) + 70.0 * s as f32, how.duration_ms as f32),
                                    ),
                                }
                            }
                        };
                        let left = column * i as f32 + (column - group) / 2.0;
                        let mut total = 0.0;
                        for (s, series) in data.iter().enumerate() {
                            let Some(&v) = series.values.get(i) else {
                                continue;
                            };
                            let grow = grown(s);
                            let (from, to, x) = if stacked {
                                let from = total;
                                total += v.max(0.0);
                                (from, total, left)
                            } else {
                                (0.0, v, left + (bar + gap) * s as f32)
                            };
                            // Grow out of the baseline, and stop at the ends of the axis.
                            let at = |v: f32| base + (v.clamp(scale.lo, scale.hi) - base) * grow;
                            let (low, high) = (at(from.min(to)), at(from.max(to)));
                            let alpha = beat.alpha(i) * by_series[s] * by_column[i].max(0.45);
                            let own = color_by.as_ref().and_then(|f| f(s, i, v));
                            let color = own.unwrap_or(colors[s]).opacity(alpha);
                            let cut = stacked && from > 0.0;
                            let (origin, extent, length, label, align) = if sideways {
                                let mut left_edge = across(low);
                                let right_edge = across(high);
                                if cut {
                                    left_edge += gap.min((right_edge - left_edge).max(0.0));
                                }
                                let length = (right_edge - left_edge).max(0.0);
                                (
                                    pt(b, left_edge, x),
                                    size(px(length), px(bar)),
                                    length,
                                    pt(b, right_edge + 4.0, x + bar / 2.0),
                                    0.0,
                                )
                            } else {
                                let top = scale.y(high, h);
                                let mut bottom = scale.y(low, h);
                                if cut {
                                    bottom -= gap.min((bottom - top).max(0.0));
                                }
                                let length = (bottom - top).max(0.0);
                                (
                                    pt(b, x, top),
                                    size(px(bar), px(length)),
                                    length,
                                    pt(b, x + bar / 2.0, top - 9.0),
                                    0.5,
                                )
                            };
                            rect(
                                window,
                                Bounds { origin, size: extent },
                                radius.min(bar / 2.0).min(length / 2.0).max(0.0),
                                bar_paint(color, fill_style, hovered == Some(i)),
                            );
                            if show_values && !stacked {
                                label_at(
                                    window,
                                    cx,
                                    say(&format, v * grow.clamp(0.0, 1.0)),
                                    label,
                                    10.0,
                                    align,
                                    ink.opacity(alpha * beat.item(i).clamp(0.0, 1.0)),
                                );
                            }
                        }
                        if show_values && stacked {
                            let grow = grown(0);
                            let (label, align) = if sideways {
                                (pt(b, across(total * grow) + 4.0, left + bar / 2.0), 0.0)
                            } else {
                                (pt(b, left + bar / 2.0, scale.y(total * grow, h) - 9.0), 0.5)
                            };
                            label_at(
                                window,
                                cx,
                                say(&format, total * grow.clamp(0.0, 1.0)),
                                label,
                                10.0,
                                align,
                                ink.opacity(by_column[i] * beat.item(i).clamp(0.0, 1.0)),
                            );
                        }
                    }
                    if sideways {
                        for line in lines.iter().filter(|l| (scale.lo..=scale.hi).contains(&l.value)) {
                            let x = across(line.value);
                            rule(window, b, x, 0.0, 1.0, h, true, muted);
                            label_at(window, cx, line.label.to_string(), pt(b, x + 4.0, 7.0), 10.0, 0.0, muted);
                        }
                    } else {
                        references(window, cx, b, scale, &lines, muted);
                    }
                },
            )
        };

        if sideways {
            let area_box = plot(&self.id, &store, &hover, move |_, y, _, h| column_at(y, h, count))
                .flex_1()
                .h(px(height))
                .child(drawing)
                .when_some(hovered.filter(|_| self.tooltip), |d, i| {
                    let title = self.labels.get(i).cloned().unwrap_or_default();
                    let content = match &self.tip {
                        Some(draw) => tip_frame(draw(i, window, cx), &t),
                        None => tooltip_box(title, column_rows(&data, &colors, i, &format), &t),
                    };
                    let row = height / count.max(1) as f32;
                    d.child(
                        div()
                            .absolute()
                            .right(px(PAD))
                            .top(px((row * i as f32).min((height - 60.0).max(0.0))))
                            .child(content),
                    )
                });
            let names = div()
                .flex()
                .flex_col()
                .flex_none()
                .w(px(self.axis_width))
                .h(px(height))
                .pr(px(8.0))
                .text_size(px(11.0))
                .text_color(t.fg_muted)
                .children((0..count).map(|i| {
                    let name = self.labels.get(i).cloned().unwrap_or_default();
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .items_center()
                        .justify_end()
                        .child(div().truncate().child(name))
                }));
            let steps = (0..=ticks).map(|i| {
                let f = i as f32 / ticks as f32;
                say(&format, scale.lo + (scale.hi - scale.lo) * f)
            });
            let below = div()
                .flex()
                .justify_between()
                .pl(px(self.axis_width))
                .text_size(px(10.0))
                .text_color(t.fg_subtle)
                .children(steps.map(|text| div().child(text)));
            return div()
                .relative()
                .flex()
                .flex_col()
                .w_full()
                .gap(px(8.0))
                .child(view.probe())
                .child(div().flex().when(self.axis, |d| d.child(names)).child(area_box))
                .when(self.axis, |d| d.child(below))
                .when(self.legend && n > 1, |d| {
                    let items = data
                        .iter()
                        .enumerate()
                        .map(|(i, s)| (colors[i], s.name.clone()))
                        .collect();
                    d.child(legend(&self.id, items, &focus, &t))
                })
                .into_any_element();
        }

        let area_box = plot(&self.id, &store, &hover, move |x, _, w, _| column_at(x, w, count))
            .flex_1()
            .h(px(height))
            .child(drawing)
            .when_some(hovered.filter(|_| self.tooltip), |d, i| {
                let title = self.labels.get(i).cloned().unwrap_or_default();
                let content = match &self.tip {
                    Some(draw) => tip_frame(draw(i, window, cx), &t),
                    None => tooltip_box(title, column_rows(&data, &colors, i, &format), &t),
                };
                d.child(gliding_tooltip(
                    sub_id(&self.id, "tip"),
                    (i as f32 + 0.5) / count as f32,
                    content,
                ))
            });

        div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(8.0))
            .child(view.probe())
            .child(
                div()
                    .flex()
                    .when(self.axis, |d| {
                        d.child(y_axis_of(scale, height, &t, ticks, self.axis_width, &format))
                    })
                    .child(area_box),
            )
            .when(self.axis, |d| d.child(x_axis(&self.labels, self.axis_width, &t)))
            .when(self.legend && n > 1, |d| {
                let items = data
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (colors[i], s.name.clone()))
                    .collect();
                d.child(legend(&self.id, items, &focus, &t))
            })
            .into_any_element()
    }
}

/// Horizontal labelled bars, a ranking.
#[derive(IntoElement)]
pub struct BarsList {
    id: ElementId,
    items: Vec<(SharedString, f32)>,
    motion: Option<Motion>,
    colors: Vec<Hsla>,
    tone: Tone,
    bar_height: f32,
    radius: f32,
    gap: f32,
    values: bool,
    format: Option<Format>,
}

setters!(BarsList {
    tone: Tone,
    bar_height: f32,
    radius: f32,
    /// Pixels between rows.
    gap: f32,
    values: bool,
});

impl BarsList {
    pub fn new(id: impl Into<ElementId>) -> Self {
        BarsList {
            id: id.into(),
            items: Vec::new(),
            motion: None,
            colors: Vec::new(),
            tone: Tone::Accent,
            bar_height: 30.0,
            radius: 6.0,
            gap: 6.0,
            values: true,
            format: None,
        }
    }

    /// How values read beside the bars.
    pub fn format(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.format = Some(Rc::new(f));
        self
    }

    /// Add a bar.
    pub fn item(mut self, label: impl Into<SharedString>, value: f32) -> Self {
        self.items.push((label.into(), value));
        self
    }
}

impl RenderOnce for BarsList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let focus = focus_state(&self.id, window, cx);
        let n = self.items.len();
        let active = focus.read(cx).filter(|i| *i < n);
        let strength = emphasis(&self.id, n, active, window, cx);
        let values = tween(
            sub_id(&self.id, "data"),
            self.items.iter().map(|i| i.1).collect(),
            how.duration_ms,
            how.easing,
            window,
            cx,
        );
        let max = values.iter().fold(0.0f32, |m, v| m.max(*v)).max(0.0001);
        let timing = Timing::new(how, n);
        let (bar_height, radius, show_values) = (self.bar_height, self.radius, self.values);

        let rows = self
            .items
            .into_iter()
            .enumerate()
            .map(|(i, (label, _))| {
                let value = values[i];
                let share = (value / max).clamp(0.0, 1.0);
                let color = if self.colors.is_empty() {
                    t.soft(self.tone)
                } else {
                    palette(&self.colors, i, &t).opacity(0.22)
                };
                let strength = strength[i];
                let shown = view.shown;
                let focus = focus.clone();
                let format = self.format.clone();
                div()
                    .id(sub_id(&self.id, format!("row-{i}")))
                    .opacity(0.4 + 0.6 * strength)
                    .on_hover(move |inside, _, cx| {
                        let next = inside.then_some(i);
                        if *inside || *focus.read(cx) == Some(i) {
                            update(&focus, cx, |f| *f = next);
                        }
                    })
                    .child(div().relative().w_full().with_animation(
                        sub_id(&view.key, i),
                        timing.animation(),
                        move |d, clock| {
                            let beat = timing.beat(clock, shown);
                            let grow = beat.grow(i);
                            let wipe = match beat.entrance() {
                                Entrance::Wipe => beat.item(i),
                                _ => 1.0,
                            };
                            beat.how_row(d, i)
                                .flex()
                                .items_center()
                                .gap(px(12.0))
                                .child(
                                    div()
                                        .relative()
                                        .flex_1()
                                        .h(px(bar_height))
                                        .child(
                                            div()
                                                .absolute()
                                                .top_0()
                                                .bottom_0()
                                                .left_0()
                                                .w(relative((share * grow * wipe).max(0.0)))
                                                .rounded(px(radius))
                                                .bg(color),
                                        )
                                        .child(
                                            div()
                                                .relative()
                                                .h_full()
                                                .flex()
                                                .items_center()
                                                .px(px(10.0))
                                                .child(label.clone()),
                                        ),
                                )
                                .when(show_values, |d| {
                                    d.child(
                                        div()
                                            .w(px(56.0))
                                            .flex()
                                            .justify_end()
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(match &format {
                                                Some(f) => f(value * grow.clamp(0.0, 1.0)),
                                                None => fmt_num((value * grow.clamp(0.0, 1.0)).round()),
                                            }),
                                    )
                                })
                        },
                    ))
            })
            .collect::<Vec<_>>();

        div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(self.gap))
            .child(view.probe())
            .children(rows)
    }
}

impl Beat {
    /// Fade or move one row of a list.
    fn how_row(&self, el: Div, ix: usize) -> Div {
        match self.entrance() {
            Entrance::Wipe | Entrance::Grow => el,
            _ => self.timing.how.style(el, self.item(ix)),
        }
    }
}

// ---------------------------------------------------------------------------
// Donut and pie
// ---------------------------------------------------------------------------

/// Parts of a whole. Hovering a slice pops it out, dims the rest and names it.
#[derive(IntoElement)]
pub struct DonutChart {
    id: ElementId,
    slices: Vec<(SharedString, f32)>,
    motion: Option<Motion>,
    colors: Vec<Hsla>,
    diameter: f32,
    /// Hole radius as a share of the outer radius.
    hole: f32,
    gap: f32,
    center_label: SharedString,
    legend: bool,
    tooltip: bool,
    values: bool,
    /// Where the first slice starts and how far round they go, in degrees.
    start: f32,
    sweep: f32,
    own_colors: Vec<(usize, Hsla)>,
    format: Option<Format>,
    on_select: Option<ValueHandler<usize>>,
}

/// A [`DonutChart`] without the hole.
pub struct PieChart;

impl PieChart {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(id: impl Into<ElementId>) -> DonutChart {
        DonutChart::new(id).hole(0.0)
    }
}

setters!(DonutChart {
    diameter: f32,
    /// How far the slices sit apart, in pixels.
    gap: f32,
    legend: bool,
    tooltip: bool,
    /// Write each share on its slice.
    values: bool,
});

impl DonutChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        DonutChart {
            id: id.into(),
            slices: Vec::new(),
            motion: None,
            colors: Vec::new(),
            diameter: 180.0,
            hole: 0.66,
            gap: 2.0,
            center_label: "Total".into(),
            legend: true,
            tooltip: true,
            values: false,
            start: 0.0,
            sweep: 360.0,
            own_colors: Vec::new(),
            format: None,
            on_select: None,
        }
    }

    /// Add a part.
    pub fn slice(mut self, label: impl Into<SharedString>, value: f32) -> Self {
        self.slices.push((label.into(), value.max(0.0)));
        self
    }

    /// Add a part in a colour of its own.
    pub fn colored_slice(mut self, label: impl Into<SharedString>, value: f32, color: Hsla) -> Self {
        self.own_colors.push((self.slices.len(), color));
        self.slice(label, value)
    }

    /// Where the slices start, in degrees clockwise from the top.
    pub fn start_angle(mut self, degrees: f32) -> Self {
        self.start = degrees;
        self
    }

    /// How far round the slices go: 180 with a start of -90 makes a half donut.
    pub fn sweep(mut self, degrees: f32) -> Self {
        self.sweep = degrees.clamp(1.0, 360.0);
        self
    }

    /// How values read in the middle and in the tooltip.
    pub fn format(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.format = Some(Rc::new(f));
        self
    }

    /// Called with the position of the slice that is clicked.
    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    /// Hole radius as a share of the outer radius, so `1 - hole` is the ring's thickness.
    pub fn hole(mut self, hole: f32) -> Self {
        self.hole = hole.clamp(0.0, 0.92);
        self
    }

    pub fn center_label(mut self, label: impl Into<SharedString>) -> Self {
        self.center_label = label.into();
        self
    }
}

impl RenderOnce for DonutChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let hover: Entity<Option<usize>> = hover_state(&self.id, window, cx);
        let focus = focus_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let n = self.slices.len();
        let active = hover.read(cx).or(*focus.read(cx)).filter(|i| *i < n);
        let strength = emphasis(&self.id, n, active, window, cx);
        let lifted = tween(
            sub_id(&self.id, "lift"),
            (0..n)
                .map(|i| if active == Some(i) { 1.0 } else { 0.0 })
                .collect(),
            260,
            Easing::Back,
            window,
            cx,
        );
        let values = tween(
            sub_id(&self.id, "data"),
            self.slices.iter().map(|s| s.1).collect(),
            how.duration_ms,
            how.easing,
            window,
            cx,
        );
        let sum: f32 = values.iter().sum();
        let total = sum.max(0.0001);
        let (first, round) = (self.start.to_radians(), self.sweep.to_radians());
        let mut at = first;
        let angles: Rc<Vec<(f32, f32)>> = Rc::new(
            values
                .iter()
                .map(|v| {
                    let from = at;
                    at += v.max(0.0) / total * round;
                    (from, at)
                })
                .collect(),
        );
        let colors: Vec<Hsla> = (0..n)
            .map(|i| {
                let own = self.own_colors.iter().find(|c| c.0 == i).map(|c| c.1);
                own.unwrap_or_else(|| palette(&self.colors, i, &t))
            })
            .collect();
        let format = self.format;
        let (diameter, hole, gap, show_values) = (self.diameter, self.hole, self.gap, self.values);
        let outer = (diameter / 2.0 - 8.0 - gap).max(4.0);
        let label_color = t.accent_fg;
        let on_hole = t.fg;

        // One sweep, then the slices pull apart.
        let timing = Timing::new(how, 1).tail(320.0);
        let drawing = {
            let (angles, colors) = (angles.clone(), colors.clone());
            let (values, strength) = (values.clone(), strength.clone());
            stage(&view, timing, move |beat, b, window, cx| {
                let c = b.center();
                let swept = first + beat.grow(0).clamp(0.0, 1.0) * round;
                let apart =
                    motion::ease_out_back(beat.raw(beat.start(0) + how.duration_ms as f32 * 0.7, 320.0));
                // The sweep turns into place as it opens.
                let turn = match beat.entrance() {
                    Entrance::Fade | Entrance::Wipe => 0.0,
                    _ => (1.0 - beat.item(0).min(1.0)) * -0.9,
                };
                for (i, (from, to)) in angles.iter().enumerate() {
                    let (from, to) = (from.min(swept) + turn, to.min(swept) + turn);
                    if to - from < 0.001 {
                        continue;
                    }
                    let middle = (from + to) / 2.0;
                    let push = if n > 1 { gap * apart + 4.0 * lifted[i] } else { 0.0 };
                    let centre = polar(c, push, middle);
                    let alpha = beat.alpha(i) * strength[i];
                    sector(
                        window,
                        centre,
                        (outer * hole, outer + 3.0 * lifted[i]),
                        (from, to),
                        colors[i].opacity(alpha),
                    );
                    let share = values[i] / total;
                    if show_values && share >= 0.05 {
                        let r = outer * if hole > 0.0 { (1.0 + hole) / 2.0 } else { 0.66 };
                        let color = if hole > 0.8 { on_hole } else { label_color };
                        label_at(
                            window,
                            cx,
                            format!("{:.0}%", share * 100.0),
                            polar(centre, r, middle),
                            10.0,
                            0.5,
                            color.opacity(apart.clamp(0.0, 1.0) * strength[i]),
                        );
                    }
                }
            })
        };

        let pick_angles = angles.clone();
        let ring = plot(&self.id, &store, &hover, move |x, y, w, h| {
            let (dx, dy) = (x - w / 2.0, y - h / 2.0);
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < outer * hole || dist > outer + 8.0 {
                return None;
            }
            let angle = first + (dx.atan2(-dy) - first).rem_euclid(TAU);
            pick_angles
                .iter()
                .position(|(from, to)| angle >= *from && angle < *to)
        })
        .when_some(self.on_select, |d, f| {
            let hover = hover.clone();
            d.cursor_pointer().on_click(move |_, window, cx| {
                if let Some(i) = *hover.read(cx) {
                    f(&i, window, cx);
                }
            })
        })
        .flex_none()
        .size(px(diameter))
        .child(drawing)
        .when(hole > 0.4, |d| {
            let (label, value) = match active {
                Some(i) => (self.slices[i].0.clone(), self.slices[i].1),
                None => (self.center_label.clone(), sum),
            };
            d.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .text_size(px(diameter * 0.13))
                            .font_weight(FontWeight::BOLD)
                            .child(match &format {
                                Some(f) => f(value),
                                None => fmt_num(value.round()),
                            }),
                    )
                    .child(div().text_size(px(11.0)).text_color(t.fg_muted).child(label)),
            )
        })
        .when_some(active.filter(|_| self.tooltip && hole <= 0.4), |d, i| {
            let middle = (angles[i].0 + angles[i].1) / 2.0;
            let r = outer * 0.6;
            let rows = vec![(
                colors[i],
                format!("{:.0}%", values[i] / total * 100.0).into(),
                match &format {
                    Some(f) => f(values[i]).into(),
                    None => fmt_num(values[i].round()).into(),
                },
            )];
            d.child(
                div()
                    .absolute()
                    .left(px(diameter / 2.0 + r * middle.sin()))
                    .top(px(diameter / 2.0 - r * middle.cos()))
                    .child(tooltip_box(self.slices[i].0.clone(), rows, &t)),
            )
        });

        let mut key = div().flex().flex_col().gap(px(6.0)).text_size(px(12.0));
        for (i, (label, value)) in self.slices.iter().enumerate() {
            let focus = focus.clone();
            key = key.child(
                div()
                    .id(sub_id(&self.id, format!("key-{i}")))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .opacity(0.3 + 0.7 * strength[i])
                    .on_hover(move |inside, _, cx| {
                        let next = inside.then_some(i);
                        if *inside || *focus.read(cx) == Some(i) {
                            update(&focus, cx, |f| *f = next);
                        }
                    })
                    .child(div().size(px(9.0)).rounded(px(3.0)).bg(colors[i]))
                    .child(div().w(px(90.0)).child(label.clone()))
                    .child(
                        div()
                            .text_color(t.fg_muted)
                            .child(format!("{:.0}%", value / total * 100.0)),
                    ),
            );
        }

        div()
            .relative()
            .flex()
            .items_center()
            .gap(px(20.0))
            .child(view.probe())
            .child(ring)
            .when(self.legend, |d| d.child(key))
    }
}

// ---------------------------------------------------------------------------
// Radar, radial bars, gauge
// ---------------------------------------------------------------------------

/// Several measures on spokes around a centre.
#[derive(IntoElement)]
pub struct RadarChart {
    id: ElementId,
    axes: Vec<SharedString>,
    series: Vec<Series>,
    motion: Option<Motion>,
    colors: Vec<Hsla>,
    diameter: f32,
    max: Option<f32>,
    rings: usize,
    stroke: f32,
    fill_opacity: f32,
    dots: bool,
    grid: bool,
    axis: bool,
    legend: bool,
    tooltip: bool,
}

setters!(RadarChart {
    diameter: f32,
    rings: usize,
    stroke: f32,
    fill_opacity: f32,
    dots: bool,
    grid: bool,
    /// Names at the ends of the spokes.
    axis: bool,
    legend: bool,
    tooltip: bool,
});

impl RadarChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        RadarChart {
            id: id.into(),
            axes: Vec::new(),
            series: Vec::new(),
            motion: None,
            colors: Vec::new(),
            diameter: 220.0,
            max: None,
            rings: 4,
            stroke: 2.0,
            fill_opacity: 0.22,
            dots: true,
            grid: true,
            axis: true,
            legend: true,
            tooltip: true,
        }
    }

    pub fn axes<T: Into<SharedString>>(mut self, axes: impl IntoIterator<Item = T>) -> Self {
        self.axes = owned(axes);
        self
    }

    pub fn series(mut self, series: Series) -> Self {
        self.series.push(series);
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = Some(max);
        self
    }
}

impl RenderOnce for RadarChart {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let hover: Entity<Option<usize>> = hover_state(&self.id, window, cx);
        let focus = focus_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let n = self.axes.len();
        let max = self
            .max
            .unwrap_or_else(|| zero_range(self.series.iter().flat_map(|s| s.values.iter().copied())).1)
            .max(0.0001);
        glide(&self.id, &mut self.series, how, window, cx);
        let m = self.series.len();
        let active = focus.read(cx).filter(|i| *i < m);
        let strength = emphasis(&self.id, m, active, window, cx);
        let spoke = hover.read(cx).filter(|i| *i < n);
        let colors = series_colors(&self.series, &self.colors, &t);
        let data = Rc::new(self.series);
        let diameter = self.diameter;
        let (margin_x, margin_y) = if self.axis { (64.0, 20.0) } else { (8.0, 8.0) };
        let r = diameter / 2.0;
        let (grid_color, guide) = (t.border, t.border_strong);
        let (rings, stroke, fill_opacity) = (self.rings.max(1), self.stroke, self.fill_opacity);
        let (dots, show_grid) = (self.dots, self.grid);

        let drawing = {
            let (data, colors) = (data.clone(), colors.clone());
            stage(
                &view,
                Timing::new(how, m).tail(300.0),
                move |beat, b, window, _| {
                    if n < 3 {
                        return;
                    }
                    let c = b.center();
                    let angle = |i: usize| i as f32 / n as f32 * TAU;
                    if show_grid {
                        for level in 1..=rings {
                            let at = r * level as f32 / rings as f32;
                            let mut ring: Vec<_> = (0..n).map(|i| polar(c, at, angle(i))).collect();
                            ring.push(ring[0]);
                            line(window, &ring, 1.0, grid_color);
                        }
                        for i in 0..n {
                            line(window, &[c, polar(c, r, angle(i))], 1.0, grid_color);
                        }
                    }
                    if let Some(i) = spoke {
                        line(window, &[c, polar(c, r, angle(i))], 2.0, guide);
                    }
                    for (s, series) in data.iter().enumerate() {
                        let grow = beat.grow(s);
                        let alpha = beat.alpha(s) * strength[s];
                        let color = colors[s].opacity(alpha);
                        let mut shape: Vec<_> = (0..n)
                            .map(|i| {
                                let v = series.values.get(i).copied().unwrap_or(0.0);
                                polar(c, r * (v / max).clamp(0.0, 1.0) * grow, angle(i))
                            })
                            .collect();
                        polygon(window, &shape, colors[s].opacity(fill_opacity * alpha));
                        if let Some(first) = shape.first().copied() {
                            shape.push(first);
                        }
                        line(window, &shape, stroke, color);
                        for (i, p) in shape.iter().take(n).enumerate() {
                            let pop =
                                beat.pop(beat.start(s) + how.duration_ms as f32 * 0.6 + 30.0 * i as f32);
                            if dots {
                                disc(window, *p, 3.0 * pop, color);
                            }
                            if spoke == Some(i) {
                                disc(window, *p, 7.0, color.opacity(0.3));
                                disc(window, *p, 3.5, color);
                            }
                        }
                    }
                },
            )
        };

        let (width, height) = (diameter + margin_x * 2.0, diameter + margin_y * 2.0);
        let mut stage_box = plot(&self.id, &store, &hover, move |x, y, w, h| {
            let (dx, dy) = (x - w / 2.0, y - h / 2.0);
            if n < 3 || (dx * dx + dy * dy).sqrt() > r + 8.0 {
                return None;
            }
            let angle = dx.atan2(-dy).rem_euclid(TAU);
            Some((angle / TAU * n as f32).round() as usize % n)
        })
        .w(px(width))
        .h(px(height))
        .child(drawing);
        if self.axis {
            for (i, name) in self.axes.iter().enumerate() {
                let a = i as f32 / n as f32 * TAU;
                let x = width / 2.0 + (r + 10.0) * a.sin();
                let y = height / 2.0 - (r + 10.0) * a.cos();
                let label = div()
                    .absolute()
                    .top(px(y - 7.0))
                    .w(px(70.0))
                    .flex()
                    .text_size(px(11.0))
                    .text_color(if spoke == Some(i) { t.fg } else { t.fg_muted })
                    .whitespace_nowrap();
                let label = if a.sin() > 0.2 {
                    label.left(px(x)).justify_start()
                } else if a.sin() < -0.2 {
                    label.left(px(x - 70.0)).justify_end()
                } else {
                    label.left(px(x - 35.0)).justify_center()
                };
                stage_box = stage_box.child(label.child(name.clone()));
            }
        }
        let stage_box = stage_box.when_some(spoke.filter(|_| self.tooltip), |d, i| {
            let x = 0.5 + (r / width) * (i as f32 / n as f32 * TAU).sin();
            d.child(gliding_tooltip(
                sub_id(&self.id, "tip"),
                x,
                tooltip_box(self.axes[i].clone(), column_rows(&data, &colors, i, &None), &t),
            ))
        });

        div()
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .child(view.probe())
            .child(stage_box)
            .when(self.legend && m > 1, |d| {
                let items = data
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (colors[i], s.name.clone()))
                    .collect();
                d.child(legend(&self.id, items, &focus, &t))
            })
    }
}

/// Concentric progress arcs, one per item, against a shared maximum.
#[derive(IntoElement)]
pub struct RadialBar {
    id: ElementId,
    items: Vec<(SharedString, f32)>,
    motion: Option<Motion>,
    colors: Vec<Hsla>,
    max: f32,
    diameter: f32,
    thickness: f32,
    gap: f32,
    track: bool,
    legend: bool,
}

setters!(RadialBar {
    max: f32,
    diameter: f32,
    /// Width of each arc in pixels; zero fits them to the diameter.
    thickness: f32,
    gap: f32,
    /// The faint full circle behind each arc.
    track: bool,
    legend: bool,
});

impl RadialBar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        RadialBar {
            id: id.into(),
            items: Vec::new(),
            motion: None,
            colors: Vec::new(),
            max: 100.0,
            diameter: 180.0,
            thickness: 0.0,
            gap: 6.0,
            track: true,
            legend: true,
        }
    }

    pub fn item(mut self, label: impl Into<SharedString>, value: f32) -> Self {
        self.items.push((label.into(), value));
        self
    }
}

impl RenderOnce for RadialBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let hover: Entity<Option<usize>> = hover_state(&self.id, window, cx);
        let focus = focus_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let n = self.items.len();
        let active = hover.read(cx).or(*focus.read(cx)).filter(|i| *i < n);
        let strength = emphasis(&self.id, n, active, window, cx);
        let max = self.max.max(0.0001);
        let shares = tween(
            sub_id(&self.id, "data"),
            self.items
                .iter()
                .map(|(_, v)| (v / max).clamp(0.0, 1.0))
                .collect(),
            how.duration_ms,
            how.easing,
            window,
            cx,
        );
        let colors: Vec<Hsla> = (0..n).map(|i| palette(&self.colors, i, &t)).collect();
        let diameter = self.diameter;
        let outer = diameter / 2.0;
        let width = if self.thickness > 0.0 {
            self.thickness
        } else {
            ((outer * 0.75 / n.max(1) as f32).min(22.0) - self.gap).max(3.0)
        };
        let step = width + self.gap;
        let (track, show_track) = (t.surface_raised, self.track);

        let drawing = {
            let colors = colors.clone();
            stage(&view, Timing::new(how, n), move |beat, b, window, _| {
                let c = b.center();
                for (i, share) in shares.iter().enumerate() {
                    let r = outer - width / 2.0 - step * i as f32 - 2.0;
                    if r <= width / 2.0 {
                        break;
                    }
                    if show_track {
                        sector(window, c, (r - width / 2.0, r + width / 2.0), (0.0, TAU), track);
                    }
                    let wide = if active == Some(i) { width + 3.0 } else { width };
                    let sweep = (share * beat.grow(i)).clamp(0.0, 1.0) * TAU * 0.999;
                    round_arc(
                        window,
                        c,
                        r,
                        wide,
                        (0.0, sweep),
                        colors[i].opacity(beat.alpha(i) * strength[i]),
                    );
                }
            })
        };

        let gap = self.gap;
        let ring = plot(&self.id, &store, &hover, move |x, y, w, h| {
            let (dx, dy) = (x - w / 2.0, y - h / 2.0);
            let inward = outer - 2.0 - (dx * dx + dy * dy).sqrt() + gap / 2.0;
            let i = (inward / step.max(0.001)).floor();
            (i >= 0.0 && (i as usize) < n).then_some(i as usize)
        })
        .flex_none()
        .size(px(diameter))
        .child(drawing);

        let items = self
            .items
            .iter()
            .enumerate()
            .map(|(i, (l, v))| (colors[i], format!("{l}  {}", fmt_num(*v)).into()))
            .collect();
        let key = legend(&self.id, items, &focus, &t).flex_col();

        div()
            .relative()
            .flex()
            .items_center()
            .gap(px(20.0))
            .child(view.probe())
            .child(ring)
            .when(self.legend, |d| d.child(key))
    }
}

/// A dial whose needle swings to its value.
#[derive(IntoElement)]
pub struct Gauge {
    id: ElementId,
    value: f32,
    motion: Option<Motion>,
    colors: Vec<Hsla>,
    min: f32,
    max: f32,
    diameter: f32,
    thickness: f32,
    needle: bool,
    ticks: usize,
    values: bool,
    overshoot: bool,
    label: SharedString,
    /// `(upper bound, tone)`, in rising order.
    zones: Vec<(f32, Tone)>,
}

setters!(Gauge {
    value: f32,
    diameter: f32,
    /// Width of the arc in pixels; zero follows the diameter.
    thickness: f32,
    needle: bool,
    /// Number of tick marks around the dial; zero for none.
    ticks: usize,
    /// The number and label under the needle.
    values: bool,
    /// Swing a little past the value before settling.
    overshoot: bool,
});

impl Gauge {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Gauge {
            id: id.into(),
            value: 0.0,
            motion: None,
            colors: Vec::new(),
            min: 0.0,
            max: 100.0,
            diameter: 180.0,
            thickness: 0.0,
            needle: true,
            ticks: 0,
            values: true,
            overshoot: true,
            label: SharedString::default(),
            zones: Vec::new(),
        }
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn zone(mut self, upper: f32, tone: Tone) -> Self {
        self.zones.push((upper, tone));
        self
    }
}

impl RenderOnce for Gauge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let mut how = self.motion.unwrap_or_else(|| defaults(cx));
        if self.overshoot && !matches!(how.easing, Easing::Elastic) {
            how.easing = Easing::Back;
        }
        let view = on_view(&self.id, window, cx);
        let span = (self.max - self.min).max(0.0001);
        let target = ((self.value - self.min) / span).clamp(0.0, 1.0);
        let share = tween(
            sub_id(&self.id, "data"),
            vec![target],
            how.duration_ms,
            how.easing,
            window,
            cx,
        )[0];
        let zones: Vec<(f32, Hsla)> = self
            .zones
            .iter()
            .map(|(upper, tone)| (((upper - self.min) / span).clamp(0.0, 1.0), t.tone(*tone)))
            .collect();
        let diameter = self.diameter;
        let (track, ink, tick) = (t.surface_raised, t.fg, t.border_strong);
        let accent = palette(&self.colors, 0, &t);
        let width = if self.thickness > 0.0 {
            self.thickness
        } else {
            diameter * 0.075
        };
        let (needle, ticks, show_values) = (self.needle, self.ticks, self.values);
        let (min, label, value) = (self.min, self.label, self.value);
        let (muted, shown) = (t.fg_muted, view.shown);
        let timing = Timing::new(how, 1);
        const START: f32 = -0.75 * PI;
        const SWEEP: f32 = 1.5 * PI;

        div().relative().size(px(diameter)).child(view.probe()).child(
            div().relative().size_full().with_animation(
                view.key.clone(),
                timing.animation(),
                move |d, clock| {
                    let beat = timing.beat(clock, shown);
                    let swing = beat.grow(0);
                    let alpha = beat.alpha(0);
                    let v = (share * swing).clamp(-0.03, 1.03);
                    let zones = zones.clone();
                    let count = (min + (value - min) * swing.clamp(0.0, 1.0)).round();
                    let count = if beat.item(0) >= 1.0 { value } else { count };
                    beat.frame(d)
                        .child(canvas_of(move |b, window, _| {
                            beat.wiped(b, window, |window| {
                                let c = b.center();
                                let r = diameter / 2.0 - width;
                                round_arc(window, c, r, width, (START, START + SWEEP), track);
                                let mut color = accent;
                                let mut from = 0.0;
                                for (upper, tone) in &zones {
                                    sector(
                                        window,
                                        c,
                                        (r - width * 1.15, r - width * 0.8),
                                        (START + SWEEP * from, START + SWEEP * upper),
                                        tone.opacity(alpha),
                                    );
                                    if v > from {
                                        color = *tone;
                                    }
                                    from = *upper;
                                }
                                for i in 0..ticks {
                                    let a = START + SWEEP * i as f32 / ticks.saturating_sub(1).max(1) as f32;
                                    let pop = beat.raw(beat.start(0) + 25.0 * i as f32, 200.0);
                                    line(
                                        window,
                                        &[
                                            polar(c, r - width * 1.4, a),
                                            polar(c, r - width * (1.4 + 0.6 * pop), a),
                                        ],
                                        1.5,
                                        tick.opacity(pop),
                                    );
                                }
                                let angle = START + SWEEP * v;
                                round_arc(window, c, r, width, (START, angle), color.opacity(alpha));
                                if needle {
                                    let ink = ink.opacity(alpha);
                                    polygon(
                                        window,
                                        &[
                                            polar(c, r - width * 1.6, angle),
                                            polar(c, 5.0, angle + PI / 2.0),
                                            polar(c, 5.0, angle - PI / 2.0),
                                        ],
                                        ink,
                                    );
                                    disc(window, c, 7.0, ink);
                                    disc(window, c, 3.0, track);
                                }
                            });
                        }))
                        .when(show_values, |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .bottom(px(diameter * 0.08))
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_size(px(diameter * 0.13))
                                            .font_weight(FontWeight::BOLD)
                                            .child(fmt_num(count)),
                                    )
                                    .child(div().text_size(px(11.0)).text_color(muted).child(label.clone())),
                            )
                        })
                },
            ),
        )
    }
}

// ---------------------------------------------------------------------------
// Tick gauge
// ---------------------------------------------------------------------------

/// A dial made of tick marks: the ticks up to the value light up and a knob rides the end.
/// For a score out of 100 in a stat tile.
#[derive(IntoElement)]
pub struct TickGauge {
    id: ElementId,
    value: f32,
    motion: Option<Motion>,
    colors: Vec<Hsla>,
    min: f32,
    max: f32,
    diameter: f32,
    ticks: usize,
    inverted: bool,
    label: SharedString,
    knob: bool,
}

setters!(TickGauge {
    value: f32,
    diameter: f32,
    /// How many marks make the dial (60 by default).
    ticks: usize,
    /// Draw for a dark card: light marks on dark.
    inverted: bool,
    /// The round handle at the end of the lit marks.
    knob: bool,
});

impl TickGauge {
    pub fn new(id: impl Into<ElementId>) -> Self {
        TickGauge {
            id: id.into(),
            value: 0.0,
            motion: None,
            colors: Vec::new(),
            min: 0.0,
            max: 100.0,
            diameter: 200.0,
            ticks: 60,
            inverted: false,
            label: SharedString::default(),
            knob: true,
        }
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// Small text under the number, such as "of 100 points".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for TickGauge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let span = (self.max - self.min).max(0.0001);
        let target = ((self.value - self.min) / span).clamp(0.0, 1.0);
        let share = tween(
            sub_id(&self.id, "data"),
            vec![target],
            how.duration_ms,
            how.easing,
            window,
            cx,
        )[0];
        let diameter = self.diameter;
        let ink = if self.inverted { t.bg } else { t.fg };
        let lit = self.colors.first().copied().unwrap_or(ink);
        let dim = ink.opacity(0.22);
        let (ticks, knob, min, value) = (self.ticks.max(2), self.knob, self.min, self.value);
        let (label, muted, shown) = (self.label, ink.opacity(0.65), view.shown);
        let timing = Timing::new(how, 1);
        const START: f32 = -0.8 * PI;
        const SWEEP: f32 = 1.6 * PI;

        div().relative().size(px(diameter)).child(view.probe()).child(
            div().relative().size_full().with_animation(
                view.key.clone(),
                timing.animation(),
                move |d, clock| {
                    let beat = timing.beat(clock, shown);
                    let swing = beat.grow(0).clamp(0.0, 1.0);
                    let alpha = beat.alpha(0);
                    let v = (share * swing).clamp(0.0, 1.0);
                    let count = if beat.item(0) >= 1.0 { value } else { (min + (value - min) * swing).round() };
                    beat.frame(d)
                        .child(canvas_of(move |b, window, _| {
                            let c = b.center();
                            let outer = diameter / 2.0 - 6.0;
                            let lit_to = v * (ticks - 1) as f32;
                            for i in 0..ticks {
                                let a = START + SWEEP * i as f32 / (ticks - 1) as f32;
                                let on = (i as f32) <= lit_to;
                                // Lit marks are longer; the last lit one leans into the knob.
                                let len = if on { 13.0 } else { 9.0 };
                                let pop = beat.raw(beat.start(0) + 8.0 * i as f32, 240.0);
                                let (r_out, r_in) = (outer, outer - len * pop);
                                let color = if on { lit } else { dim };
                                line(
                                    window,
                                    &[polar(c, r_in, a), polar(c, r_out, a)],
                                    if on { 2.4 } else { 1.8 },
                                    color.opacity(alpha * pop),
                                );
                            }
                            if knob && swing > 0.0 {
                                let a = START + SWEEP * v;
                                let p = polar(c, outer + 3.0, a);
                                disc(window, p, 8.0, ink.opacity(alpha));
                                disc(window, p, 3.5, if ink == t.bg { t.fg } else { t.bg });
                            }
                        }))
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .top(px(diameter * 0.34))
                                .flex()
                                .flex_col()
                                .items_center()
                                .text_color(ink)
                                .child(
                                    div()
                                        .text_size(px(diameter * 0.22))
                                        .font_weight(FontWeight::BOLD)
                                        .child(fmt_num(count)),
                                )
                                .child(div().text_size(px(11.0)).text_color(muted).child(label.clone())),
                        )
                },
            ),
        )
    }
}

// ---------------------------------------------------------------------------
// Sparkline, scatter, candlestick
// ---------------------------------------------------------------------------

/// A tiny trend line for a table cell or a stat card.
#[derive(IntoElement)]
pub struct Sparkline {
    id: ElementId,
    values: Vec<f32>,
    motion: Option<Motion>,
    colors: Vec<Hsla>,
    width: f32,
    height: f32,
    tone: Tone,
    area: bool,
    curve: Curve,
    stroke: f32,
    dots: bool,
    end_dot: bool,
    tooltip: bool,
}

setters!(Sparkline {
    tone: Tone,
    area: bool,
    curve: Curve,
    stroke: f32,
    /// A dot on every point.
    dots: bool,
    /// The dot that leads the line.
    end_dot: bool,
    /// Show the value under the pointer.
    tooltip: bool,
});

impl Sparkline {
    pub fn new(id: impl Into<ElementId>, values: impl Into<Vec<f32>>) -> Self {
        Sparkline {
            id: id.into(),
            values: values.into(),
            motion: None,
            colors: Vec::new(),
            width: 120.0,
            height: 32.0,
            tone: Tone::Accent,
            area: false,
            curve: Curve::Linear,
            stroke: 1.75,
            dots: false,
            end_dot: true,
            tooltip: true,
        }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
}

impl RenderOnce for Sparkline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let hover: Entity<Option<usize>> = hover_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let color = self.colors.first().copied().unwrap_or_else(|| t.tone(self.tone));
        let values = tween(
            sub_id(&self.id, "data"),
            self.values,
            how.duration_ms,
            how.easing,
            window,
            cx,
        );
        let n = values.len();
        let hovered = hover.read(cx).filter(|i| *i < n);
        let shown_value = hovered.map(|i| values[i]);
        let (area, curve, stroke, dots, end_dot) =
            (self.area, self.curve, self.stroke, self.dots, self.end_dot);

        let drawing = stage(
            &view,
            Timing::new(how, 1).tail(300.0),
            move |beat, b, window, _| {
                let (w, h) = dims(b);
                if n < 2 {
                    return;
                }
                let (lo, hi) = tight_range(values.iter().copied());
                let points: Vec<_> = values
                    .iter()
                    .enumerate()
                    .map(|(i, v)| {
                        pt(
                            b,
                            5.0 + (w - 10.0) * i as f32 / (n - 1) as f32,
                            5.0 + (h - 10.0) * (1.0 - (v - lo) / (hi - lo)),
                        )
                    })
                    .collect();
                let drawn = beat.grow(0).clamp(0.0, 1.0);
                let color = color.opacity(beat.alpha(0));
                let mut mask = b.dilate(px(4.0));
                mask.size.width = px(5.0 + (w - 10.0) * drawn + 4.0 + if drawn >= 1.0 { 4.0 } else { 0.0 });
                window.with_content_mask(Some(ContentMask { bounds: mask }), |window| {
                    if area {
                        let base = b.origin.y + b.size.height;
                        fill_curve(window, &points, curve, base, color.opacity(0.16));
                    }
                    stroke_curve(window, &points, curve, stroke, color);
                });
                if dots {
                    for (i, p) in points.iter().enumerate() {
                        disc(
                            window,
                            *p,
                            stroke * beat.pop(beat.start(0) + 40.0 * i as f32),
                            color,
                        );
                    }
                }
                // The leading dot rides the front of the line.
                if end_dot && drawn > 0.0 {
                    let reach = drawn * (n - 1) as f32;
                    let i = (reach.floor() as usize).min(n - 2);
                    let f = reach - i as f32;
                    let (a, z) = (points[i], points[i + 1]);
                    let tip = point(a.x + (z.x - a.x) * f, a.y + (z.y - a.y) * f);
                    let ping = beat.raw(beat.start(0) + how.duration_ms as f32, 300.0);
                    if ping > 0.0 && ping < 1.0 {
                        disc(window, tip, 3.0 + 6.0 * ping, color.opacity(0.35 * (1.0 - ping)));
                    }
                    disc(window, tip, stroke + 1.0, color);
                }
                if let Some(i) = hovered {
                    disc(window, points[i], stroke + 4.0, color.opacity(0.3));
                    disc(window, points[i], stroke + 1.0, color);
                }
            },
        );

        let tip = shown_value.filter(|_| self.tooltip);
        let plot_box = plot(&self.id, &store, &hover, move |x, _, w, _| {
            (n > 1 && w > 10.0)
                .then(|| (((x - 5.0) / (w - 10.0) * (n - 1) as f32).round().max(0.0) as usize).min(n - 1))
        })
        .size_full()
        .child(drawing);

        div()
            .relative()
            .flex_none()
            .w(px(self.width))
            .h(px(self.height))
            .child(view.probe())
            .child(plot_box)
            .when_some(tip, |d, v| {
                d.child(
                    div()
                        .absolute()
                        .top(px(-18.0))
                        .right_0()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(fmt_num(v)),
                )
            })
    }
}

/// Points on two number axes.
#[derive(IntoElement)]
pub struct ScatterChart {
    id: ElementId,
    groups: Vec<(SharedString, Vec<(f32, f32)>)>,
    motion: Option<Motion>,
    colors: Vec<Hsla>,
    height: f32,
    radius: f32,
    grid: bool,
    axis: bool,
    legend: bool,
    tooltip: bool,
}

setters!(ScatterChart {
    height: f32,
    /// Size of each point.
    radius: f32,
    grid: bool,
    axis: bool,
    legend: bool,
    tooltip: bool,
});

impl ScatterChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ScatterChart {
            id: id.into(),
            groups: Vec::new(),
            motion: None,
            colors: Vec::new(),
            height: 220.0,
            radius: 4.5,
            grid: true,
            axis: true,
            legend: true,
            tooltip: true,
        }
    }

    pub fn group(mut self, name: impl Into<SharedString>, points: impl Into<Vec<(f32, f32)>>) -> Self {
        self.groups.push((name.into(), points.into()));
        self
    }
}

impl RenderOnce for ScatterChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let hover: Entity<Option<usize>> = hover_state(&self.id, window, cx);
        let focus = focus_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let x_range = tight_range(self.groups.iter().flat_map(|g| g.1.iter().map(|p| p.0)));
        let y_range = tight_range(self.groups.iter().flat_map(|g| g.1.iter().map(|p| p.1)));
        let (x_lo, x_hi) = x_range;
        let scale = Scale::new(y_range, false);
        // `(x share, y share)` pairs, gliding when the data changes.
        let shares = tween(
            sub_id(&self.id, "data"),
            self.groups
                .iter()
                .flat_map(|(_, points)| points.iter())
                .flat_map(|&(x, y)| {
                    [
                        (x - x_lo) / (x_hi - x_lo),
                        (y - y_range.0) / (y_range.1 - y_range.0),
                    ]
                })
                .collect(),
            how.duration_ms,
            how.easing,
            window,
            cx,
        );
        // `(group, x share, y share, x, y)` for every point.
        let all: Rc<Vec<(usize, f32, f32, f32, f32)>> = Rc::new(
            self.groups
                .iter()
                .enumerate()
                .flat_map(|(g, (_, points))| points.iter().map(move |&(x, y)| (g, x, y)))
                .enumerate()
                .map(|(i, (g, x, y))| (g, shares[i * 2], shares[i * 2 + 1], x, y))
                .collect(),
        );
        let hovered = hover.read(cx).filter(|i| *i < all.len());
        let m = self.groups.len();
        let active = focus.read(cx).or(hovered.map(|i| all[i].0)).filter(|i| *i < m);
        let strength = emphasis(&self.id, m, active, window, cx);
        let colors: Vec<Hsla> = (0..m).map(|i| palette(&self.colors, i, &t)).collect();
        let (height, radius, show_grid) = (self.height, self.radius, self.grid);
        let grid_color = t.border;

        let drawing = {
            let (all, colors) = (all.clone(), colors.clone());
            stage(
                &view,
                Timing::new(how, 1).tail(700.0),
                move |beat, b, window, _| {
                    let (w, h) = dims(b);
                    if show_grid {
                        grid(window, b, scale.top, grid_color);
                    }
                    for (i, &(g, fx, fy, ..)) in all.iter().enumerate() {
                        // The points arrive as a sweep from left to right.
                        let start = beat.start(0) + 600.0 * fx.clamp(0.0, 1.0) + (i % 5) as f32 * 30.0;
                        let (size, fade) = match beat.entrance() {
                            Entrance::Fade => (1.0, beat.raw(start, 300.0)),
                            Entrance::Wipe => (1.0, 1.0),
                            _ => (
                                how.easing.apply(beat.raw(start, how.duration_ms as f32 * 0.7)),
                                1.0,
                            ),
                        };
                        let p = pt(b, fx * w, scale.y(scale.lo + (scale.hi - scale.lo) * fy, h));
                        let color = colors[g].opacity(strength[g] * fade);
                        if hovered == Some(i) {
                            disc(window, p, radius * 2.3, color.opacity(0.25));
                        }
                        let grow = if hovered == Some(i) { 1.35 } else { 1.0 };
                        disc(
                            window,
                            p,
                            radius * grow * size.max(0.0),
                            color.opacity(0.85 * color.a),
                        );
                    }
                },
            )
        };

        let pick_all = all.clone();
        let area_box = plot(&self.id, &store, &hover, move |x, y, w, h| {
            pick_all
                .iter()
                .enumerate()
                .map(|(i, &(_, fx, fy, ..))| {
                    let dx = fx * w - x;
                    let dy = scale.y(scale.lo + (scale.hi - scale.lo) * fy, h) - y;
                    (i, dx * dx + dy * dy)
                })
                .filter(|(_, d)| *d < 400.0)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i)
        })
        .flex_1()
        .h(px(height))
        .child(drawing)
        .when_some(hovered.filter(|_| self.tooltip), |d, i| {
            let (g, fx, _, x, y) = all[i];
            d.child(gliding_tooltip(
                sub_id(&self.id, "tip"),
                fx,
                tooltip_box(
                    self.groups[g].0.clone(),
                    vec![
                        (colors[g], "x".into(), fmt_num(x).into()),
                        (colors[g], "y".into(), fmt_num(y).into()),
                    ],
                    &t,
                ),
            ))
        });

        div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(8.0))
            .child(view.probe())
            .child(
                div()
                    .flex()
                    .when(self.axis, |d| d.child(y_axis(scale, height, &t)))
                    .child(area_box),
            )
            .when(self.axis, |d| {
                d.child(
                    div()
                        .flex()
                        .justify_between()
                        .pl(px(36.0))
                        .text_size(px(10.0))
                        .text_color(t.fg_subtle)
                        .child(fmt_num(x_lo))
                        .child(fmt_num((x_lo + x_hi) / 2.0))
                        .child(fmt_num(x_hi)),
                )
            })
            .when(self.legend, |d| {
                let items = self
                    .groups
                    .iter()
                    .enumerate()
                    .map(|(i, g)| (colors[i], g.0.clone()))
                    .collect();
                d.child(legend(&self.id, items, &focus, &t))
            })
    }
}

/// One period of a price.
#[derive(Clone)]
pub struct Candle {
    pub label: SharedString,
    pub open: f32,
    pub high: f32,
    pub low: f32,
    pub close: f32,
}

impl Candle {
    pub fn new(label: impl Into<SharedString>, open: f32, high: f32, low: f32, close: f32) -> Self {
        Candle {
            label: label.into(),
            open,
            high,
            low,
            close,
        }
    }
}

/// Open, high, low and close per period. `.colors([up, down])` overrides green and red.
#[derive(IntoElement)]
pub struct CandlestickChart {
    id: ElementId,
    candles: Vec<Candle>,
    motion: Option<Motion>,
    colors: Vec<Hsla>,
    height: f32,
    body_width: f32,
    radius: f32,
    grid: bool,
    axis: bool,
    tooltip: bool,
}

setters!(CandlestickChart {
    height: f32,
    /// Share of each column the body fills, 0 to 1.
    body_width: f32,
    radius: f32,
    grid: bool,
    axis: bool,
    tooltip: bool,
});

impl CandlestickChart {
    pub fn new(id: impl Into<ElementId>, candles: impl Into<Vec<Candle>>) -> Self {
        CandlestickChart {
            id: id.into(),
            candles: candles.into(),
            motion: None,
            colors: Vec::new(),
            height: 220.0,
            body_width: 0.6,
            radius: 1.5,
            grid: true,
            axis: true,
            tooltip: true,
        }
    }
}

impl RenderOnce for CandlestickChart {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let hover: Entity<Option<usize>> = hover_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let glided = tween(
            sub_id(&self.id, "data"),
            self.candles
                .iter()
                .flat_map(|c| [c.open, c.high, c.low, c.close])
                .collect(),
            how.duration_ms,
            how.easing,
            window,
            cx,
        );
        for (c, v) in self.candles.iter_mut().zip(glided.as_chunks::<4>().0) {
            (c.open, c.high, c.low, c.close) = (v[0], v[1], v[2], v[3]);
        }
        let candles = Rc::new(self.candles);
        let count = candles.len();
        let range = tight_range(candles.iter().flat_map(|c| [c.high, c.low]));
        let scale = Scale::new(range, false);
        let hovered = hover.read(cx).filter(|i| *i < count);
        let strength = emphasis(&self.id, count, hovered, window, cx);
        let (height, body_width, radius, show_grid) = (self.height, self.body_width, self.radius, self.grid);
        let up = self.colors.first().copied().unwrap_or(t.success);
        let down = self.colors.get(1).copied().unwrap_or(t.danger);
        let (grid_color, shade) = (t.border, t.fg.opacity(0.06));

        let drawing = {
            let candles = candles.clone();
            let lag = how.duration_ms as f32 * 0.35;
            stage(
                &view,
                Timing::new(how, count).tail(lag),
                move |beat, b, window, _| {
                    let (w, h) = dims(b);
                    let y = |v: f32| scale.y(v, h);
                    if show_grid {
                        grid(window, b, scale.top, grid_color);
                    }
                    let column = w / count.max(1) as f32;
                    let body = (column * body_width.clamp(0.05, 1.0)).max(2.0);
                    for (i, c) in candles.iter().enumerate() {
                        let middle = column * (i as f32 + 0.5);
                        if hovered == Some(i) {
                            rect(
                                window,
                                Bounds {
                                    origin: pt(b, column * i as f32, PAD),
                                    size: size(px(column), px(h - PAD * 2.0)),
                                },
                                4.0,
                                shade,
                            );
                        }
                        let color = if c.close >= c.open { up } else { down };
                        let color = color.opacity(beat.alpha(i) * strength[i].max(0.45));
                        // The body opens out from its middle, then the wick shoots through it.
                        let grow = beat.grow(i);
                        let wick = match beat.entrance() {
                            Entrance::Fade | Entrance::Wipe => 1.0,
                            _ => how.easing.apply(beat.raw(
                                beat.start(i) + how.duration_ms as f32 * 0.35,
                                how.duration_ms as f32,
                            )),
                        };
                        let centre = (y(c.open) + y(c.close)) / 2.0;
                        let at = |v: f32, share: f32| centre + (y(v) - centre) * share;
                        let top = at(c.open.max(c.close), grow);
                        let bottom = at(c.open.min(c.close), grow);
                        rect(
                            window,
                            Bounds {
                                origin: pt(b, middle - 0.75, at(c.high, wick)),
                                size: size(px(1.5), px((at(c.low, wick) - at(c.high, wick)).max(0.0))),
                            },
                            0.0,
                            color,
                        );
                        if grow > 0.0 {
                            rect(
                                window,
                                Bounds {
                                    origin: pt(b, middle - body / 2.0, top),
                                    size: size(px(body), px((bottom - top).max(1.5))),
                                },
                                radius.min(body / 2.0).min((bottom - top) / 2.0).max(0.0),
                                color,
                            );
                        }
                    }
                },
            )
        };

        let area_box = plot(&self.id, &store, &hover, move |x, _, w, _| column_at(x, w, count))
            .flex_1()
            .h(px(height))
            .child(drawing)
            .when_some(hovered.filter(|_| self.tooltip), |d, i| {
                let c = &candles[i];
                let color = if c.close >= c.open { up } else { down };
                let rows = [
                    ("Open", c.open),
                    ("High", c.high),
                    ("Low", c.low),
                    ("Close", c.close),
                ]
                .into_iter()
                .map(|(n, v)| (color, n.into(), fmt_num(v).into()))
                .collect();
                d.child(gliding_tooltip(
                    sub_id(&self.id, "tip"),
                    (i as f32 + 0.5) / count as f32,
                    tooltip_box(c.label.clone(), rows, &t),
                ))
            });

        let labels: Vec<SharedString> = candles.iter().map(|c| c.label.clone()).collect();
        div()
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(8.0))
            .child(view.probe())
            .child(
                div()
                    .flex()
                    .when(self.axis, |d| d.child(y_axis(scale, height, &t)))
                    .child(area_box),
            )
            .when(self.axis, |d| d.child(x_axis(&labels, 36.0, &t)))
    }
}

// ---------------------------------------------------------------------------
// Funnel and treemap
// ---------------------------------------------------------------------------

/// Stages that narrow, with the share kept from the first.
#[derive(IntoElement)]
pub struct FunnelChart {
    id: ElementId,
    stages: Vec<(SharedString, f32)>,
    motion: Option<Motion>,
    colors: Vec<Hsla>,
    width: f32,
    stage_height: f32,
    gap: f32,
    legend: bool,
    values: bool,
}

setters!(FunnelChart {
    width: f32,
    stage_height: f32,
    gap: f32,
    /// The stage names beside the shape.
    legend: bool,
    /// Numbers and percentages beside the names.
    values: bool,
});

impl FunnelChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        FunnelChart {
            id: id.into(),
            stages: Vec::new(),
            motion: None,
            colors: Vec::new(),
            width: 260.0,
            stage_height: 40.0,
            gap: 2.0,
            legend: true,
            values: true,
        }
    }

    pub fn stage(mut self, label: impl Into<SharedString>, value: f32) -> Self {
        self.stages.push((label.into(), value.max(0.0)));
        self
    }
}

impl RenderOnce for FunnelChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let hover: Entity<Option<usize>> = hover_state(&self.id, window, cx);
        let focus = focus_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let n = self.stages.len();
        let active = hover.read(cx).or(*focus.read(cx)).filter(|i| *i < n);
        let strength = emphasis(&self.id, n, active, window, cx);
        let values = tween(
            sub_id(&self.id, "data"),
            self.stages.iter().map(|s| s.1).collect(),
            how.duration_ms,
            how.easing,
            window,
            cx,
        );
        let max = values.iter().fold(0.0f32, |m, v| m.max(*v)).max(0.0001);
        let shares: Vec<f32> = values.iter().map(|v| v / max).collect();
        let colors: Vec<Hsla> = (0..n).map(|i| palette(&self.colors, i, &t)).collect();
        let (row, gap, width) = (self.stage_height, self.gap, self.width);
        let height = row * n as f32;
        let first = self.stages.first().map_or(1.0, |s| s.1).max(0.0001);

        let drawing = {
            let (colors, strength) = (colors.clone(), strength.clone());
            stage(&view, Timing::new(how, n), move |beat, b, window, _| {
                let w = dims(b).0;
                for i in 0..shares.len() {
                    let grow = beat.grow(i).max(0.0);
                    if grow <= 0.0 {
                        continue;
                    }
                    let wide = if active == Some(i) { 1.04 } else { 1.0 };
                    let top = shares[i] * w * 0.96 * grow * wide;
                    let next = shares.get(i + 1).copied().unwrap_or(shares[i] * 0.8);
                    let bottom = next * w * 0.96 * grow * wide;
                    // Each stage drops into its place as it widens.
                    let drop = if beat.entrance() == Entrance::Fade {
                        0.0
                    } else {
                        (1.0 - grow.min(1.0)) * -row * 0.6
                    };
                    let y = row * i as f32 + drop;
                    polygon(
                        window,
                        &[
                            pt(b, (w - top) / 2.0, y + gap / 2.0),
                            pt(b, (w + top) / 2.0, y + gap / 2.0),
                            pt(b, (w + bottom) / 2.0, y + row - gap / 2.0),
                            pt(b, (w - bottom) / 2.0, y + row - gap / 2.0),
                        ],
                        colors[i].opacity(beat.item(i).clamp(0.0, 1.0) * strength[i]),
                    );
                }
            })
        };

        let shape = plot(&self.id, &store, &hover, move |_, y, _, _| {
            let i = (y / row.max(1.0)).floor();
            (i >= 0.0 && (i as usize) < n).then_some(i as usize)
        })
        .flex_none()
        .w(px(width))
        .h(px(height))
        .child(drawing);

        let show_values = self.values;
        let timing = Timing::new(how, n);
        let shown = view.shown;
        let mut key = div().flex().flex_col();
        for (i, (label, value)) in self.stages.into_iter().enumerate() {
            let focus = focus.clone();
            let muted = t.fg_muted;
            key = key.child(
                div()
                    .id(sub_id(&self.id, format!("key-{i}")))
                    .h(px(row))
                    .opacity(0.3 + 0.7 * strength[i])
                    .on_hover(move |inside, _, cx| {
                        let next = inside.then_some(i);
                        if *inside || *focus.read(cx) == Some(i) {
                            update(&focus, cx, |f| *f = next);
                        }
                    })
                    .child(div().relative().h_full().with_animation(
                        sub_id(&view.key, i),
                        timing.animation(),
                        move |d, clock| {
                            let beat = timing.beat(clock, shown);
                            beat.how_row(d, i)
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(div().w(px(90.0)).child(label.clone()))
                                .when(show_values, |d| {
                                    d.child(
                                        div()
                                            .w(px(56.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(fmt_num(value)),
                                    )
                                    .child(
                                        div()
                                            .text_color(muted)
                                            .child(format!("{:.0}%", value / first * 100.0)),
                                    )
                                })
                        },
                    )),
            );
        }

        div()
            .relative()
            .flex()
            .gap(px(20.0))
            .child(view.probe())
            .child(shape)
            .when(self.legend, |d| d.child(key))
    }
}

/// Lay `values` (largest first) into the rectangle so the tiles stay near square.
fn squarify(values: &[f32], mut x: f32, mut y: f32, mut w: f32, mut h: f32) -> Vec<[f32; 4]> {
    let total: f32 = values.iter().sum();
    let mut out = Vec::with_capacity(values.len());
    if total <= 0.0 || w <= 0.0 || h <= 0.0 {
        return out;
    }
    let scale = w * h / total;
    let areas: Vec<f32> = values.iter().map(|v| v * scale).collect();
    let worst = |row: &[f32], side: f32| {
        let sum: f32 = row.iter().sum();
        row.iter().fold(0.0f32, |m, a| {
            let ratio = (side * side * a) / (sum * sum);
            m.max(ratio.max(1.0 / ratio))
        })
    };
    let mut start = 0;
    while start < areas.len() {
        let side = w.min(h).max(0.001);
        let mut end = start + 1;
        while end < areas.len() && worst(&areas[start..end + 1], side) <= worst(&areas[start..end], side) {
            end += 1;
        }
        let sum: f32 = areas[start..end].iter().sum();
        let thick = sum / side;
        let mut along = 0.0;
        for a in &areas[start..end] {
            let len = a / thick.max(0.001);
            if w >= h {
                out.push([x, y + along, thick, len]);
            } else {
                out.push([x + along, y, len, thick]);
            }
            along += len;
        }
        if w >= h {
            x += thick;
            w -= thick;
        } else {
            y += thick;
            h -= thick;
        }
        start = end;
    }
    out
}

/// Nested share shown as tiles sized by value.
#[derive(IntoElement)]
pub struct Treemap {
    id: ElementId,
    items: Vec<(SharedString, f32)>,
    motion: Option<Motion>,
    colors: Vec<Hsla>,
    height: f32,
    radius: f32,
    gap: f32,
    values: bool,
    tooltip: bool,
}

setters!(Treemap {
    height: f32,
    radius: f32,
    /// Pixels between tiles.
    gap: f32,
    values: bool,
    /// Show the share of the pointed tile.
    tooltip: bool,
});

impl Treemap {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Treemap {
            id: id.into(),
            items: Vec::new(),
            motion: None,
            colors: Vec::new(),
            height: 240.0,
            radius: 8.0,
            gap: 3.0,
            values: true,
            tooltip: true,
        }
    }

    pub fn item(mut self, label: impl Into<SharedString>, value: f32) -> Self {
        if value > 0.0 {
            self.items.push((label.into(), value));
        }
        self
    }
}

impl RenderOnce for Treemap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let focus = focus_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let measured = f32::from(store.read(cx).0.size.width);
        let width = if measured > 0.0 { measured } else { 600.0 };
        let n = self.items.len();
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| self.items[b].1.total_cmp(&self.items[a].1));
        let sorted: Vec<f32> = order.iter().map(|&i| self.items[i].1).collect();
        // Tiles are kept in the order given, so each one glides to its new place.
        let mut tiles = vec![0.0; n * 4];
        for (&i, tile) in order.iter().zip(squarify(&sorted, 0.0, 0.0, width, self.height)) {
            tiles[i * 4..i * 4 + 4].copy_from_slice(&tile);
        }
        let tiles = tween(
            // A new id once measured, so the first real layout does not glide from a guess.
            sub_id(&self.id, format!("data-{}", measured > 0.0)),
            tiles,
            how.duration_ms,
            how.easing,
            window,
            cx,
        );
        let mut rank = vec![0; n];
        for (r, &i) in order.iter().enumerate() {
            rank[i] = r;
        }
        let active = focus.read(cx).filter(|i| *i < n);
        let strength = emphasis(&self.id, n, active, window, cx);
        let colors: Vec<Hsla> = (0..n).map(|i| palette(&self.colors, rank[i], &t)).collect();
        let total: f32 = sorted.iter().sum::<f32>().max(0.0001);
        let (radius, gap, show_values, tooltip) = (self.radius, self.gap, self.values, self.tooltip);
        let ink = t.accent_fg;
        let timing = Timing::new(how, n);
        let shown = view.shown;
        let items = Rc::new(self.items);
        let id = self.id.clone();
        let hover = focus.clone();

        let drawing = div().relative().size_full().with_animation(
            view.key.clone(),
            timing.animation(),
            move |d, clock| {
                let beat = timing.beat(clock, shown);
                let mut d = beat.frame(d);
                for (i, (label, value)) in items.iter().enumerate() {
                    let [x, y, w, h] = [tiles[i * 4], tiles[i * 4 + 1], tiles[i * 4 + 2], tiles[i * 4 + 3]];
                    let grow = match beat.entrance() {
                        Entrance::Wipe => 1.0,
                        _ => beat.grow(rank[i]),
                    };
                    let mut alpha = beat.item(rank[i]).clamp(0.0, 1.0);
                    if beat.entrance() == Entrance::Wipe {
                        alpha = beat.raw(beat.start(0) + 600.0 * x / width.max(1.0), 260.0);
                    }
                    let (gw, gh) = ((w * grow).max(0.0), (h * grow).max(0.0));
                    let hover = hover.clone();
                    let color = colors[i].opacity((if active == Some(i) { 1.0 } else { 0.82 }) * strength[i]);
                    d = d.child(
                        div()
                            .absolute()
                            .left(px(x + (w - gw) / 2.0))
                            .top(px(y + (h - gh) / 2.0))
                            .w(px(gw))
                            .h(px(gh))
                            .p(px(gap / 2.0))
                            .opacity(alpha)
                            .child(
                                div()
                                    .id(sub_id(&id, format!("tile-{i}")))
                                    .size_full()
                                    .rounded(px(radius))
                                    .bg(color)
                                    .text_color(ink)
                                    .overflow_hidden()
                                    .p(px(8.0))
                                    .on_hover(move |inside, _, cx| {
                                        let next = inside.then_some(i);
                                        if *inside || *hover.read(cx) == Some(i) {
                                            update(&hover, cx, |f| *f = next);
                                        }
                                    })
                                    .when(w > 46.0 && h > 36.0, |d| {
                                        let detail = if tooltip && active == Some(i) {
                                            format!("{} ({:.0}%)", fmt_num(*value), value / total * 100.0)
                                        } else {
                                            fmt_num(*value)
                                        };
                                        d.child(div().font_weight(FontWeight::SEMIBOLD).child(label.clone()))
                                            .when(show_values, |d| {
                                                d.child(div().text_size(px(11.0)).child(detail))
                                            })
                                    }),
                            ),
                    );
                }
                d
            },
        );

        div()
            .relative()
            .w_full()
            .h(px(self.height))
            .child(view.probe())
            .child(probe(&store))
            .child(drawing)
    }
}

// ---------------------------------------------------------------------------
// Sankey
// ---------------------------------------------------------------------------

/// Flows between named nodes, as wide as they are large. Hovering names a node or a flow.
///
/// Layout, drawing and hover are `gpui-component`'s `SankeyChart` (Apache-2.0), in the Glint
/// palette.
#[derive(IntoElement)]
pub struct SankeyDiagram {
    id: ElementId,
    nodes: Vec<SharedString>,
    links: Vec<(usize, usize, f64)>,
    colors: Vec<Hsla>,
    height: f32,
    node_width: f32,
    node_padding: f32,
    format: Option<Format>,
}

impl SankeyDiagram {
    /// An empty diagram.
    pub fn new(id: impl Into<ElementId>) -> Self {
        SankeyDiagram {
            id: id.into(),
            nodes: Vec::new(),
            links: Vec::new(),
            colors: Vec::new(),
            height: 260.0,
            node_width: 12.0,
            node_padding: 16.0,
            format: None,
        }
    }

    /// A flow of `value` from one named node to another. Nodes appear as they are first
    /// named. Flows must not run in a circle.
    pub fn link(mut self, from: impl Into<SharedString>, to: impl Into<SharedString>, value: f32) -> Self {
        let mut node = |name: SharedString| match self.nodes.iter().position(|n| *n == name) {
            Some(at) => at,
            None => {
                self.nodes.push(name);
                self.nodes.len() - 1
            }
        };
        let (from, to) = (node(from.into()), node(to.into()));
        if from != to && value > 0.0 {
            self.links.push((from, to, value as f64));
        }
        self
    }

    /// Node colours, taken in turn.
    pub fn colors(mut self, colors: impl IntoIterator<Item = Hsla>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }

    /// Height of the diagram.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Width of the node bars.
    pub fn node_width(mut self, width: f32) -> Self {
        self.node_width = width;
        self
    }

    /// Room between the nodes of a column.
    pub fn node_padding(mut self, padding: f32) -> Self {
        self.node_padding = padding;
        self
    }

    /// How a node's total reads above its name.
    pub fn format(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.format = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for SankeyDiagram {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let nodes: Vec<(SharedString, Hsla)> = self
            .nodes
            .into_iter()
            .enumerate()
            .map(|(i, name)| (name, palette(&self.colors, i, &t)))
            .collect();
        let format = self.format;
        let links = self.links.into_iter().map(|(a, b, v)| SankeyLink::new(a, b, v));
        let chart = SankeyChart::new(nodes, links)
            .id(self.id)
            .node_width(self.node_width)
            .node_padding(self.node_padding)
            .node_corner_radius(px(3.0))
            .node_color(|n: &(SharedString, Hsla)| n.1)
            .node_label(|n: &(SharedString, Hsla)| n.0.clone())
            .value_label(move |_, v| say(&format, v as f32).into())
            .tooltip_name(|n: &(SharedString, Hsla)| n.0.clone());
        div().w_full().h(px(self.height)).child(chart)
    }
}
