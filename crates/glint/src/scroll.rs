//! A scrollbar you can style, and a scrolling box that carries one.
//!
//! `ScrollView::new("list").style(ScrollbarStyle::default().width(10.)).child(..)` is the easy way.
//! `Scrollbar::new("bar", &handle)` draws a bar for a handle you own; put it in a `.relative()`
//! parent over the scrolling element.

use gpui::{
    AnyElement, App, Bounds, CursorStyle, DispatchPhase, ElementId, HitboxBehavior, Hsla, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce,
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
    /// Corner radius; `None` gives a pill.
    pub radius: Option<f32>,
    /// Gap to the edges of the area.
    pub inset: f32,
    pub min_thumb: f32,
    pub visibility: ScrollbarVisibility,
}

impl Default for ScrollbarStyle {
    fn default() -> Self {
        ScrollbarStyle {
            width: 8.0,
            hover_width: 12.0,
            thumb: None,
            thumb_hover: None,
            track: None,
            radius: None,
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

fn geometry(handle: &ScrollHandle, track: Pixels, min_thumb: f32) -> Option<Geometry> {
    let max = handle.max_offset().y;
    let view = handle.bounds().size.height;
    if max <= px(0.5) || view <= px(0.0) || track <= px(0.0) {
        return None;
    }
    let share = view / (view + max);
    let length = (track * share).max(px(min_thumb)).min(track);
    let travel = track - length;
    let done = ((-handle.offset().y) / max).clamp(0.0, 1.0);
    Some(Geometry {
        top: travel * done,
        length,
        travel,
        max,
    })
}

fn scroll_to(handle: &ScrollHandle, geo: &Geometry, thumb_top: Pixels) {
    let done = if geo.travel > px(0.0) {
        (thumb_top / geo.travel).clamp(0.0, 1.0)
    } else {
        0.0
    };
    handle.set_offset(point(handle.offset().x, -(geo.max * done)));
}

#[derive(IntoElement)]
pub struct Scrollbar {
    id: ElementId,
    handle: ScrollHandle,
    style: ScrollbarStyle,
}

impl Scrollbar {
    pub fn new(id: impl Into<ElementId>, handle: &ScrollHandle) -> Self {
        Scrollbar {
            id: id.into(),
            handle: handle.clone(),
            style: ScrollbarStyle::default(),
        }
    }

    pub fn style(mut self, style: ScrollbarStyle) -> Self {
        self.style = style;
        self
    }
}

impl RenderOnce for Scrollbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let state = keyed(sub_id(&self.id, "bar"), window, cx, BarState::default);
        let (style, handle) = (self.style, self.handle);
        let thumb = style.thumb.unwrap_or(t.fg_subtle.opacity(0.45));
        let thumb_hover = style.thumb_hover.unwrap_or(t.accent);
        let track = style.track;

        // Spans the whole area so hover can be told; only the strip at the right is drawn.
        canvas(
            move |bounds, window, _cx| {
                let strip = Bounds::new(
                    point(
                        bounds.right() - px(style.hover_width + style.inset * 2.0),
                        bounds.top(),
                    ),
                    size(px(style.hover_width + style.inset * 2.0), bounds.size.height),
                );
                window.insert_hitbox(strip, HitboxBehavior::Normal)
            },
            move |bounds, hitbox, window, cx| {
                let (dragging, hovered, area_hovered) = {
                    let s = state.read(cx);
                    (s.grab.is_some(), s.hovered, s.area_hovered)
                };
                let track_top = bounds.top() + px(style.inset);
                let height = bounds.size.height - px(style.inset * 2.0);
                let Some(geo) = geometry(&handle, height, style.min_thumb) else {
                    return;
                };
                let active = dragging || hovered;
                let width = px(if active { style.hover_width } else { style.width });
                let left = bounds.right() - width - px(style.inset);
                let drawn = style.visibility == ScrollbarVisibility::Always || area_hovered || active;
                if drawn {
                    let radius = style.radius.map(px).unwrap_or(width / 2.0);
                    if let Some(color) = track {
                        let area = Bounds::new(point(left, track_top), size(width, height));
                        window.paint_quad(fill(area, color).corner_radii(radius));
                    }
                    let area = Bounds::new(point(left, track_top + geo.top), size(width, geo.length));
                    let color = if active { thumb_hover } else { thumb };
                    window.paint_quad(fill(area, color).corner_radii(radius));
                    window.set_cursor_style(CursorStyle::Arrow, &hitbox);
                }

                let (s, h) = (state.clone(), handle.clone());
                window.on_mouse_event(move |e: &MouseDownEvent, phase, _window, cx| {
                    let on_strip = e.position.x >= left - px(style.inset)
                        && e.position.x <= bounds.right()
                        && e.position.y >= bounds.top()
                        && e.position.y <= bounds.bottom();
                    if phase != DispatchPhase::Capture || e.button != MouseButton::Left || !on_strip {
                        return;
                    }
                    let Some(geo) = geometry(&h, height, style.min_thumb) else {
                        return;
                    };
                    let at = e.position.y - track_top;
                    let grab = if at >= geo.top && at <= geo.top + geo.length {
                        at - geo.top
                    } else {
                        // A click on the track jumps there, holding the thumb by its middle.
                        scroll_to(&h, &geo, at - geo.length / 2.0);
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
                        } else if let Some(geo) = geometry(&h, height, style.min_thumb) {
                            scroll_to(&h, &geo, e.position.y - track_top - grab);
                            window.refresh();
                        }
                        return;
                    }
                    let inside = bounds.contains(&e.position);
                    let on_bar = inside && e.position.x >= left - px(style.inset);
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
}

impl ScrollView {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ScrollView {
            id: id.into(),
            handle: None,
            style: ScrollbarStyle::default(),
            height: None,
            children: Vec::new(),
        }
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
        div()
            .relative()
            .w_full()
            .min_h_0()
            .map(|d| match self.height {
                Some(height) => d.h(px(height)),
                None => d.flex_1().h_full(),
            })
            .child(
                div()
                    .id(sub_id(&self.id, "view"))
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&handle)
                    .children(self.children),
            )
            .child(Scrollbar::new(sub_id(&self.id, "scrollbar"), &handle).style(self.style))
    }
}
