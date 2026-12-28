//! Entrances, moving content, lit borders, interactive cards and particle effects.
//!
//! Anything that moves by itself stops when the user asks for reduced motion.

use std::{f32::consts::PI, rc::Rc};
use web_time::Instant;

use gpui::{AnimationExt as _, BoxShadow, ContentMask, DragMoveEvent, Empty, PathBuilder, fill};

use super::text_fx::{clock, next_frame, noise};
use crate::components::button::{Button, ButtonVariant, Size};
use crate::overlay::{probe, trigger_bounds};
use crate::prelude::*;
use crate::presence::presence;
use crate::state::{keyed, sub_id, update};

/// Builds content that has to be made again for each place it is drawn.
type Build = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement + 'static>;

fn xy(p: Point<Pixels>) -> (f32, f32) {
    (f32::from(p.x), f32::from(p.y))
}

fn extent(b: Bounds<Pixels>) -> (f32, f32) {
    (f32::from(b.size.width), f32::from(b.size.height))
}

fn at(origin: Point<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    point(origin.x + px(x), origin.y + px(y))
}

fn line(window: &mut Window, points: &[Point<Pixels>], width: f32, color: Hsla) {
    let Some((first, rest)) = points.split_first() else {
        return;
    };
    let mut path = PathBuilder::stroke(px(width));
    path.move_to(*first);
    for p in rest {
        path.line_to(*p);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn dot(window: &mut Window, center: Point<Pixels>, radius: f32, color: Hsla) {
    let bounds = Bounds::new(
        at(center, -radius, -radius),
        size(px(radius * 2.0), px(radius * 2.0)),
    );
    window.paint_quad(fill(bounds, color).corner_radii(px(radius)));
}

/// A soft round light, made from the blurred shadow of a disc.
fn light(window: &mut Window, center: Point<Pixels>, radius: f32, color: Hsla) {
    let bounds = Bounds::new(
        at(center, -radius, -radius),
        size(px(radius * 2.0), px(radius * 2.0)),
    );
    window.paint_drop_shadows(
        bounds,
        px(radius).into(),
        &[BoxShadow {
            color,
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(radius),
            spread_radius: px(0.0),
            inset: false,
        }],
    );
}

/// The point a fraction `s` of the way round a rounded rectangle, clockwise from the top left.
fn border_point(bounds: Bounds<Pixels>, radius: f32, s: f32) -> Point<Pixels> {
    let (w, h) = extent(bounds);
    let r = radius.min(w / 2.0).min(h / 2.0).max(0.0);
    let (sw, sh, arc) = (w - 2.0 * r, h - 2.0 * r, PI * r / 2.0);
    let mut d = s.rem_euclid(1.0) * (2.0 * (sw + sh) + 4.0 * arc);
    let o = bounds.origin;
    let corner = |cx: f32, cy: f32, from: f32, d: f32| {
        let a = from + if arc > 0.0 { d / arc * PI / 2.0 } else { 0.0 };
        at(o, cx + r * a.cos(), cy + r * a.sin())
    };
    if d < sw {
        return at(o, r + d, 0.0);
    }
    d -= sw;
    if d < arc {
        return corner(w - r, r, -PI / 2.0, d);
    }
    d -= arc;
    if d < sh {
        return at(o, w, r + d);
    }
    d -= sh;
    if d < arc {
        return corner(w - r, h - r, 0.0, d);
    }
    d -= arc;
    if d < sw {
        return at(o, w - r - d, h);
    }
    d -= sw;
    if d < arc {
        return corner(r, h - r, PI / 2.0, d);
    }
    d -= arc;
    if d < sh {
        return at(o, 0.0, h - r - d);
    }
    d -= sh;
    corner(r, r, PI, d)
}

/// The rectangle a stroke of this width runs along to stay inside `bounds`.
fn inset(bounds: Bounds<Pixels>, by: f32) -> Bounds<Pixels> {
    let (w, h) = extent(bounds);
    Bounds::new(
        at(bounds.origin, by, by),
        size(px((w - by * 2.0).max(0.0)), px((h - by * 2.0).max(0.0))),
    )
}

/// Paint the outline as short strokes, each coloured by `color(s, middle point)`.
fn outline_by(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    radius: f32,
    pieces: usize,
    color: impl Fn(f32, Point<Pixels>) -> Hsla,
) {
    for i in 0..pieces {
        let s0 = i as f32 / pieces as f32;
        let step = 1.0 / pieces as f32;
        let points: Vec<_> = (0..=3)
            .map(|k| border_point(bounds, radius, s0 + step * k as f32 / 3.0))
            .collect();
        let c = color(s0 + step / 2.0, points[1]);
        if c.a > 0.01 {
            line(window, &points, 1.5, c);
        }
    }
}

macro_rules! holds_children {
    ($($name:ident),*) => {$(
        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }
    )*};
}

holds_children!(
    FadeIn,
    Stagger,
    Presence,
    LiftCard,
    BorderBeam,
    ShineBorder,
    SpotlightCard
);
holds_children!(GlowCard, ExpandableCard, Confetti, Particles, Meteors, Magnetic);

// FadeIn

/// Where an entrance comes from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Enter {
    #[default]
    Below,
    Above,
    Left,
    Right,
    Nowhere,
}

impl Enter {
    fn offset(self, distance: f32) -> (f32, f32) {
        match self {
            Enter::Below => (0.0, distance),
            Enter::Above => (0.0, -distance),
            Enter::Left => (-distance, 0.0),
            Enter::Right => (distance, 0.0),
            Enter::Nowhere => (0.0, 0.0),
        }
    }
}

fn entrance(id: ElementId, from: Enter, delay: f32, duration: f32, child: gpui::Div) -> impl IntoElement {
    let (dx, dy) = from.offset(18.0);
    let total = delay + duration;
    child
        .relative()
        .with_animation(id, motion::linear(total.max(1.0) as u64), move |el, t| {
            let p = motion::ease_out_cubic((t * total - delay) / duration);
            el.left(px(dx * (1.0 - p))).top(px(dy * (1.0 - p))).opacity(p)
        })
}

/// Fades and slides its content in. A new id plays it again.
#[derive(IntoElement)]
pub struct FadeIn {
    id: ElementId,
    from: Enter,
    delay: f32,
    duration: f32,
    children: Vec<AnyElement>,
}

impl FadeIn {
    pub fn new(id: impl Into<ElementId>) -> Self {
        FadeIn {
            id: id.into(),
            from: Enter::Below,
            delay: 0.0,
            duration: 500.0,
            children: Vec::new(),
        }
    }

    pub fn from(mut self, from: Enter) -> Self {
        self.from = from;
        self
    }

    pub fn delay(mut self, ms: u64) -> Self {
        self.delay = ms as f32;
        self
    }

    pub fn duration(mut self, ms: u64) -> Self {
        self.duration = ms.max(1) as f32;
        self
    }
}

impl RenderOnce for FadeIn {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let child = div().children(self.children);
        entrance(self.id, self.from, self.delay, self.duration, child)
    }
}

/// Brings its children in one after another.
#[derive(IntoElement)]
pub struct Stagger {
    id: ElementId,
    from: Enter,
    step: f32,
    row: bool,
    children: Vec<AnyElement>,
}

impl Stagger {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Stagger {
            id: id.into(),
            from: Enter::Below,
            step: 80.0,
            row: false,
            children: Vec::new(),
        }
    }

    pub fn from(mut self, from: Enter) -> Self {
        self.from = from;
        self
    }

    /// Milliseconds between children.
    pub fn step(mut self, ms: u64) -> Self {
        self.step = ms as f32;
        self
    }

    pub fn row(mut self) -> Self {
        self.row = true;
        self
    }
}

impl RenderOnce for Stagger {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (id, from, step) = (self.id, self.from, self.step);
        div()
            .flex()
            .gap_2()
            .map(|d| if self.row { d.flex_wrap() } else { d.flex_col() })
            .children(self.children.into_iter().enumerate().map(|(ix, child)| {
                entrance(sub_id(&id, ix), from, step * ix as f32, 450.0, div().child(child))
            }))
    }
}

/// Shows its content while `open`, and animates it both in and out.
#[derive(IntoElement)]
pub struct Presence {
    id: ElementId,
    open: bool,
    from: Enter,
    children: Vec<AnyElement>,
}

impl Presence {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Presence {
            id: id.into(),
            open: false,
            from: Enter::Below,
            children: Vec::new(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn from(mut self, from: Enter) -> Self {
        self.from = from;
        self
    }
}

impl RenderOnce for Presence {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let exit = std::time::Duration::from_millis(motion::BASE);
        let Some(phase) = presence(sub_id(&self.id, "presence"), self.open, exit, window, cx) else {
            return div().into_any_element();
        };
        let (dx, dy) = self.from.offset(14.0);
        div()
            .relative()
            .children(self.children)
            .with_animation(
                sub_id(&self.id, phase.key()),
                motion::once(motion::BASE),
                move |el, t| {
                    let v = phase.visibility(t);
                    el.left(px(dx * (1.0 - v))).top(px(dy * (1.0 - v))).opacity(v)
                },
            )
            .into_any_element()
    }
}

// Marquee

struct Scroll {
    offset: f32,
    last: Instant,
    hover: bool,
}

/// Content that scrolls round for ever and stops under the pointer.
#[derive(IntoElement)]
pub struct Marquee {
    id: ElementId,
    items: Rc<dyn Fn(&mut Window, &mut App) -> Vec<AnyElement>>,
    speed: f32,
    gap: f32,
    reverse: bool,
    vertical: bool,
    height: f32,
    fade: Option<Hsla>,
}

impl Marquee {
    /// `items` is called once for each copy needed to fill the space.
    pub fn new(
        id: impl Into<ElementId>,
        items: impl Fn(&mut Window, &mut App) -> Vec<AnyElement> + 'static,
    ) -> Self {
        Marquee {
            id: id.into(),
            items: Rc::new(items),
            speed: 40.0,
            gap: 12.0,
            reverse: false,
            vertical: false,
            height: 64.0,
            fade: None,
        }
    }

    /// Pixels per second.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn reverse(mut self) -> Self {
        self.reverse = true;
        self
    }

    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The colour the edges fade into. Default: surface.
    pub fn fade(mut self, color: Hsla) -> Self {
        self.fade = Some(color);
        self
    }
}

impl RenderOnce for Marquee {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let vertical = self.vertical;
        let view = trigger_bounds(sub_id(&self.id, "view"), window, cx);
        let one = trigger_bounds(sub_id(&self.id, "one"), window, cx);
        let along = |b: Bounds<Pixels>| {
            let (w, h) = extent(b);
            if vertical { h } else { w }
        };
        let view_len = along(view.read(cx).0);
        let one_len = along(one.read(cx).0);
        let unit = one_len + self.gap;

        let state = keyed(sub_id(&self.id, "scroll"), window, cx, || Scroll {
            offset: 0.0,
            last: Instant::now(),
            hover: false,
        });
        let still = cx.reduce_motion();
        let speed = self.speed;
        let offset = state.update(cx, |s, _| {
            let now = Instant::now();
            let passed = now.duration_since(s.last).as_secs_f32().min(0.1);
            s.last = now;
            if !s.hover && !still {
                s.offset += passed * speed;
            }
            if one_len > 0.0 {
                s.offset %= unit;
            }
            s.offset
        });
        next_frame(window, cx);

        let copies = if one_len > 0.0 {
            ((view_len / unit).ceil() as usize + 1).clamp(2, 12)
        } else {
            2
        };
        let shift = if self.reverse { offset - unit } else { -offset };
        let shift = if one_len > 0.0 { shift } else { 0.0 };

        let mut track = div().absolute().flex().gap(px(self.gap)).map(|d| {
            if vertical {
                d.flex_col().left_0().w_full().top(px(shift))
            } else {
                d.top_0().h_full().items_center().left(px(shift))
            }
        });
        for copy in 0..copies {
            let items = (self.items)(window, cx);
            track = track.child(
                div()
                    .id(sub_id(&self.id, format_args!("copy-{copy}")))
                    .relative()
                    .flex()
                    .flex_none()
                    .gap(px(self.gap))
                    .map(|d| if vertical { d.flex_col() } else { d.items_center() })
                    .when(copy == 0, |d| d.child(probe(&one)))
                    .children(items),
            );
        }

        let fade = self.fade.unwrap_or(t.surface);
        let edge = |from_start: bool| {
            let angle = match (vertical, from_start) {
                (false, true) => 90.0,
                (false, false) => 270.0,
                (true, true) => 180.0,
                (true, false) => 0.0,
            };
            let gradient = linear_gradient(
                angle,
                linear_color_stop(fade, 0.0),
                linear_color_stop(fade.opacity(0.0), 1.0),
            );
            let d = div().absolute().bg(gradient);
            match (vertical, from_start) {
                (false, true) => d.left_0().top_0().h_full().w(px(48.0)),
                (false, false) => d.right_0().top_0().h_full().w(px(48.0)),
                (true, true) => d.left_0().top_0().w_full().h(px(36.0)),
                (true, false) => d.left_0().bottom_0().w_full().h(px(36.0)),
            }
        };

        div()
            .id(self.id.clone())
            .relative()
            .w_full()
            .h(px(self.height))
            .overflow_hidden()
            .on_hover(move |over, _, cx| {
                let over = *over;
                update(&state, cx, |s| s.hover = over);
            })
            .child(probe(&view))
            .child(track)
            .child(edge(true))
            .child(edge(false))
    }
}

// AnimatedList

/// A feed: new rows appear at the top and push the others down.
#[derive(IntoElement)]
pub struct AnimatedList {
    id: ElementId,
    items: Vec<(SharedString, AnyElement)>,
    row_height: f32,
    visible: usize,
}

impl AnimatedList {
    pub fn new(id: impl Into<ElementId>) -> Self {
        AnimatedList {
            id: id.into(),
            items: Vec::new(),
            row_height: 52.0,
            visible: 4,
        }
    }

    /// Newest first. `key` must stay with its row from frame to frame.
    pub fn item(mut self, key: impl Into<SharedString>, content: impl IntoElement) -> Self {
        self.items.push((key.into(), content.into_any_element()));
        self
    }

    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height;
        self
    }

    /// How many rows fit before the oldest leaves.
    pub fn visible(mut self, rows: usize) -> Self {
        self.visible = rows;
        self
    }
}

impl RenderOnce for AnimatedList {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let step = self.row_height + 8.0;
        let (id, row_height) = (self.id, self.row_height);
        div()
            .relative()
            .w_full()
            .h(px(step * self.visible as f32))
            .overflow_hidden()
            .children(
                self.items
                    .into_iter()
                    // One extra, so the oldest slides out instead of vanishing.
                    .take(self.visible + 1)
                    .enumerate()
                    .map(|(ix, (key, content))| {
                        div()
                            .absolute()
                            .left_0()
                            .w_full()
                            .h(px(row_height))
                            .child(motion::enter(
                                sub_id(&id, format_args!("in-{key}")),
                                (0.0, -16.0),
                                motion::SLOW,
                                content,
                            ))
                            .with_spring(
                                sub_id(&id, format_args!("y-{key}")),
                                motion::spring(motion::SMOOTH, ix as f32 * step),
                                |el, y| el.top(px(y)),
                            )
                    }),
            )
    }
}

// Lit borders

/// The card shared by the border and pointer effects.
fn card(t: &Theme, children: Vec<AnyElement>, effect: impl IntoElement, width: Option<f32>) -> gpui::Div {
    div()
        .relative()
        .rounded(px(t.radius + 4.0))
        .border_1()
        .border_color(t.border)
        .bg(t.surface)
        .when_some(width, |d, w| d.w(px(w)))
        .child(effect)
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .gap_2()
                .p_4()
                .children(children),
        )
}

fn overlay_canvas(paint: impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) + 'static) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| paint(bounds, window, cx),
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// A card with a comet of light running round its border.
#[derive(IntoElement)]
pub struct BorderBeam {
    id: ElementId,
    period: f32,
    width: Option<f32>,
    children: Vec<AnyElement>,
}

impl BorderBeam {
    pub fn new(id: impl Into<ElementId>) -> Self {
        BorderBeam {
            id: id.into(),
            period: 4.0,
            width: None,
            children: Vec::new(),
        }
    }

    /// Seconds per lap.
    pub fn period(mut self, seconds: f32) -> Self {
        self.period = seconds.max(0.5);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl RenderOnce for BorderBeam {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let head = clock(&self.id, window, cx) / self.period;
        let head = if cx.reduce_motion() { 0.1 } else { head.fract() };
        next_frame(window, cx);
        let radius = t.radius + 4.0;
        let (from, to) = (t.accent, t.info);
        let beam = overlay_canvas(move |bounds, window, _| {
            const PIECES: usize = 28;
            const LENGTH: f32 = 0.24;
            let path = inset(bounds, 0.75);
            for i in 0..PIECES {
                let k = (i + 1) as f32 / PIECES as f32;
                let s = head - LENGTH * (1.0 - i as f32 / PIECES as f32);
                let step = LENGTH / PIECES as f32;
                let points = [
                    border_point(path, radius, s),
                    border_point(path, radius, s + step / 2.0),
                    border_point(path, radius, s + step),
                ];
                let color = motion::mix(from, to, k).opacity(k * k);
                line(window, &points, 2.0, color);
            }
            light(window, border_point(path, radius, head), 5.0, to.opacity(0.7));
        });
        card(&t, self.children, beam, self.width)
    }
}

/// A card whose whole border shimmers through two colours.
#[derive(IntoElement)]
pub struct ShineBorder {
    id: ElementId,
    width: Option<f32>,
    children: Vec<AnyElement>,
}

impl ShineBorder {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ShineBorder {
            id: id.into(),
            width: None,
            children: Vec::new(),
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl RenderOnce for ShineBorder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let elapsed = clock(&self.id, window, cx);
        let elapsed = if cx.reduce_motion() { 0.0 } else { elapsed };
        next_frame(window, cx);
        let radius = t.radius + 4.0;
        let (a, b) = (t.accent, t.series(7));
        let shine = overlay_canvas(move |bounds, window, _| {
            outline_by(window, inset(bounds, 0.75), radius, 72, |s, _| {
                let wave = 0.5 + 0.5 * (2.0 * PI * (s - elapsed * 0.18)).sin();
                motion::mix(a, b, wave).opacity(0.25 + 0.75 * wave)
            });
        });
        card(&t, self.children, shine, self.width)
    }
}

// Pointer cards

fn pointer_card(
    id: ElementId,
    border: bool,
    width: Option<f32>,
    children: Vec<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let t = cx.theme().clone();
    // The pointer's place while it is over the card.
    let pointer = keyed(sub_id(&id, "pointer"), window, cx, || None::<Point<Pixels>>);
    let seen = *pointer.read(cx);
    let radius = t.radius + 4.0;
    let accent = t.accent;
    let strength = if t.is_dark() { 0.34 } else { 0.2 };
    let glow = overlay_canvas(move |bounds, window, _| {
        let Some(mouse) = seen else {
            return;
        };
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            let spread = if border { 36.0 } else { 70.0 };
            let alpha = if border { strength * 0.5 } else { strength };
            light(window, mouse, spread, accent.opacity(alpha));
        });
        if border {
            outline_by(window, inset(bounds, 0.75), radius, 96, |_, p| {
                let (x, y) = xy(p - mouse);
                let near = (1.0 - x.hypot(y) / 170.0).max(0.0);
                accent.opacity(near)
            });
        }
    });
    let leave = pointer.clone();
    card(&t, children, glow, width)
        .id(id)
        .on_mouse_move(move |event, _, cx| {
            let position = event.position;
            update(&pointer, cx, |p| *p = Some(position));
        })
        .on_hover(move |over, _, cx| {
            if !*over {
                update(&leave, cx, |p| *p = None);
            }
        })
}

/// A card with a soft light that follows the pointer.
#[derive(IntoElement)]
pub struct SpotlightCard {
    id: ElementId,
    width: Option<f32>,
    children: Vec<AnyElement>,
}

impl SpotlightCard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        SpotlightCard {
            id: id.into(),
            width: None,
            children: Vec::new(),
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl RenderOnce for SpotlightCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        pointer_card(self.id, false, self.width, self.children, window, cx)
    }
}

/// A card whose border lights up near the pointer.
#[derive(IntoElement)]
pub struct GlowCard {
    id: ElementId,
    width: Option<f32>,
    children: Vec<AnyElement>,
}

impl GlowCard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        GlowCard {
            id: id.into(),
            width: None,
            children: Vec::new(),
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl RenderOnce for GlowCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        pointer_card(self.id, true, self.width, self.children, window, cx)
    }
}

/// A card that rises and casts a deeper shadow under the pointer.
#[derive(IntoElement)]
pub struct LiftCard {
    id: ElementId,
    width: Option<f32>,
    children: Vec<AnyElement>,
}

impl LiftCard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        LiftCard {
            id: id.into(),
            width: None,
            children: Vec::new(),
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl RenderOnce for LiftCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let hovered = keyed(sub_id(&self.id, "hover"), window, cx, || false);
        let hover = *hovered.read(cx);
        let shadow = t.shadow_lg();
        let (rest, lit) = (t.border, t.border_strong);
        let body = div()
            .relative()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded(px(t.radius + 4.0))
            .border_1()
            .bg(t.surface_raised)
            .children(self.children);
        // The hover area stays put, so the pointer cannot fall off the card as it rises.
        div()
            .id(self.id.clone())
            .pt(px(6.0))
            .when_some(self.width, |d, w| d.w(px(w)))
            .on_hover(move |over, _, cx| {
                let over = *over;
                update(&hovered, cx, |h| *h = over);
            })
            .child(body.with_spring(
                sub_id(&self.id, "lift"),
                motion::spring(motion::SMOOTH, if hover { 1.0 } else { 0.0 }),
                move |el, v| {
                    let v = v.clamp(0.0, 1.0);
                    el.top(px(-6.0 * v))
                        .border_color(motion::mix(rest, lit, v))
                        .shadow(
                            shadow
                                .into_iter()
                                .map(|mut s| {
                                    s.color = s.color.opacity(v);
                                    s
                                })
                                .collect(),
                        )
                },
            ))
    }
}

/// Two faces; a click turns the card over.
#[derive(IntoElement)]
pub struct FlipCard {
    id: ElementId,
    front: Option<AnyElement>,
    back: Option<AnyElement>,
    width: f32,
    height: f32,
}

impl FlipCard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        FlipCard {
            id: id.into(),
            front: None,
            back: None,
            width: 220.0,
            height: 140.0,
        }
    }

    pub fn front(mut self, content: impl IntoElement) -> Self {
        self.front = Some(content.into_any_element());
        self
    }

    pub fn back(mut self, content: impl IntoElement) -> Self {
        self.back = Some(content.into_any_element());
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
}

impl RenderOnce for FlipCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let flipped = keyed(sub_id(&self.id, "flipped"), window, cx, || false);
        let on = *flipped.read(cx);
        let (w, h) = (self.width, self.height);
        let (front, back) = (self.front, self.back);
        div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .w(px(w))
            .h(px(h))
            .cursor_pointer()
            .on_click(move |_, _, cx| update(&flipped, cx, |f| *f = !*f))
            .child(div().size_full().with_spring(
                sub_id(&self.id, "turn"),
                motion::spring(motion::SMOOTH, if on { 1.0 } else { 0.0 }),
                move |el, v| {
                    let v = v.clamp(0.0, 1.0);
                    // No 3D transforms: the card narrows to an edge and widens again.
                    let narrow = (v * PI).cos().abs().max(0.02);
                    let side = (w - w * narrow) / 2.0;
                    let (face, color) = if v < 0.5 {
                        (front, t.surface_raised)
                    } else {
                        (back, motion::mix(t.surface_raised, t.accent, 0.18))
                    };
                    el.child(
                        div()
                            .absolute()
                            .left(px(side))
                            .top(px(-5.0 * (v * PI).sin()))
                            .w(px(w * narrow))
                            .h(px(h))
                            .overflow_hidden()
                            .rounded(px(t.radius + 4.0))
                            .border_1()
                            .border_color(t.border_strong)
                            .bg(color)
                            .shadow(t.shadow_md())
                            .child(
                                div()
                                    .absolute()
                                    .left(px(-side))
                                    .top_0()
                                    .w(px(w))
                                    .h(px(h))
                                    .children(face),
                            ),
                    )
                },
            ))
    }
}

/// A pile of cards; a click sends the top one to the bottom.
#[derive(IntoElement)]
pub struct CardStack {
    id: ElementId,
    count: usize,
    card: Build,
    width: f32,
    height: f32,
}

impl CardStack {
    pub fn new(
        id: impl Into<ElementId>,
        count: usize,
        card: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        CardStack {
            id: id.into(),
            count,
            card: Rc::new(card),
            width: 260.0,
            height: 130.0,
        }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
}

impl RenderOnce for CardStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let front = keyed(sub_id(&self.id, "front"), window, cx, || 0usize);
        let count = self.count;
        let top = if count == 0 { 0 } else { *front.read(cx) % count };
        let (w, h) = (self.width, self.height);
        let mut root = div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .w(px(w))
            .h(px(h + 36.0))
            .cursor_pointer()
            .on_click(move |_, _, cx| update(&front, cx, |f| *f += 1));
        // Deepest first, so nearer cards are drawn over them.
        for depth in (0..count).rev() {
            let ix = (top + depth) % count;
            let content = (self.card)(ix, window, cx);
            root = root.child(
                div()
                    .absolute()
                    .h(px(h))
                    .overflow_hidden()
                    .rounded(px(t.radius + 4.0))
                    .border_1()
                    .border_color(t.border_strong)
                    .bg(t.surface_raised)
                    .shadow(t.shadow_md())
                    .child(content)
                    .with_spring(
                        sub_id(&self.id, format_args!("card-{ix}")),
                        motion::spring(motion::SMOOTH, depth as f32),
                        move |el, d| {
                            let d = d.max(0.0);
                            let near = d.min(3.0);
                            el.top(px(near * 12.0))
                                .left(px(near * 10.0))
                                .w(px(w - near * 20.0))
                                .opacity((3.0 - d).clamp(0.0, 1.0))
                        },
                    ),
            );
        }
        root
    }
}

/// A card with a header that opens to show the rest.
#[derive(IntoElement)]
pub struct ExpandableCard {
    id: ElementId,
    title: SharedString,
    subtitle: SharedString,
    width: f32,
    children: Vec<AnyElement>,
}

impl ExpandableCard {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        ExpandableCard {
            id: id.into(),
            title: title.into(),
            subtitle: SharedString::default(),
            width: 320.0,
            children: Vec::new(),
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl RenderOnce for ExpandableCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let open = keyed(sub_id(&self.id, "open"), window, cx, || false);
        let on = *open.read(cx);
        let body = trigger_bounds(sub_id(&self.id, "body"), window, cx);
        let full = f32::from(body.read(cx).0.size.height);
        let shadow = t.shadow_md();

        let chevron = div().with_spring(
            sub_id(&self.id, "chevron"),
            motion::spring(motion::SNAPPY, if on { 0.5 } else { 0.0 }),
            {
                let color = t.fg_muted;
                move |el, v| el.child(Icon::new("chevron-down").rotate(v).color(color))
            },
        );
        let header = div()
            .id(sub_id(&self.id, "header"))
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .p_4()
            .cursor_pointer()
            .on_click(move |_, _, cx| update(&open, cx, |o| *o = !*o))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(self.title))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(t.fg_muted)
                            .child(self.subtitle),
                    ),
            )
            .child(chevron);
        let content = div()
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .gap_2()
            .px_4()
            .pb_4()
            .child(probe(&body))
            .children(self.children);

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(self.width))
            .rounded(px(t.radius + 4.0))
            .border_1()
            .border_color(t.border)
            .bg(t.surface_raised)
            .when(on, |d| d.shadow(shadow))
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(content)
                    .with_spring(
                        sub_id(&self.id, "height"),
                        motion::spring(motion::SMOOTH, if on { full } else { 0.0 }),
                        |el, h| el.h(px(h.max(0.0))),
                    ),
            )
    }
}

// Carousel

struct Slides {
    index: usize,
    since: Instant,
    press: Option<f32>,
    hover: bool,
}

impl Slides {
    fn go(&mut self, index: usize) {
        self.index = index;
        self.since = Instant::now();
    }
}

/// Slides with arrows, dots, dragging and optional autoplay.
#[derive(IntoElement)]
pub struct Carousel {
    id: ElementId,
    count: usize,
    slide: Build,
    height: f32,
    autoplay: Option<f32>,
    per_view: usize,
    index: Option<usize>,
    on_change: Option<ValueHandler<usize>>,
}

impl Carousel {
    pub fn new(
        id: impl Into<ElementId>,
        count: usize,
        slide: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Carousel {
            id: id.into(),
            count,
            slide: Rc::new(slide),
            height: 160.0,
            autoplay: None,
            per_view: 1,
            index: None,
            on_change: None,
        }
    }

    /// Show this many slides side by side; it still moves one at a time.
    pub fn per_view(mut self, slides: usize) -> Self {
        self.per_view = slides.max(1);
        self
    }

    /// Control which slide is first. Without this the carousel keeps track itself.
    pub fn index(mut self, index: usize) -> Self {
        self.index = Some(index);
        self
    }

    /// Told the slide the carousel wants to show: arrows, dots, dragging, keys and autoplay.
    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Move on every so many seconds, except under the pointer.
    pub fn autoplay(mut self, seconds: f32) -> Self {
        self.autoplay = Some(seconds.max(1.0));
        self
    }
}

impl RenderOnce for Carousel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let count = self.count.max(1);
        let per = self.per_view.min(count);
        // The number of places it can rest.
        let stops = count - per + 1;
        let view = trigger_bounds(sub_id(&self.id, "view"), window, cx);
        let width = f32::from(view.read(cx).0.size.width);
        let state = keyed(sub_id(&self.id, "slides"), window, cx, || Slides {
            index: 0,
            since: Instant::now(),
            press: None,
            hover: false,
        });
        if let Some(controlled) = self.index
            && state.read(cx).index != controlled
        {
            state.update(cx, |s, _| s.go(controlled));
        }
        let controlled = self.index.is_some();
        let on_change = self.on_change;
        let go: Rc<dyn Fn(usize, &mut Window, &mut App)> = {
            let state = state.clone();
            Rc::new(move |to, window, cx| {
                update(&state, cx, |s| {
                    if controlled {
                        s.since = Instant::now();
                    } else {
                        s.go(to);
                    }
                });
                if let Some(f) = &on_change {
                    f(&to, window, cx);
                }
            })
        };
        if let Some(every) = self.autoplay.filter(|_| !cx.reduce_motion()) {
            let next = state.update(cx, |s, _| {
                if s.hover || s.press.is_some() {
                    s.since = Instant::now();
                } else if s.since.elapsed().as_secs_f32() > every {
                    s.since = Instant::now();
                    return Some((s.index + 1) % stops);
                }
                None
            });
            if let Some(next) = next {
                let go = go.clone();
                window.defer(cx, move |window, cx| go(next, window, cx));
            }
            window.request_animation_frame();
        }
        if width == 0.0 {
            // The slides need the measured width.
            window.request_animation_frame();
        }
        let index = state.read(cx).index.min(stops - 1);
        let slide_width = width / per as f32;

        let mut track = div().absolute().top_0().h_full();
        for ix in 0..self.count {
            let content = (self.slide)(ix, window, cx);
            if width > 0.0 {
                track = track.child(
                    div()
                        .absolute()
                        .top_0()
                        .left(px(ix as f32 * slide_width))
                        .w(px(slide_width))
                        .h_full()
                        .child(content),
                );
            }
        }

        let release = {
            let (state, go) = (state.clone(), go.clone());
            move |x: f32, window: &mut Window, cx: &mut App| {
                let Some(from) = state.update(cx, |s, _| s.press.take()) else {
                    return;
                };
                if x - from < -40.0 && index + 1 < stops {
                    go(index + 1, window, cx);
                } else if x - from > 40.0 && index > 0 {
                    go(index - 1, window, cx);
                }
            }
        };
        let release_out = release.clone();
        let arrow = |name: &'static str, icon: &'static str, to: usize| {
            let go = go.clone();
            Button::new(sub_id(&self.id, name))
                .icon(icon)
                .variant(ButtonVariant::Secondary)
                .size(Size::Sm)
                .pill()
                .on_click(move |_, window, cx| go(to, window, cx))
        };
        let side = || div().absolute().top(px(self.height / 2.0 - 14.0));

        let press = state.clone();
        let hover = state.clone();
        let keys = go.clone();
        let ring = crate::components::button::focus_ring(&t);
        let viewport = div()
            .id(sub_id(&self.id, "viewport"))
            // Once focused, the left and right arrows turn the slides.
            .tab_index(0)
            .focus_visible(move |s| s.shadow(ring))
            .on_key_down(move |e: &gpui::KeyDownEvent, window, cx| {
                let to = match e.keystroke.key.as_str() {
                    "left" => (index + stops - 1) % stops,
                    "right" => (index + 1) % stops,
                    "home" => 0,
                    "end" => stops - 1,
                    _ => return,
                };
                keys(to, window, cx);
                cx.stop_propagation();
            })
            .relative()
            .w_full()
            .h(px(self.height))
            .overflow_hidden()
            .rounded(px(t.radius + 4.0))
            .bg(t.surface_sunken)
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                let x = f32::from(event.position.x);
                update(&press, cx, |s| s.press = Some(x));
            })
            .on_mouse_up(MouseButton::Left, move |event, window, cx| {
                release(f32::from(event.position.x), window, cx)
            })
            .on_mouse_up_out(MouseButton::Left, move |event, window, cx| {
                release_out(f32::from(event.position.x), window, cx)
            })
            .on_hover(move |over, _, cx| {
                let over = *over;
                update(&hover, cx, |s| s.hover = over);
            })
            .child(probe(&view))
            .child(track.with_spring(
                sub_id(&self.id, "track"),
                motion::spring(motion::SMOOTH, index as f32),
                move |el, v| el.left(px(-v * slide_width)),
            ))
            .child(
                side()
                    .left(px(8.0))
                    .child(arrow("prev", "chevron-left", (index + stops - 1) % stops)),
            )
            .child(
                side()
                    .right(px(8.0))
                    .child(arrow("next", "chevron-right", (index + 1) % stops)),
            );

        let mut dots = div().flex().justify_center().gap(px(6.0));
        for ix in 0..stops.min(self.count) {
            let go = go.clone();
            let color = if ix == index { t.accent } else { t.border_strong };
            dots = dots.child(
                div()
                    .id(sub_id(&self.id, format_args!("dot-{ix}")))
                    .h(px(7.0))
                    .rounded_full()
                    .bg(color)
                    .cursor_pointer()
                    .on_click(move |_, window, cx| go(ix, window, cx))
                    .with_spring(
                        sub_id(&self.id, format_args!("dot-width-{ix}")),
                        motion::spring(motion::SNAPPY, if ix == index { 20.0 } else { 7.0 }),
                        |el, w| el.w(px(w.max(4.0))),
                    ),
            );
        }

        div()
            .flex()
            .flex_col()
            .w_full()
            .gap_2()
            .child(viewport)
            .child(dots)
    }
}

// CompareSlider

/// Carried while the divider is dragged.
#[derive(Clone)]
struct CompareDrag(ElementId);

impl gpui::Render for CompareDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

/// Two views of one thing with a divider to drag between them.
#[derive(IntoElement)]
pub struct CompareSlider {
    id: ElementId,
    before: Option<AnyElement>,
    after: Option<AnyElement>,
    width: f32,
    height: f32,
}

impl CompareSlider {
    pub fn new(id: impl Into<ElementId>) -> Self {
        CompareSlider {
            id: id.into(),
            before: None,
            after: None,
            width: 360.0,
            height: 180.0,
        }
    }

    /// Shown left of the divider. It is drawn at the full size of the slider.
    pub fn before(mut self, content: impl IntoElement) -> Self {
        self.before = Some(content.into_any_element());
        self
    }

    /// Shown right of the divider.
    pub fn after(mut self, content: impl IntoElement) -> Self {
        self.after = Some(content.into_any_element());
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
}

impl RenderOnce for CompareSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (w, h) = (self.width, self.height);
        let split = keyed(sub_id(&self.id, "split"), window, cx, || 0.5f32);
        let place = trigger_bounds(sub_id(&self.id, "place"), window, cx);
        let x = *split.read(cx) * w;
        let drag = CompareDrag(self.id.clone());
        let id = self.id.clone();
        let (down, moved, origin) = (split.clone(), split.clone(), place.clone());

        div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .w(px(w))
            .h(px(h))
            .overflow_hidden()
            .rounded(px(t.radius))
            .cursor_ew_resize()
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                let left = origin.read(cx).0.origin.x;
                let at = (f32::from(event.position.x - left) / w).clamp(0.0, 1.0);
                update(&down, cx, |s| *s = at);
            })
            .on_drag(drag, |drag, _, _, cx| cx.new(|_| drag.clone()))
            .on_drag_move::<CompareDrag>(move |event: &DragMoveEvent<CompareDrag>, _, cx| {
                if event.drag(cx).0 != id {
                    return;
                }
                let at = (f32::from(event.event.position.x - event.bounds.origin.x) / w).clamp(0.0, 1.0);
                update(&moved, cx, |s| *s = at);
            })
            .child(probe(&place))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(px(w))
                    .h(px(h))
                    .children(self.after),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(px(x))
                    .h(px(h))
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .w(px(w))
                            .h(px(h))
                            .children(self.before),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left(px(x - 1.0))
                    .w(px(2.0))
                    .h(px(h))
                    .bg(t.accent_fg),
            )
            .child(
                div()
                    .absolute()
                    .left(px(x - 14.0))
                    .top(px(h / 2.0 - 14.0))
                    .size(px(28.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(t.accent)
                    .shadow(t.shadow_md())
                    .child(Icon::new("chevrons-left-right").size(16.0).color(t.accent_fg)),
            )
    }
}

// Confetti

const CONFETTI_LIFE: f32 = 2.4;

struct Burst {
    fired: usize,
    start: Option<Instant>,
}

/// Throws paper from the middle of its content each time `fire` changes.
#[derive(IntoElement)]
pub struct Confetti {
    id: ElementId,
    fire: usize,
    pieces: u32,
    children: Vec<AnyElement>,
}

impl Confetti {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Confetti {
            id: id.into(),
            fire: 0,
            pieces: 90,
            children: Vec::new(),
        }
    }

    /// Count up to set off a burst; zero is quiet.
    pub fn fire(mut self, count: usize) -> Self {
        self.fire = count;
        self
    }

    pub fn pieces(mut self, pieces: u32) -> Self {
        self.pieces = pieces;
        self
    }
}

impl RenderOnce for Confetti {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let burst = keyed(sub_id(&self.id, "burst"), window, cx, || Burst {
            fired: 0,
            start: None,
        });
        let fire = self.fire;
        if burst.read(cx).fired != fire {
            burst.update(cx, |b, _| {
                b.fired = fire;
                b.start = (fire > 0).then(Instant::now);
            });
        }
        let age = burst
            .read(cx)
            .start
            .map(|s| s.elapsed().as_secs_f32())
            .filter(|age| *age < CONFETTI_LIFE && !cx.reduce_motion());

        let root = div().relative().flex_none().children(self.children);
        let Some(age) = age else {
            return root;
        };
        window.request_animation_frame();
        let colors: Vec<Hsla> = (0..8).map(|i| t.series(i)).collect();
        let pieces = self.pieces;
        let seed = fire as u32 * 7919;
        let paper = overlay_canvas(move |bounds, window, _| {
            let center = bounds.center();
            let fade = ((CONFETTI_LIFE - age) / 0.7).clamp(0.0, 1.0);
            for i in 0..pieces {
                let r = |k: u32| noise(seed.wrapping_add(i * 17 + k));
                let angle = -PI / 2.0 + (r(1) - 0.5) * 2.4;
                let speed = 260.0 + r(2) * 420.0;
                // Air drag slows the throw, gravity takes over.
                let travel = speed * (1.0 - (-2.2 * age).exp()) / 2.2;
                let x = angle.cos() * travel + (age * 5.0 + r(3) * 6.0).sin() * 6.0 * age;
                let y = angle.sin() * travel + 170.0 * age * age;
                let spin = r(4) * 6.0 + age * (r(5) - 0.5) * 14.0;
                let half_w = 0.6 + 3.4 * (age * (4.0 + r(6) * 8.0)).cos().abs();
                let half_h = 2.6;
                let (sin, cos) = spin.sin_cos();
                let corner = |u: f32, v: f32| at(center, x + u * cos - v * sin, y + u * sin + v * cos);
                let mut path = PathBuilder::fill();
                path.move_to(corner(-half_w, -half_h));
                path.line_to(corner(half_w, -half_h));
                path.line_to(corner(half_w, half_h));
                path.line_to(corner(-half_w, half_h));
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, colors[i as usize % colors.len()].opacity(fade));
                }
            }
        });
        // Deferred, so the paper flies over whatever comes after.
        root.child(deferred(paper).with_priority(5))
    }
}

// Ambient fields

fn field(t: &Theme, height: f32, effect: impl IntoElement, children: Vec<AnyElement>) -> gpui::Div {
    div()
        .relative()
        .w_full()
        .h(px(height))
        .overflow_hidden()
        .rounded(px(t.radius + 4.0))
        .bg(t.surface_sunken)
        .child(effect)
        .child(
            div()
                .relative()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2()
                .children(children),
        )
}

/// Drifting dots joined by faint lines, which move away from the pointer.
#[derive(IntoElement)]
pub struct Particles {
    id: ElementId,
    count: u32,
    height: f32,
    links: bool,
    children: Vec<AnyElement>,
}

impl Particles {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Particles {
            id: id.into(),
            count: 55,
            height: 220.0,
            links: true,
            children: Vec::new(),
        }
    }

    /// At most 120.
    pub fn count(mut self, count: u32) -> Self {
        self.count = count.min(120);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn links(mut self, links: bool) -> Self {
        self.links = links;
        self
    }
}

impl RenderOnce for Particles {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let elapsed = clock(&self.id, window, cx);
        let elapsed = if cx.reduce_motion() { 0.0 } else { elapsed };
        next_frame(window, cx);
        let (count, links) = (self.count, self.links);
        let (accent, ink) = (t.accent, t.fg);
        let dots = overlay_canvas(move |bounds, window, _| {
            let (w, h) = extent(bounds);
            let (mx, my) = xy(window.mouse_position() - bounds.origin);
            let points: Vec<(f32, f32)> = (0..count)
                .map(|i| {
                    let x = (noise(i * 4) + (noise(i * 4 + 1) - 0.5) * 0.04 * elapsed).rem_euclid(1.0);
                    let y = (noise(i * 4 + 2) + (noise(i * 4 + 3) - 0.5) * 0.06 * elapsed).rem_euclid(1.0);
                    let (mut x, mut y) = (x * w, y * h);
                    let (dx, dy) = (x - mx, y - my);
                    let d = dx.hypot(dy);
                    if d > 0.1 && d < 80.0 {
                        let push = (80.0 - d) * 0.45 / d;
                        x += dx * push;
                        y += dy * push;
                    }
                    (x, y)
                })
                .collect();
            for (i, &(x, y)) in points.iter().enumerate() {
                if links {
                    for &(ox, oy) in &points[i + 1..] {
                        let d = (x - ox).hypot(y - oy);
                        if d < 70.0 {
                            let segment = [at(bounds.origin, x, y), at(bounds.origin, ox, oy)];
                            line(window, &segment, 1.0, accent.opacity(0.35 * (1.0 - d / 70.0)));
                        }
                    }
                }
                let radius = 1.0 + noise(i as u32 + 900) * 1.6;
                dot(window, at(bounds.origin, x, y), radius, ink.opacity(0.55));
            }
        });
        field(&t, self.height, dots, self.children)
    }
}

/// Streaks falling across a dark field.
#[derive(IntoElement)]
pub struct Meteors {
    id: ElementId,
    count: u32,
    height: f32,
    children: Vec<AnyElement>,
}

impl Meteors {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Meteors {
            id: id.into(),
            count: 14,
            height: 220.0,
            children: Vec::new(),
        }
    }

    pub fn count(mut self, count: u32) -> Self {
        self.count = count;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

impl RenderOnce for Meteors {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let elapsed = clock(&self.id, window, cx);
        let elapsed = if cx.reduce_motion() { 0.0 } else { elapsed };
        next_frame(window, cx);
        let count = self.count;
        let (tail, head) = (t.accent, t.fg);
        let sky = overlay_canvas(move |bounds, window, _| {
            let (w, h) = extent(bounds);
            // Down and to the left.
            let (dx, dy) = (-0.64f32, 0.77f32);
            for i in 0..count {
                let period = 2.2 + noise(i * 3) * 3.5;
                let run = (elapsed / period + noise(i * 3 + 1)).fract();
                let travel = run * (h * 1.8 + 160.0);
                let x = noise(i * 3 + 2) * (w + h) + dx * travel;
                let y = -30.0 + dy * travel;
                let length = 50.0 + noise(i + 500) * 60.0;
                const PIECES: usize = 8;
                for k in 0..PIECES {
                    let a = k as f32 / PIECES as f32 * length;
                    let b = (k + 1) as f32 / PIECES as f32 * length;
                    let segment = [
                        at(bounds.origin, x - dx * a, y - dy * a),
                        at(bounds.origin, x - dx * b, y - dy * b),
                    ];
                    let fade = 1.0 - k as f32 / PIECES as f32;
                    line(window, &segment, 1.2, tail.opacity(fade * fade));
                }
                dot(window, at(bounds.origin, x, y), 1.4, head);
            }
        });
        field(&t, self.height, sky, self.children)
    }
}

// Orbits and beams

struct Ring {
    radius: f32,
    period: f32,
    icons: Vec<SharedString>,
}

/// Icons circling a centre on one or more rings.
#[derive(IntoElement)]
pub struct OrbitingIcons {
    id: ElementId,
    center: SharedString,
    rings: Vec<Ring>,
}

impl OrbitingIcons {
    pub fn new(id: impl Into<ElementId>) -> Self {
        OrbitingIcons {
            id: id.into(),
            center: "sparkles".into(),
            rings: Vec::new(),
        }
    }

    pub fn center(mut self, icon: impl Into<SharedString>) -> Self {
        self.center = icon.into();
        self
    }

    /// `period` is the seconds per lap; a negative one turns the other way.
    pub fn ring(mut self, radius: f32, period: f32, icons: &[&'static str]) -> Self {
        self.rings.push(Ring {
            radius,
            period,
            icons: icons.iter().map(|i| SharedString::from(*i)).collect(),
        });
        self
    }
}

fn badge(t: &Theme, x: f32, y: f32, d: f32, icon: SharedString, color: Hsla) -> gpui::Div {
    div()
        .absolute()
        .left(px(x - d / 2.0))
        .top(px(y - d / 2.0))
        .size(px(d))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(t.border_strong)
        .bg(t.surface_raised)
        .shadow(t.shadow_sm())
        .child(Icon::new(icon).size(d * 0.48).color(color))
}

impl RenderOnce for OrbitingIcons {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let elapsed = clock(&self.id, window, cx);
        let elapsed = if cx.reduce_motion() { 0.0 } else { elapsed };
        next_frame(window, cx);
        let side = self.rings.iter().map(|r| r.radius).fold(30.0, f32::max) * 2.0 + 44.0;
        let mid = side / 2.0;
        let mut root = div().relative().flex_none().size(px(side));
        for ring in &self.rings {
            root = root.child(
                div()
                    .absolute()
                    .left(px(mid - ring.radius))
                    .top(px(mid - ring.radius))
                    .size(px(ring.radius * 2.0))
                    .rounded_full()
                    .border_1()
                    .border_color(t.border),
            );
        }
        for (r, ring) in self.rings.into_iter().enumerate() {
            let count = ring.icons.len().max(1) as f32;
            let turn = if ring.period == 0.0 {
                0.0
            } else {
                elapsed / ring.period
            };
            for (i, icon) in ring.icons.into_iter().enumerate() {
                let angle = 2.0 * PI * (turn + i as f32 / count);
                root = root.child(badge(
                    &t,
                    mid + angle.cos() * ring.radius,
                    mid + angle.sin() * ring.radius,
                    34.0,
                    icon,
                    t.series(r + i),
                ));
            }
        }
        root.child(badge(&t, mid, mid, 54.0, self.center, t.accent))
    }
}

/// Nodes joined by curves with light running along them.
#[derive(IntoElement)]
pub struct AnimatedBeam {
    id: ElementId,
    width: f32,
    height: f32,
    nodes: Vec<(f32, f32, SharedString)>,
    links: Vec<(usize, usize, f32)>,
}

impl AnimatedBeam {
    pub fn new(id: impl Into<ElementId>) -> Self {
        AnimatedBeam {
            id: id.into(),
            width: 420.0,
            height: 200.0,
            nodes: Vec::new(),
            links: Vec::new(),
        }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// An icon at a place given as fractions of the size. Nodes are numbered from zero.
    pub fn node(mut self, x: f32, y: f32, icon: impl Into<SharedString>) -> Self {
        self.nodes.push((x, y, icon.into()));
        self
    }

    /// Light runs from node `from` to node `to`, along a curve bowed by `bend` pixels.
    pub fn link(mut self, from: usize, to: usize, bend: f32) -> Self {
        self.links.push((from, to, bend));
        self
    }
}

impl RenderOnce for AnimatedBeam {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let elapsed = clock(&self.id, window, cx);
        let elapsed = if cx.reduce_motion() { 0.0 } else { elapsed };
        next_frame(window, cx);
        let (w, h) = (self.width, self.height);
        let curves: Vec<[(f32, f32); 3]> = self
            .links
            .iter()
            .filter_map(|&(a, b, bend)| {
                let a = self.nodes.get(a)?;
                let b = self.nodes.get(b)?;
                let (a, b) = ((a.0 * w, a.1 * h), (b.0 * w, b.1 * h));
                let control = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0 - bend);
                Some([a, control, b])
            })
            .collect();
        let (base, from, to) = (t.border_strong, t.accent, t.info);
        let beams = overlay_canvas(move |bounds, window, _| {
            for (i, [a, c, b]) in curves.into_iter().enumerate() {
                let on_curve = |s: f32| {
                    let u = 1.0 - s;
                    at(
                        bounds.origin,
                        u * u * a.0 + 2.0 * u * s * c.0 + s * s * b.0,
                        u * u * a.1 + 2.0 * u * s * c.1 + s * s * b.1,
                    )
                };
                let whole: Vec<_> = (0..=40).map(|k| on_curve(k as f32 / 40.0)).collect();
                line(window, &whole, 1.5, base.opacity(0.7));
                const PIECES: usize = 14;
                const LENGTH: f32 = 0.3;
                let head = (elapsed / 2.4 + i as f32 * 0.23).fract() * (1.0 + LENGTH);
                for k in 0..PIECES {
                    let tail = head - LENGTH + LENGTH * k as f32 / PIECES as f32;
                    let s0 = tail.clamp(0.0, 1.0);
                    let s1 = (tail + LENGTH / PIECES as f32).clamp(0.0, 1.0);
                    if s1 <= s0 {
                        continue;
                    }
                    let glow = (k + 1) as f32 / PIECES as f32;
                    let segment = [on_curve(s0), on_curve((s0 + s1) / 2.0), on_curve(s1)];
                    line(window, &segment, 2.5, motion::mix(from, to, glow).opacity(glow));
                }
            }
        });
        let ink = t.fg;
        div()
            .relative()
            .flex_none()
            .w(px(w))
            .h(px(h))
            .child(beams)
            .children(
                self.nodes
                    .into_iter()
                    .map(|(x, y, icon)| badge(&t, x * w, y * h, 44.0, icon, ink)),
            )
    }
}

// Pointer play

/// Pulls its content toward a pointer that comes near.
#[derive(IntoElement)]
pub struct Magnetic {
    id: ElementId,
    reach: f32,
    strength: f32,
    children: Vec<AnyElement>,
}

impl Magnetic {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Magnetic {
            id: id.into(),
            reach: 36.0,
            strength: 0.35,
            children: Vec::new(),
        }
    }

    /// How far outside the content the pull starts. This space is kept clear around it.
    pub fn reach(mut self, pixels: f32) -> Self {
        self.reach = pixels;
        self
    }

    /// The share of the pointer's distance the content follows, 0 to 1.
    pub fn strength(mut self, strength: f32) -> Self {
        self.strength = strength.clamp(0.0, 1.0);
        self
    }
}

impl RenderOnce for Magnetic {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pull = keyed(sub_id(&self.id, "pull"), window, cx, || (0.0f32, 0.0f32));
        let area = trigger_bounds(sub_id(&self.id, "area"), window, cx);
        let (x, y) = *pull.read(cx);
        let strength = if cx.reduce_motion() { 0.0 } else { self.strength };
        let (moved, left, bounds) = (pull.clone(), pull.clone(), area.clone());
        let children = self.children;
        let vertical = div().relative().children(children).with_spring(
            sub_id(&self.id, "y"),
            motion::spring(motion::BOUNCY, y),
            |el, v| el.top(px(v)),
        );
        let both = div().relative().child(vertical).with_spring(
            sub_id(&self.id, "x"),
            motion::spring(motion::BOUNCY, x),
            |el, v| el.left(px(v)),
        );
        div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .p(px(self.reach))
            .on_mouse_move(move |event, _, cx| {
                let center = bounds.read(cx).0.center();
                let (x, y) = xy(event.position - center);
                update(&moved, cx, |p| *p = (x * strength, y * strength));
            })
            .on_hover(move |over, _, cx| {
                if !*over {
                    update(&left, cx, |p| *p = (0.0, 0.0));
                }
            })
            .child(probe(&area))
            .child(both)
    }
}

type Scaled = Rc<dyn Fn(f32, &mut Window, &mut App) -> AnyElement + 'static>;

/// A magnifying glass over content that can draw itself at any scale.
#[derive(IntoElement)]
pub struct Lens {
    id: ElementId,
    content: Scaled,
    width: f32,
    height: f32,
    zoom: f32,
    glass: f32,
}

impl Lens {
    /// GPUI cannot scale a finished element, so `content` is asked to draw itself at a
    /// given scale: it is called with 1.0 for the page and with the zoom for the glass.
    pub fn new(
        id: impl Into<ElementId>,
        width: f32,
        height: f32,
        content: impl Fn(f32, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Lens {
            id: id.into(),
            content: Rc::new(content),
            width,
            height,
            zoom: 2.0,
            glass: 110.0,
        }
    }

    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = zoom.max(1.0);
        self
    }

    /// Side of the square glass.
    pub fn glass(mut self, side: f32) -> Self {
        self.glass = side;
        self
    }
}

impl RenderOnce for Lens {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let pointer = keyed(sub_id(&self.id, "pointer"), window, cx, || None::<(f32, f32)>);
        let place = trigger_bounds(sub_id(&self.id, "place"), window, cx);
        let seen = *pointer.read(cx);
        let (w, h, zoom, glass) = (self.width, self.height, self.zoom, self.glass);
        let page = (self.content)(1.0, window, cx);
        let close = seen.map(|_| (self.content)(zoom, window, cx));
        let (moved, left, origin) = (pointer.clone(), pointer.clone(), place.clone());
        div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .w(px(w))
            .h(px(h))
            .overflow_hidden()
            .rounded(px(t.radius))
            .bg(t.surface_sunken)
            .cursor_crosshair()
            .on_mouse_move(move |event, _, cx| {
                let at = xy(event.position - origin.read(cx).0.origin);
                update(&moved, cx, |p| *p = Some(at));
            })
            .on_hover(move |over, _, cx| {
                if !*over {
                    update(&left, cx, |p| *p = None);
                }
            })
            .child(probe(&place))
            .child(div().absolute().top_0().left_0().w(px(w)).h(px(h)).child(page))
            .when_some(seen.zip(close), |d, ((x, y), close)| {
                // Two pixels of border sit between the glass edge and what it shows.
                let inner = glass / 2.0 - 2.0;
                d.child(
                    div()
                        .absolute()
                        .left(px(x - glass / 2.0))
                        .top(px(y - glass / 2.0))
                        .size(px(glass))
                        .overflow_hidden()
                        .rounded(px(8.0))
                        .border_2()
                        .border_color(t.accent)
                        .bg(t.surface_sunken)
                        .shadow(t.shadow_lg())
                        .child(
                            div()
                                .absolute()
                                .left(px(inner - x * zoom))
                                .top(px(inner - y * zoom))
                                .w(px(w * zoom))
                                .h(px(h * zoom))
                                .child(close),
                        ),
                )
            })
    }
}
