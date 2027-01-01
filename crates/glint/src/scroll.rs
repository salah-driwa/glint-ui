//! A scrollbar you can style, and a scrolling box that carries one.
//!
//! `ScrollView::new("list").style(ScrollbarStyle::default().width(10.)).child(..)` is the easy way.
//! `Scrollbar::new("bar", &handle)` draws a bar for a handle you own; put it in a `.relative()`
//! parent over the scrolling element.

use gpui::{
    AnyElement, App, Bounds, CursorStyle, DispatchPhase, ElementId, HitboxBehavior, Hsla, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, RenderOnce,
    ScrollHandle, Styled, Window, canvas, div, fill, point, prelude::*, px, size,
};

use crate::{
    state::{keyed, sub_id},
    theme::ActiveTheme as _,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ScrollbarVisibility {
    /// Always drawn.
    #[default]
    Always,
    /// Only while the pointer is over the scrolling area, or while dragging.
    Hover,
}

/// Colours left `None` follow the theme.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ScrollbarStyle {
    pub width: f32,
    /// Width while the pointer is on the bar.
    pub hover_width: f32,
    pub thumb: Option<Hsla>,
    pub thumb_hover: Option<Hsla>,
    pub track: Option<Hsla>,
    /// Corner radius of the thumb, and of the track unless `track_radius` is set; `None` gives
    /// a pill. Never more than half the bar's width.
    pub radius: Option<f32>,
    /// Corner radius of the track; `None` follows the thumb.
    pub track_radius: Option<f32>,
    /// Corner radius of the box around the area, so the ends of the bar stay inside it.
    pub corner_radius: f32,
    /// Gap to the edges of the area.
    pub inset: f32,
    pub min_thumb: f32,
    pub visibility: ScrollbarVisibility,
}

thread_local! {
    static BASE: std::cell::Cell<Option<ScrollbarStyle>> = const { std::cell::Cell::new(None) };
}

/// Restyle every scrollbar that is not given a style of its own: the shell's pages, lists,
/// grids and `ScrollView`s. Call before opening windows, or repaint after.
pub fn set_default_style(style: ScrollbarStyle, cx: &mut gpui::App) {
    BASE.with(|b| b.set(Some(style)));
    cx.refresh_windows();
}

impl Default for ScrollbarStyle {
    fn default() -> Self {
        BASE.with(|b| b.get()).unwrap_or_else(ScrollbarStyle::standard)
    }
}

impl ScrollbarStyle {
    /// The built-in look, whatever `set_default_style` chose.
    pub fn standard() -> Self {
        ScrollbarStyle {
            width: 8.0,
            hover_width: 12.0,
            thumb: None,
            thumb_hover: None,
            track: None,
            radius: None,
            track_radius: None,
            corner_radius: 0.0,
            inset: 2.0,
            min_thumb: 32.0,
            visibility: ScrollbarVisibility::Always,
        }
    }
}

impl ScrollbarStyle {
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self.hover_width = self.hover_width.max(width);
        self
    }

    pub fn hover_width(mut self, width: f32) -> Self {
        self.hover_width = width;
        self
    }

    pub fn thumb(mut self, color: Hsla) -> Self {
        self.thumb = Some(color);
        self
    }

    pub fn thumb_hover(mut self, color: Hsla) -> Self {
        self.thumb_hover = Some(color);
        self
    }

    pub fn track(mut self, color: Hsla) -> Self {
        self.track = Some(color);
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Round the track differently from the thumb.
    pub fn track_radius(mut self, radius: f32) -> Self {
        self.track_radius = Some(radius);
        self
    }

    /// Say how round the box around the scrolling area is, so the bar stops short of its
    /// corners.
    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.corner_radius = radius.max(0.0);
        self
    }

    /// The gap at both ends of the bar: the inset, or more where a rounded corner needs it.
    fn end_gap(&self) -> f32 {
        let (corner, side) = (self.corner_radius, self.inset.max(0.0));
        if side >= corner {
            return side;
        }
        let across = corner - side;
        side.max(corner - (corner * corner - across * across).sqrt() + 1.0)
    }

    pub fn inset(mut self, inset: f32) -> Self {
        self.inset = inset;
        self
    }

    pub fn visibility(mut self, visibility: ScrollbarVisibility) -> Self {
        self.visibility = visibility;
        self
    }
}

#[derive(Default)]
struct BarState {
    /// Distance from the top of the thumb to where it was grabbed.
    grab: Option<Pixels>,
    hovered: bool,
    area_hovered: bool,
}

/// The thumb's place for the current scroll position, or `None` when nothing overflows.
struct Geometry {
    top: Pixels,
    length: Pixels,
    travel: Pixels,
    max: Pixels,
}

/// Swap the axes, so a horizontal bar can be worked out as a vertical one.
fn turn(p: Point<Pixels>, horizontal: bool) -> Point<Pixels> {
    if horizontal { point(p.y, p.x) } else { p }
}

fn turn_bounds(b: Bounds<Pixels>, horizontal: bool) -> Bounds<Pixels> {
    if horizontal {
        Bounds::new(turn(b.origin, true), size(b.size.height, b.size.width))
    } else {
        b
    }
}

fn geometry(
    handle: &ScrollHandle,
    track: Pixels,
    min_thumb: f32,
    horizontal: bool,
) -> Option<Geometry> {
    let max = turn(handle.max_offset(), horizontal).y;
    let view = turn_bounds(handle.bounds(), horizontal).size.height;
    if max <= px(0.5) || view <= px(0.0) || track <= px(0.0) {
        return None;
    }
    let share = view / (view + max);
    let length = (track * share).max(px(min_thumb)).min(track);
    let travel = track - length;
    let done = ((-turn(handle.offset(), horizontal).y) / max).clamp(0.0, 1.0);
    Some(Geometry {
        top: travel * done,
        length,
        travel,
        max,
    })
}

fn scroll_to(handle: &ScrollHandle, geo: &Geometry, thumb_top: Pixels, horizontal: bool) {
    let done = if geo.travel > px(0.0) {
        (thumb_top / geo.travel).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut offset = turn(handle.offset(), horizontal);
    offset.y = -(geo.max * done);
    handle.set_offset(turn(offset, horizontal));
}

#[derive(IntoElement)]
pub struct Scrollbar {
    id: ElementId,
    handle: ScrollHandle,
    style: ScrollbarStyle,
    horizontal: bool,
}

impl Scrollbar {
    pub fn new(id: impl Into<ElementId>, handle: &ScrollHandle) -> Self {
        Scrollbar {
            id: id.into(),
            handle: handle.clone(),
            style: ScrollbarStyle::default(),
            horizontal: false,
        }
    }

    pub fn style(mut self, style: ScrollbarStyle) -> Self {
        self.style = style;
        self
    }

    /// Along the bottom edge, for sideways scrolling.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }
}

impl RenderOnce for Scrollbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let state = keyed(sub_id(&self.id, "bar"), window, cx, BarState::default);
        let (style, handle) = (self.style, self.handle);
        let across = self.horizontal;
        let thumb = style.thumb.unwrap_or(t.fg_subtle.opacity(0.45));
        let thumb_hover = style.thumb_hover.unwrap_or(t.accent);
        let track = style.track;

        // Spans the whole area so hover can be told; only the strip at the right is drawn.
        canvas(
            move |bounds, window, _cx| {
                let bounds = turn_bounds(bounds, across);
                let strip = Bounds::new(
                    point(
                        bounds.right() - px(style.hover_width + style.inset * 2.0),
                        bounds.top(),
                    ),
                    size(px(style.hover_width + style.inset * 2.0), bounds.size.height),
                );
                window.insert_hitbox(turn_bounds(strip, across), HitboxBehavior::Normal)
            },
            move |bounds, hitbox, window, cx| {
                // Everything below is worked out as if the bar were vertical.
                let bounds = turn_bounds(bounds, across);
                let (dragging, hovered, area_hovered) = {
                    let s = state.read(cx);
                    (s.grab.is_some(), s.hovered, s.area_hovered)
                };
                let track_top = bounds.top() + px(style.end_gap());
                let height = bounds.size.height - px(style.end_gap() * 2.0);
                let Some(geo) = geometry(&handle, height, style.min_thumb, across) else {
                    return;
                };
                let active = dragging || hovered;
                // Pointing at the bar never makes it thinner.
                let width = px(if active {
                    style.hover_width.max(style.width)
                } else {
                    style.width
                });
                let left = bounds.right() - width - px(style.inset);
                let drawn = style.visibility == ScrollbarVisibility::Always || area_hovered || active;
                if drawn {
                    // A radius past half the width would distort the shape, so it stops there.
                    let round = |wanted: Option<f32>, length: Pixels| {
                        let half = width.min(length) / 2.0;
                        wanted.map_or(half, |r| px(r).min(half))
                    };
                    if let Some(color) = track {
                        let area = Bounds::new(point(left, track_top), size(width, height));
                        let radius = round(style.track_radius.or(style.radius), height);
                        window.paint_quad(
                            fill(turn_bounds(area, across), color).corner_radii(radius),
                        );
                    }
                    let area = Bounds::new(point(left, track_top + geo.top), size(width, geo.length));
                    let color = if active { thumb_hover } else { thumb };
                    let radius = round(style.radius, geo.length);
                    window.paint_quad(fill(turn_bounds(area, across), color).corner_radii(radius));
                    window.set_cursor_style(CursorStyle::Arrow, &hitbox);
                }

                let (s, h) = (state.clone(), handle.clone());
                window.on_mouse_event(move |e: &MouseDownEvent, phase, _window, cx| {
                    let position = turn(e.position, across);
                    let on_strip = position.x >= left - px(style.inset)
                        && position.x <= bounds.right()
                        && position.y >= bounds.top()
                        && position.y <= bounds.bottom();
                    if phase != DispatchPhase::Capture || e.button != MouseButton::Left || !on_strip {
                        return;
                    }
                    let Some(geo) = geometry(&h, height, style.min_thumb, across) else {
                        return;
                    };
                    let at = position.y - track_top;
                    let grab = if at >= geo.top && at <= geo.top + geo.length {
                        at - geo.top
                    } else {
                        // A click on the track jumps there, holding the thumb by its middle.
                        scroll_to(&h, &geo, at - geo.length / 2.0, across);
                        geo.length / 2.0
                    };
                    s.update(cx, |s, cx| {
                        s.grab = Some(grab);
                        cx.notify();
                    });
                    cx.stop_propagation();
                });

                let (s, h) = (state.clone(), handle.clone());
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble {
                        return;
                    }
                    if let Some(grab) = s.read(cx).grab {
                        if e.pressed_button != Some(MouseButton::Left) {
                            s.update(cx, |s, cx| {
                                s.grab = None;
                                cx.notify();
                            });
                        } else if let Some(geo) = geometry(&h, height, style.min_thumb, across) {
                            let at = turn(e.position, across).y;
                            scroll_to(&h, &geo, at - track_top - grab, across);
                            window.refresh();
                        }
                        return;
                    }
                    let position = turn(e.position, across);
                    let inside = bounds.contains(&position);
                    let on_bar = inside && position.x >= left - px(style.inset);
                    if s.read(cx).hovered != on_bar || s.read(cx).area_hovered != inside {
                        s.update(cx, |s, cx| {
                            s.hovered = on_bar;
                            s.area_hovered = inside;
                            cx.notify();
                        });
                    }
                });

                let s = state.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, _, _window, cx| {
                    if s.read(cx).grab.is_some() {
                        s.update(cx, |s, cx| {
                            s.grab = None;
                            cx.notify();
                        });
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

/// A vertically scrolling box with a `Scrollbar`. Give it a height, or let a flex parent size it.
#[derive(IntoElement)]
pub struct ScrollView {
    id: ElementId,
    handle: Option<ScrollHandle>,
    style: ScrollbarStyle,
    height: Option<f32>,
    children: Vec<AnyElement>,
    horizontal: bool,
}

impl ScrollView {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ScrollView {
            id: id.into(),
            handle: None,
            style: ScrollbarStyle::default(),
            height: None,
            children: Vec::new(),
            horizontal: false,
        }
    }

    /// Scroll sideways: the children sit in a row.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// Use your own handle, to scroll from code.
    pub fn handle(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }

    pub fn style(mut self, style: ScrollbarStyle) -> Self {
        self.style = style;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
}

impl ParentElement for ScrollView {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScrollView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = match self.handle {
            Some(handle) => handle,
            None => keyed(sub_id(&self.id, "handle"), window, cx, ScrollHandle::new)
                .read(cx)
                .clone(),
        };
        let across = self.horizontal;
        let bar = Scrollbar::new(sub_id(&self.id, "scrollbar"), &handle).style(self.style);
        div()
            .relative()
            .w_full()
            .min_h_0()
            .map(|d| match self.height {
                Some(height) => d.h(px(height)),
                // A sideways strip is as tall as what it holds.
                None => d.when(!across, |d| d.flex_1().h_full()),
            })
            .child(
                div()
                    .id(sub_id(&self.id, "view"))
                    .w_full()
                    .when(!across || self.height.is_some(), |d| d.h_full())
                    .map(|d| {
                        if across {
                            d.flex().overflow_x_scroll()
                        } else {
                            d.overflow_y_scroll()
                        }
                    })
                    .track_scroll(&handle)
                    .children(self.children),
            )
            .child(if across { bar.horizontal() } else { bar })
    }
}
