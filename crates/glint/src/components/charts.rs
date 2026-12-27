//! Charts that draw themselves in and answer to the pointer.
//!
//! Every chart takes an id, its data and a few builders. The draw-in plays once per id;
//! change the id to replay it.

use std::f32::consts::{PI, TAU};
use std::rc::Rc;

use gpui::{AnimationExt as _, Background, ContentMask, Div, MouseMoveEvent, PathBuilder, Stateful, fill};

use crate::overlay::{TriggerBounds, probe, trigger_bounds};
use crate::prelude::*;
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

const GRID_LINES: usize = 4;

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
}

fn legend(items: Vec<(Hsla, SharedString)>, t: &Theme) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(px(12.0))
        .text_size(px(11.0))
        .text_color(t.fg_muted)
        .children(items.into_iter().map(|(color, name)| {
            div()
                .flex()
                .items_center()
                .gap(px(5.0))
                .child(div().size(px(8.0)).rounded(px(2.0)).bg(color))
                .child(name)
        }))
}

fn y_axis(lo: f32, hi: f32, height: f32, t: &Theme) -> Div {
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
                .top(px(PAD + (height - PAD * 2.0) * f - 7.0))
                .child(fmt_num(hi - (hi - lo) * f)),
        );
    }
    axis
}

fn x_axis(labels: &[SharedString], inset: f32, t: &Theme) -> Div {
    let every = (labels.len() / 12).max(1);
    div()
        .flex()
        .pl(px(36.0 + inset))
        .pr(px(inset))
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

/// Room left above and below the plotted area.
const PAD: f32 = 8.0;

fn grid(window: &mut Window, b: Bounds<Pixels>, color: Hsla) {
    let (w, h) = dims(b);
    for i in 0..=GRID_LINES {
        let y = PAD + (h - PAD * 2.0) * i as f32 / GRID_LINES as f32;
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

/// The plot box: records its bounds and reports the pointer as `(x, y, width, height)`.
fn plot(
    id: &ElementId,
    store: &Entity<TriggerBounds>,
    hover: &Entity<Option<usize>>,
    pick: impl Fn(f32, f32, f32, f32) -> Option<usize> + 'static,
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
                update(&leave, cx, |v| *v = None);
            }
        })
}

fn hover_state(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<Option<usize>> {
    keyed(sub_id(id, "hover"), window, cx, || None::<usize>)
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

fn series_color(series: &Series, ix: usize, t: &Theme) -> Hsla {
    series.color.unwrap_or_else(|| t.series(ix))
}

fn owned<T: Into<SharedString>>(items: impl IntoIterator<Item = T>) -> Vec<SharedString> {
    items.into_iter().map(Into::into).collect()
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
    height: f32,
    area: bool,
    smooth: bool,
    dots: bool,
}

impl LineChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        LineChart {
            id: id.into(),
            labels: Vec::new(),
            series: Vec::new(),
            height: 200.0,
            area: false,
            smooth: true,
            dots: false,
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

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn area(mut self, area: bool) -> Self {
        self.area = area;
        self
    }

    pub fn smooth(mut self, smooth: bool) -> Self {
        self.smooth = smooth;
        self
    }

    pub fn dots(mut self, dots: bool) -> Self {
        self.dots = dots;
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
fn trace(path: &mut PathBuilder, points: &[Point<Pixels>], smooth: bool) {
    for i in 1..points.len() {
        let (p1, p2) = (points[i - 1], points[i]);
        if !smooth {
            path.line_to(p2);
            continue;
        }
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

impl RenderOnce for LineChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let hover = hover_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let count = self
            .series
            .iter()
            .map(|s| s.values.len())
            .max()
            .unwrap_or(0)
            .max(self.labels.len());
        let values = self.series.iter().flat_map(|s| s.values.iter().copied());
        let (lo, hi) = if self.area {
            zero_range(values)
        } else {
            tight_range(values)
        };
        let hovered = hover.read(cx).filter(|i| *i < count);

        // Points sit in the middle of equal columns, matching the x labels.
        let fx = move |i: usize| (i as f32 + 0.5) / count.max(1) as f32;
        let colors: Vec<Hsla> = self
            .series
            .iter()
            .enumerate()
            .map(|(i, s)| series_color(s, i, &t))
            .collect();
        let data: Rc<Vec<Series>> = Rc::new(self.series);
        let (height, area, smooth, dots) = (self.height, self.area, self.smooth, self.dots);
        let (grid_color, surface, guide) = (t.border, t.surface, t.border_strong);

        let drawing = {
            let data = data.clone();
            let colors = colors.clone();
            div().size_full().with_animation(
                sub_id(&self.id, "draw"),
                motion::once(1100),
                move |d, progress| {
                    let data = data.clone();
                    let colors = colors.clone();
                    d.child(canvas_of(move |b, window, _| {
                        let (w, h) = dims(b);
                        let y = |v: f32| PAD + (h - PAD * 2.0) * (1.0 - (v - lo) / (hi - lo));
                        grid(window, b, grid_color);
                        if let Some(i) = hovered {
                            rect(
                                window,
                                Bounds {
                                    origin: pt(b, fx(i) * w, PAD),
                                    size: size(px(1.0), px(h - PAD * 2.0)),
                                },
                                0.0,
                                guide,
                            );
                        }
                        let reveal = Bounds {
                            origin: b.origin,
                            size: size(px(w * progress), b.size.height),
                        };
                        window.with_content_mask(Some(ContentMask { bounds: reveal }), |window| {
                            for (s, series) in data.iter().enumerate() {
                                let points: Vec<_> = series
                                    .values
                                    .iter()
                                    .enumerate()
                                    .map(|(i, v)| pt(b, fx(i) * w, y(*v)))
                                    .collect();
                                if points.len() < 2 {
                                    continue;
                                }
                                if area {
                                    let base = b.origin.y + px(y(lo.max(0.0)));
                                    let mut path = PathBuilder::fill();
                                    path.move_to(point(points[0].x, base));
                                    path.line_to(points[0]);
                                    trace(&mut path, &points, smooth);
                                    path.line_to(point(points[points.len() - 1].x, base));
                                    path.close();
                                    if let Ok(path) = path.build() {
                                        window.paint_path(
                                            path,
                                            linear_gradient(
                                                180.0,
                                                linear_color_stop(colors[s].opacity(0.34), 0.0),
                                                linear_color_stop(colors[s].opacity(0.02), 1.0),
                                            ),
                                        );
                                    }
                                }
                                let mut path = PathBuilder::stroke(px(2.0));
                                path.move_to(points[0]);
                                trace(&mut path, &points, smooth);
                                if let Ok(path) = path.build() {
                                    window.paint_path(path, colors[s]);
                                }
                                if dots {
                                    for p in &points {
                                        disc(window, *p, 3.5, colors[s]);
                                        disc(window, *p, 1.8, surface);
                                    }
                                }
                            }
                        });
                        if let Some(i) = hovered {
                            for (s, series) in data.iter().enumerate() {
                                if let Some(v) = series.values.get(i) {
                                    let p = pt(b, fx(i) * w, y(*v));
                                    disc(window, p, 6.0, colors[s].opacity(0.3));
                                    disc(window, p, 3.5, colors[s]);
                                }
                            }
                        }
                    }))
                },
            )
        };

        let area_box = plot(&self.id, &store, &hover, move |x, _, w, _| {
            if count == 0 || w <= 0.0 {
                None
            } else {
                Some(((x / w * count as f32).floor().max(0.0) as usize).min(count - 1))
            }
        })
        .flex_1()
        .h(px(height))
        .child(drawing)
        .when_some(hovered, |d, i| {
            let rows = data
                .iter()
                .enumerate()
                .filter_map(|(s, series)| {
                    let v = series.values.get(i)?;
                    Some((colors[s], series.name.clone(), fmt_num(*v).into()))
                })
                .collect();
            let title = self.labels.get(i).cloned().unwrap_or_default();
            d.child(gliding_tooltip(
                sub_id(&self.id, "tip"),
                fx(i),
                tooltip_box(title, rows, &t),
            ))
        });

        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(8.0))
            .child(div().flex().child(y_axis(lo, hi, height, &t)).child(area_box))
            .child(x_axis(&self.labels, 0.0, &t))
            .when(data.len() > 1, |d| {
                d.child(legend(
                    data.iter()
                        .enumerate()
                        .map(|(i, s)| (colors[i], s.name.clone()))
                        .collect(),
                    &t,
                ))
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
    height: f32,
    stacked: bool,
}

/// A [`BarChart`] with its series piled up.
pub struct StackedBar;

impl StackedBar {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(id: impl Into<ElementId>) -> BarChart {
        BarChart::new(id).stacked(true)
    }
}

impl BarChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        BarChart {
            id: id.into(),
            labels: Vec::new(),
            series: Vec::new(),
            height: 200.0,
            stacked: false,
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

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn stacked(mut self, stacked: bool) -> Self {
        self.stacked = stacked;
        self
    }
}

impl RenderOnce for BarChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let hover = hover_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let count = self
            .series
            .iter()
            .map(|s| s.values.len())
            .max()
            .unwrap_or(0)
            .max(self.labels.len());
        let stacked = self.stacked;
        let (lo, hi) = if stacked {
            // Stacks only add up positive values.
            zero_range((0..count).map(|i| {
                self.series
                    .iter()
                    .filter_map(|s| s.values.get(i))
                    .map(|v| v.max(0.0))
                    .sum()
            }))
        } else {
            zero_range(self.series.iter().flat_map(|s| s.values.iter().copied()))
        };
        let hovered = hover.read(cx).filter(|i| *i < count);
        let colors: Vec<Hsla> = self
            .series
            .iter()
            .enumerate()
            .map(|(i, s)| series_color(s, i, &t))
            .collect();
        let data: Rc<Vec<Series>> = Rc::new(self.series);
        let height = self.height;
        let (grid_color, shade) = (t.border, t.fg.opacity(0.06));

        let drawing = {
            let data = data.clone();
            let colors = colors.clone();
            div().size_full().with_animation(
                sub_id(&self.id, "draw"),
                motion::linear(900),
                move |d, progress| {
                    let data = data.clone();
                    let colors = colors.clone();
                    d.child(canvas_of(move |b, window, _| {
                        let (w, h) = dims(b);
                        let y = |v: f32| PAD + (h - PAD * 2.0) * (1.0 - (v - lo) / (hi - lo));
                        grid(window, b, grid_color);
                        let column = w / count.max(1) as f32;
                        if let Some(i) = hovered {
                            rect(
                                window,
                                Bounds {
                                    origin: pt(b, column * i as f32 + 2.0, PAD),
                                    size: size(px(column - 4.0), px(h - PAD * 2.0)),
                                },
                                6.0,
                                shade,
                            );
                        }
                        let group = column * 0.68;
                        let lanes = if stacked { 1 } else { data.len().max(1) };
                        let bar = ((group - 2.0 * (lanes as f32 - 1.0)) / lanes as f32).max(1.0);
                        for i in 0..count {
                            let grow = motion::stagger(progress, i, count);
                            let left = column * i as f32 + (column - group) / 2.0;
                            let mut total = 0.0;
                            for (s, series) in data.iter().enumerate() {
                                let Some(&v) = series.values.get(i) else {
                                    continue;
                                };
                                let (from, to, x) = if stacked {
                                    let from = total;
                                    total += v.max(0.0);
                                    (from, total, left)
                                } else {
                                    (0.0, v, left + (bar + 2.0) * s as f32)
                                };
                                let top = y(from.max(to) * grow);
                                let bottom = y(from.min(to) * grow);
                                let radius = if stacked { 2.0 } else { 4.0f32.min(bar / 2.0) };
                                rect(
                                    window,
                                    Bounds {
                                        origin: pt(b, x, top),
                                        size: size(px(bar), px((bottom - top).max(0.0))),
                                    },
                                    radius.min((bottom - top) / 2.0).max(0.0),
                                    colors[s],
                                );
                            }
                        }
                    }))
                },
            )
        };

        let area_box = plot(&self.id, &store, &hover, move |x, _, w, _| {
            if count == 0 || w <= 0.0 {
                None
            } else {
                Some(((x / w * count as f32).floor().max(0.0) as usize).min(count - 1))
            }
        })
        .flex_1()
        .h(px(height))
        .child(drawing)
        .when_some(hovered, |d, i| {
            let rows = data
                .iter()
                .enumerate()
                .filter_map(|(s, series)| {
                    let v = series.values.get(i)?;
                    Some((colors[s], series.name.clone(), fmt_num(*v).into()))
                })
                .collect();
            let title = self.labels.get(i).cloned().unwrap_or_default();
            d.child(gliding_tooltip(
                sub_id(&self.id, "tip"),
                (i as f32 + 0.5) / count as f32,
                tooltip_box(title, rows, &t),
            ))
        });

        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(8.0))
            .child(div().flex().child(y_axis(lo, hi, height, &t)).child(area_box))
            .child(x_axis(&self.labels, 0.0, &t))
            .when(data.len() > 1, |d| {
                d.child(legend(
                    data.iter()
                        .enumerate()
                        .map(|(i, s)| (colors[i], s.name.clone()))
                        .collect(),
                    &t,
                ))
            })
    }
}

/// Horizontal labelled bars, a ranking.
#[derive(IntoElement)]
pub struct BarsList {
    id: ElementId,
    items: Vec<(SharedString, f32)>,
    tone: Tone,
}

impl BarsList {
    pub fn new(id: impl Into<ElementId>) -> Self {
        BarsList {
            id: id.into(),
            items: Vec::new(),
            tone: Tone::Accent,
        }
    }

    pub fn item(mut self, label: impl Into<SharedString>, value: f32) -> Self {
        self.items.push((label.into(), value));
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

impl RenderOnce for BarsList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let max = self.items.iter().fold(0.0f32, |m, (_, v)| m.max(*v)).max(0.0001);
        let color = t.soft(self.tone);
        let id = self.id.clone();
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .w_full()
            .gap(px(6.0))
            .children(
                self.items
                    .into_iter()
                    .enumerate()
                    .map(move |(i, (label, value))| {
                        let share = (value / max).clamp(0.0, 1.0);
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .relative()
                                    .flex_1()
                                    .h(px(30.0))
                                    .child(div().absolute().top_0().bottom_0().left_0().with_spring(
                                        sub_id(&id, format!("bar-{i}")),
                                        motion::spring(motion::GENTLE, share).from(0.0),
                                        move |d, v| d.w(relative(v.max(0.0))).rounded(px(6.0)).bg(color),
                                    ))
                                    .child(
                                        div()
                                            .relative()
                                            .h_full()
                                            .flex()
                                            .items_center()
                                            .px(px(10.0))
                                            .child(label),
                                    ),
                            )
                            .child(
                                div()
                                    .w(px(56.0))
                                    .flex()
                                    .justify_end()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(fmt_num(value)),
                            )
                    }),
            )
    }
}

// ---------------------------------------------------------------------------
// Donut and pie
// ---------------------------------------------------------------------------

/// Parts of a whole. Hovering a slice pops it out and names it in the middle.
#[derive(IntoElement)]
pub struct DonutChart {
    id: ElementId,
    slices: Vec<(SharedString, f32)>,
    diameter: f32,
    /// Hole radius as a share of the outer radius.
    hole: f32,
    center_label: SharedString,
}

/// A [`DonutChart`] without the hole.
pub struct PieChart;

impl PieChart {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(id: impl Into<ElementId>) -> DonutChart {
        DonutChart::new(id).hole(0.0)
    }
}

impl DonutChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        DonutChart {
            id: id.into(),
            slices: Vec::new(),
            diameter: 180.0,
            hole: 0.66,
            center_label: "Total".into(),
        }
    }

    pub fn slice(mut self, label: impl Into<SharedString>, value: f32) -> Self {
        self.slices.push((label.into(), value.max(0.0)));
        self
    }

    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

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
        let hover = hover_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let hovered = hover.read(cx).filter(|i| *i < self.slices.len());
        let total: f32 = self.slices.iter().map(|s| s.1).sum::<f32>().max(0.0001);
        let mut at = 0.0;
        let angles: Rc<Vec<(f32, f32)>> = Rc::new(
            self.slices
                .iter()
                .map(|(_, v)| {
                    let from = at;
                    at += v / total * TAU;
                    (from, at)
                })
                .collect(),
        );
        let colors: Vec<Hsla> = (0..self.slices.len()).map(|i| t.series(i)).collect();
        let (diameter, hole) = (self.diameter, self.hole);
        let outer = diameter / 2.0 - 6.0;
        let surface = t.surface;

        let drawing = {
            let angles = angles.clone();
            let colors = colors.clone();
            let pop_id = sub_id(&self.id, format!("pop-{hovered:?}"));
            div()
                .size_full()
                .with_animation(sub_id(&self.id, "draw"), motion::once(1000), move |d, sweep| {
                    let angles = angles.clone();
                    let colors = colors.clone();
                    d.child(div().size_full().with_animation(
                        pop_id.clone(),
                        motion::once(220),
                        move |d, pop| {
                            let angles = angles.clone();
                            let colors = colors.clone();
                            d.child(canvas_of(move |b, window, _| {
                                let c = b.center();
                                let limit = sweep * TAU;
                                for (i, (from, to)) in angles.iter().enumerate() {
                                    let extra = if hovered == Some(i) { 6.0 * pop } else { 0.0 };
                                    sector(
                                        window,
                                        c,
                                        (outer * hole, outer + extra),
                                        (from.min(limit), to.min(limit)),
                                        colors[i],
                                    );
                                }
                                // Thin gaps between neighbours.
                                if angles.len() > 1 {
                                    for (from, _) in angles.iter().filter(|a| a.0 <= limit) {
                                        line(
                                            window,
                                            &[polar(c, outer * hole, *from), polar(c, outer + 7.0, *from)],
                                            2.0,
                                            surface,
                                        );
                                    }
                                }
                            }))
                        },
                    ))
                })
        };

        let pick_angles = angles.clone();
        let ring = plot(&self.id, &store, &hover, move |x, y, w, h| {
            let (dx, dy) = (x - w / 2.0, y - h / 2.0);
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < outer * hole || dist > outer + 6.0 {
                return None;
            }
            let angle = dx.atan2(-dy).rem_euclid(TAU);
            pick_angles
                .iter()
                .position(|(from, to)| angle >= *from && angle < *to)
        })
        .flex_none()
        .size(px(diameter))
        .child(drawing)
        .when(hole > 0.4, |d| {
            let (label, value) = match hovered {
                Some(i) => (self.slices[i].0.clone(), self.slices[i].1),
                None => (self.center_label.clone(), self.slices.iter().map(|s| s.1).sum()),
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
                            .child(fmt_num(value)),
                    )
                    .child(div().text_size(px(11.0)).text_color(t.fg_muted).child(label)),
            )
        });

        let mut key = div().flex().flex_col().gap(px(6.0)).text_size(px(12.0));
        for (i, (label, value)) in self.slices.iter().enumerate() {
            key = key.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .when(hovered.is_some_and(|h| h != i), |d| d.opacity(0.45))
                    .child(div().size(px(9.0)).rounded(px(3.0)).bg(colors[i]))
                    .child(div().w(px(90.0)).child(label.clone()))
                    .child(
                        div()
                            .text_color(t.fg_muted)
                            .child(format!("{:.0}%", value / total * 100.0)),
                    ),
            );
        }

        div().flex().items_center().gap(px(20.0)).child(ring).child(key)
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
    diameter: f32,
    max: Option<f32>,
}

impl RadarChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        RadarChart {
            id: id.into(),
            axes: Vec::new(),
            series: Vec::new(),
            diameter: 220.0,
            max: None,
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

    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = Some(max);
        self
    }
}

impl RenderOnce for RadarChart {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let n = self.axes.len();
        let max = self
            .max
            .unwrap_or_else(|| zero_range(self.series.iter().flat_map(|s| s.values.iter().copied())).1)
            .max(0.0001);
        let colors: Vec<Hsla> = self
            .series
            .iter()
            .enumerate()
            .map(|(i, s)| series_color(s, i, &t))
            .collect();
        let data = Rc::new(self.series);
        let diameter = self.diameter;
        let (margin_x, margin_y) = (64.0, 20.0);
        let r = diameter / 2.0;
        let grid_color = t.border;

        let drawing = {
            let data = data.clone();
            let colors = colors.clone();
            div()
                .size_full()
                .with_animation(sub_id(&self.id, "draw"), motion::once(900), move |d, grow| {
                    let data = data.clone();
                    let colors = colors.clone();
                    d.child(canvas_of(move |b, window, _| {
                        if n < 3 {
                            return;
                        }
                        let c = b.center();
                        let angle = |i: usize| i as f32 / n as f32 * TAU;
                        for level in 1..=4 {
                            let mut ring: Vec<_> = (0..n)
                                .map(|i| polar(c, r * level as f32 / 4.0, angle(i)))
                                .collect();
                            ring.push(ring[0]);
                            line(window, &ring, 1.0, grid_color);
                        }
                        for i in 0..n {
                            line(window, &[c, polar(c, r, angle(i))], 1.0, grid_color);
                        }
                        for (s, series) in data.iter().enumerate() {
                            let mut shape: Vec<_> = (0..n)
                                .map(|i| {
                                    let v = series.values.get(i).copied().unwrap_or(0.0);
                                    polar(c, r * (v / max).clamp(0.0, 1.0) * grow, angle(i))
                                })
                                .collect();
                            polygon(window, &shape, colors[s].opacity(0.22));
                            for p in &shape {
                                disc(window, *p, 3.0, colors[s]);
                            }
                            shape.push(shape[0]);
                            line(window, &shape, 2.0, colors[s]);
                        }
                    }))
                })
        };

        let (width, height) = (diameter + margin_x * 2.0, diameter + margin_y * 2.0);
        let mut stage = div().relative().w(px(width)).h(px(height)).child(drawing);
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
                .text_color(t.fg_muted)
                .whitespace_nowrap();
            let label = if a.sin() > 0.2 {
                label.left(px(x)).justify_start()
            } else if a.sin() < -0.2 {
                label.left(px(x - 70.0)).justify_end()
            } else {
                label.left(px(x - 35.0)).justify_center()
            };
            stage = stage.child(label.child(name.clone()));
        }

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .child(stage)
            .when(data.len() > 1, |d| {
                d.child(legend(
                    data.iter()
                        .enumerate()
                        .map(|(i, s)| (colors[i], s.name.clone()))
                        .collect(),
                    &t,
                ))
            })
    }
}

/// Concentric progress arcs, one per item, against a shared maximum.
#[derive(IntoElement)]
pub struct RadialBar {
    id: ElementId,
    items: Vec<(SharedString, f32)>,
    max: f32,
    diameter: f32,
}

impl RadialBar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        RadialBar {
            id: id.into(),
            items: Vec::new(),
            max: 100.0,
            diameter: 180.0,
        }
    }

    pub fn item(mut self, label: impl Into<SharedString>, value: f32) -> Self {
        self.items.push((label.into(), value));
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }
}

impl RenderOnce for RadialBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let max = self.max.max(0.0001);
        let shares: Rc<Vec<f32>> = Rc::new(
            self.items
                .iter()
                .map(|(_, v)| (v / max).clamp(0.0, 1.0))
                .collect(),
        );
        let colors: Rc<Vec<Hsla>> = Rc::new((0..self.items.len()).map(|i| t.series(i)).collect());
        let diameter = self.diameter;
        let track = t.surface_raised;

        let drawing = {
            let colors = colors.clone();
            div().size(px(diameter)).with_animation(
                sub_id(&self.id, "draw"),
                motion::once(1100),
                move |d, grow| {
                    let shares = shares.clone();
                    let colors = colors.clone();
                    d.child(canvas_of(move |b, window, _| {
                        let c = b.center();
                        let outer = diameter / 2.0;
                        let step = (outer * 0.75 / shares.len().max(1) as f32).min(22.0);
                        let width = step * 0.68;
                        for (i, share) in shares.iter().enumerate() {
                            let r = outer - width / 2.0 - step * i as f32;
                            sector(window, c, (r - width / 2.0, r + width / 2.0), (0.0, TAU), track);
                            round_arc(window, c, r, width, (0.0, share * grow * TAU * 0.999), colors[i]);
                        }
                    }))
                },
            )
        };

        let key = legend(
            self.items
                .iter()
                .enumerate()
                .map(|(i, (l, v))| (colors[i], format!("{l}  {}", fmt_num(*v)).into()))
                .collect(),
            &t,
        )
        .flex_col();

        div()
            .flex()
            .items_center()
            .gap(px(20.0))
            .child(drawing)
            .child(key)
    }
}

/// A dial with a needle that springs to its value.
#[derive(IntoElement)]
pub struct Gauge {
    id: ElementId,
    value: f32,
    min: f32,
    max: f32,
    diameter: f32,
    label: SharedString,
    /// `(upper bound, tone)`, in rising order.
    zones: Vec<(f32, Tone)>,
}

impl Gauge {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Gauge {
            id: id.into(),
            value: 0.0,
            min: 0.0,
            max: 100.0,
            diameter: 180.0,
            label: SharedString::default(),
            zones: Vec::new(),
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

    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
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
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let span = (self.max - self.min).max(0.0001);
        let share = ((self.value - self.min) / span).clamp(0.0, 1.0);
        let zones: Vec<(f32, Hsla)> = self
            .zones
            .iter()
            .map(|(upper, tone)| (((upper - self.min) / span).clamp(0.0, 1.0), t.tone(*tone)))
            .collect();
        let diameter = self.diameter;
        let (track, ink, accent) = (t.surface_raised, t.fg, t.accent);
        const START: f32 = -0.75 * PI;
        const SWEEP: f32 = 1.5 * PI;

        div()
            .relative()
            .size(px(diameter))
            .child(div().size_full().with_spring(
                self.id,
                motion::spring(motion::BOUNCY, share).from(0.0),
                move |d, v| {
                    d.child(canvas_of(move |b, window, _| {
                        let c = b.center();
                        let width = diameter * 0.075;
                        let r = diameter / 2.0 - width;
                        let v = v.clamp(0.0, 1.0);
                        round_arc(window, c, r, width, (START, START + SWEEP), track);
                        let mut color = accent;
                        let mut from = 0.0;
                        for (upper, tone) in &zones {
                            sector(
                                window,
                                c,
                                (r - width * 1.15, r - width * 0.8),
                                (START + SWEEP * from, START + SWEEP * upper),
                                *tone,
                            );
                            if v > from {
                                color = *tone;
                            }
                            from = *upper;
                        }
                        round_arc(window, c, r, width, (START, START + SWEEP * v), color);
                        let angle = START + SWEEP * v;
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
                    }))
                },
            ))
            .child(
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
                            .child(fmt_num(self.value)),
                    )
                    .child(div().text_size(px(11.0)).text_color(t.fg_muted).child(self.label)),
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
    width: f32,
    height: f32,
    tone: Tone,
    area: bool,
}

impl Sparkline {
    pub fn new(id: impl Into<ElementId>, values: impl Into<Vec<f32>>) -> Self {
        Sparkline {
            id: id.into(),
            values: values.into(),
            width: 120.0,
            height: 32.0,
            tone: Tone::Accent,
            area: false,
        }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn area(mut self, area: bool) -> Self {
        self.area = area;
        self
    }
}

impl RenderOnce for Sparkline {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = cx.theme().tone(self.tone);
        let values = Rc::new(self.values);
        let area = self.area;
        div()
            .flex_none()
            .w(px(self.width))
            .h(px(self.height))
            .with_animation(self.id, motion::once(900), move |d, progress| {
                let values = values.clone();
                d.child(canvas_of(move |b, window, _| {
                    let (w, h) = dims(b);
                    let n = values.len();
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
                                3.0 + (w - 6.0) * i as f32 / (n - 1) as f32,
                                3.0 + (h - 6.0) * (1.0 - (v - lo) / (hi - lo)),
                            )
                        })
                        .collect();
                    // Draw up to the moving tip.
                    let reach = progress * (n - 1) as f32;
                    let whole = (reach.floor() as usize).min(n - 1);
                    let mut shown = points[..=whole].to_vec();
                    if whole + 1 < n {
                        let f = reach - whole as f32;
                        let (a, z) = (points[whole], points[whole + 1]);
                        shown.push(point(a.x + (z.x - a.x) * f, a.y + (z.y - a.y) * f));
                    }
                    let tip = shown[shown.len() - 1];
                    if area {
                        let mut under = shown.clone();
                        under.push(point(tip.x, b.origin.y + b.size.height));
                        under.push(point(shown[0].x, b.origin.y + b.size.height));
                        polygon(window, &under, color.opacity(0.16));
                    }
                    line(window, &shown, 1.75, color);
                    disc(window, tip, 2.75, color);
                }))
            })
    }
}

/// Points on two number axes.
#[derive(IntoElement)]
pub struct ScatterChart {
    id: ElementId,
    groups: Vec<(SharedString, Vec<(f32, f32)>)>,
    height: f32,
}

impl ScatterChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ScatterChart {
            id: id.into(),
            groups: Vec::new(),
            height: 220.0,
        }
    }

    pub fn group(mut self, name: impl Into<SharedString>, points: impl Into<Vec<(f32, f32)>>) -> Self {
        self.groups.push((name.into(), points.into()));
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

impl RenderOnce for ScatterChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let hover = hover_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let (x_lo, x_hi) = tight_range(self.groups.iter().flat_map(|g| g.1.iter().map(|p| p.0)));
        let (y_lo, y_hi) = tight_range(self.groups.iter().flat_map(|g| g.1.iter().map(|p| p.1)));
        // `(group, x share, y share, x, y)` for every point.
        let all: Rc<Vec<(usize, f32, f32, f32, f32)>> = Rc::new(
            self.groups
                .iter()
                .enumerate()
                .flat_map(|(g, (_, points))| {
                    points
                        .iter()
                        .map(move |&(x, y)| (g, (x - x_lo) / (x_hi - x_lo), (y - y_lo) / (y_hi - y_lo), x, y))
                })
                .collect(),
        );
        let hovered = hover.read(cx).filter(|i| *i < all.len());
        let colors: Vec<Hsla> = (0..self.groups.len()).map(|i| t.series(i)).collect();
        let height = self.height;
        let grid_color = t.border;

        let drawing = {
            let all = all.clone();
            let colors = colors.clone();
            div().size_full().with_animation(
                sub_id(&self.id, "draw"),
                motion::linear(900),
                move |d, progress| {
                    let all = all.clone();
                    let colors = colors.clone();
                    d.child(canvas_of(move |b, window, _| {
                        let (w, h) = dims(b);
                        grid(window, b, grid_color);
                        for (i, &(g, fx, fy, ..)) in all.iter().enumerate() {
                            let grow = motion::stagger(progress, i, all.len());
                            let p = pt(b, fx * w, PAD + (h - PAD * 2.0) * (1.0 - fy));
                            if hovered == Some(i) {
                                disc(window, p, 10.0, colors[g].opacity(0.25));
                            }
                            disc(window, p, 4.5 * grow, colors[g].opacity(0.85));
                        }
                    }))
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
                    let dy = PAD + (h - PAD * 2.0) * (1.0 - fy) - y;
                    (i, dx * dx + dy * dy)
                })
                .filter(|(_, d)| *d < 400.0)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i)
        })
        .flex_1()
        .h(px(height))
        .child(drawing)
        .when_some(hovered, |d, i| {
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
            .flex()
            .flex_col()
            .w_full()
            .gap(px(8.0))
            .child(div().flex().child(y_axis(y_lo, y_hi, height, &t)).child(area_box))
            .child(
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
            .child(legend(
                self.groups
                    .iter()
                    .enumerate()
                    .map(|(i, g)| (colors[i], g.0.clone()))
                    .collect(),
                &t,
            ))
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

#[derive(IntoElement)]
pub struct CandlestickChart {
    id: ElementId,
    candles: Vec<Candle>,
    height: f32,
}

impl CandlestickChart {
    pub fn new(id: impl Into<ElementId>, candles: impl Into<Vec<Candle>>) -> Self {
        CandlestickChart {
            id: id.into(),
            candles: candles.into(),
            height: 220.0,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

impl RenderOnce for CandlestickChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let hover = hover_state(&self.id, window, cx);
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let candles = Rc::new(self.candles);
        let count = candles.len();
        let (lo, hi) = tight_range(candles.iter().flat_map(|c| [c.high, c.low]));
        let hovered = hover.read(cx).filter(|i| *i < count);
        let height = self.height;
        let (up, down, grid_color, shade) = (t.success, t.danger, t.border, t.fg.opacity(0.06));

        let drawing = {
            let candles = candles.clone();
            div().size_full().with_animation(
                sub_id(&self.id, "draw"),
                motion::linear(1000),
                move |d, progress| {
                    let candles = candles.clone();
                    d.child(canvas_of(move |b, window, _| {
                        let (w, h) = dims(b);
                        let y = |v: f32| PAD + (h - PAD * 2.0) * (1.0 - (v - lo) / (hi - lo));
                        grid(window, b, grid_color);
                        let column = w / count.max(1) as f32;
                        let body = (column * 0.6).max(2.0);
                        for (i, c) in candles.iter().enumerate() {
                            let grow = motion::stagger(progress, i, count);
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
                            // Each candle opens out from its own middle.
                            let centre = (y(c.open) + y(c.close)) / 2.0;
                            let at = |v: f32| centre + (y(v) - centre) * grow;
                            let top = at(c.open.max(c.close));
                            let bottom = at(c.open.min(c.close));
                            rect(
                                window,
                                Bounds {
                                    origin: pt(b, middle - 0.75, at(c.high)),
                                    size: size(px(1.5), px((at(c.low) - at(c.high)).max(0.0))),
                                },
                                0.0,
                                color,
                            );
                            rect(
                                window,
                                Bounds {
                                    origin: pt(b, middle - body / 2.0, top),
                                    size: size(px(body), px((bottom - top).max(1.5))),
                                },
                                1.5f32.min(body / 2.0).min((bottom - top) / 2.0).max(0.0),
                                color,
                            );
                        }
                    }))
                },
            )
        };

        let area_box = plot(&self.id, &store, &hover, move |x, _, w, _| {
            if count == 0 || w <= 0.0 {
                None
            } else {
                Some(((x / w * count as f32).floor().max(0.0) as usize).min(count - 1))
            }
        })
        .flex_1()
        .h(px(height))
        .child(drawing)
        .when_some(hovered, |d, i| {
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
            .flex()
            .flex_col()
            .w_full()
            .gap(px(8.0))
            .child(div().flex().child(y_axis(lo, hi, height, &t)).child(area_box))
            .child(x_axis(&labels, 0.0, &t))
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
    width: f32,
}

impl FunnelChart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        FunnelChart {
            id: id.into(),
            stages: Vec::new(),
            width: 260.0,
        }
    }

    pub fn stage(mut self, label: impl Into<SharedString>, value: f32) -> Self {
        self.stages.push((label.into(), value.max(0.0)));
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

const STAGE: f32 = 40.0;

impl RenderOnce for FunnelChart {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let max = self.stages.iter().fold(0.0f32, |m, s| m.max(s.1)).max(0.0001);
        let shares: Rc<Vec<f32>> = Rc::new(self.stages.iter().map(|s| s.1 / max).collect());
        let colors: Rc<Vec<Hsla>> = Rc::new((0..shares.len()).map(|i| t.series(i)).collect());
        let height = STAGE * self.stages.len() as f32;
        let first = self.stages.first().map_or(1.0, |s| s.1).max(0.0001);
        let width = self.width;

        let drawing = div().w(px(width)).h(px(height)).with_animation(
            sub_id(&self.id, "draw"),
            motion::linear(1000),
            move |d, progress| {
                let shares = shares.clone();
                let colors = colors.clone();
                d.child(canvas_of(move |b, window, _| {
                    let w = dims(b).0;
                    let n = shares.len();
                    for i in 0..n {
                        let grow = motion::stagger(progress, i, n);
                        let top = shares[i] * w * grow;
                        let bottom = shares.get(i + 1).copied().unwrap_or(shares[i] * 0.8) * w * grow;
                        let y = STAGE * i as f32;
                        polygon(
                            window,
                            &[
                                pt(b, (w - top) / 2.0, y + 1.0),
                                pt(b, (w + top) / 2.0, y + 1.0),
                                pt(b, (w + bottom) / 2.0, y + STAGE - 1.0),
                                pt(b, (w - bottom) / 2.0, y + STAGE - 1.0),
                            ],
                            colors[i],
                        );
                    }
                }))
            },
        );

        let key = div()
            .flex()
            .flex_col()
            .children(self.stages.into_iter().map(|(label, value)| {
                div()
                    .h(px(STAGE))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(div().w(px(90.0)).child(label))
                    .child(
                        div()
                            .w(px(56.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(fmt_num(value)),
                    )
                    .child(
                        div()
                            .text_color(t.fg_muted)
                            .child(format!("{:.0}%", value / first * 100.0)),
                    )
            }));

        div().flex().gap(px(20.0)).child(drawing).child(key)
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
    height: f32,
}

impl Treemap {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Treemap {
            id: id.into(),
            items: Vec::new(),
            height: 240.0,
        }
    }

    pub fn item(mut self, label: impl Into<SharedString>, value: f32) -> Self {
        if value > 0.0 {
            self.items.push((label.into(), value));
        }
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

impl RenderOnce for Treemap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let store = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let measured = f32::from(store.read(cx).0.size.width);
        let width = if measured > 0.0 { measured } else { 600.0 };
        let mut items = self.items;
        items.sort_by(|a, b| b.1.total_cmp(&a.1));
        let values: Vec<f32> = items.iter().map(|i| i.1).collect();
        let tiles = squarify(&values, 0.0, 0.0, width, self.height);
        let id = self.id.clone();

        let mut stage = div()
            .id(self.id)
            .relative()
            .w_full()
            .h(px(self.height))
            .child(probe(&store));
        for (i, ((label, value), [x, y, w, h])) in items.into_iter().zip(tiles).enumerate() {
            let color = t.series(i);
            let tile = div()
                .id(("tile", i))
                .size_full()
                .rounded(px(8.0))
                .bg(color.opacity(0.82))
                .hover(|s| s.bg(color))
                .text_color(t.accent_fg)
                .overflow_hidden()
                .p(px(8.0))
                .when(w > 46.0 && h > 36.0, |d| {
                    d.child(div().font_weight(FontWeight::SEMIBOLD).child(label))
                        .child(div().text_size(px(11.0)).child(fmt_num(value)))
                });
            stage = stage.child(
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(w))
                    .h(px(h))
                    .p(px(1.5))
                    .child(tile)
                    .with_animation(
                        sub_id(&id, format!("in-{i}")),
                        motion::once(420 + i as u64 * 60),
                        |d, v| d.opacity(v),
                    ),
            );
        }
        stage
    }
}
