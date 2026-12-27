//! Layers that float above the page: popups next to a trigger, and full-window layers.

use gpui::{
    Anchor, AnyElement, App, Bounds, Entity, InteractiveElement as _, IntoElement, ParentElement, Pixels,
    Styled, Window, anchored, canvas, deferred, div, point, px,
};

use crate::state::keyed;

/// Drawing order: later numbers cover earlier ones.
/// Popups sit above dialogs, so a select inside a dialog is not hidden behind it.
pub const MODAL: usize = 20;
pub const POPUP: usize = 26;
pub const TOAST: usize = 30;

/// The last known bounds of a trigger element, in window coordinates.
pub struct TriggerBounds(pub Bounds<Pixels>);

pub fn trigger_bounds(
    id: impl Into<gpui::ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TriggerBounds> {
    keyed(id, window, cx, || TriggerBounds(Bounds::default()))
}

/// Put this as a child of a `.relative()` trigger; it records where the trigger is.
pub fn probe(store: &Entity<TriggerBounds>) -> impl IntoElement {
    let store = store.clone();
    canvas(
        move |bounds, window, cx| {
            if store.read(cx).0 != bounds {
                store.update(cx, |s, _| s.0 = bounds);
                // `notify` during prepaint does not make a new frame by itself.
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Float `content` against the trigger: its `own` corner sits on the trigger's `on` corner,
/// moved by `gap` pixels vertically. It flips to the other side when it does not fit.
pub fn floating(
    trigger: Bounds<Pixels>,
    own: Anchor,
    on: Anchor,
    gap: f32,
    content: impl IntoElement,
) -> AnyElement {
    deferred(
        anchored()
            .anchor(own)
            .attach(trigger, on)
            .offset(point(px(0.0), px(gap)))
            .child(div().occlude().child(content)),
    )
    .with_priority(POPUP)
    .into_any_element()
}

/// Float `content` at a point in the window (context menus).
pub fn at_point(position: gpui::Point<Pixels>, content: impl IntoElement) -> AnyElement {
    deferred(
        anchored()
            .position(position)
            .snap_to_window_with_margin(px(8.0))
            .child(div().occlude().child(content)),
    )
    .with_priority(POPUP)
    .into_any_element()
}

/// A layer the size of the window that swallows the mouse; `content` is placed inside it.
pub fn window_layer(priority: usize, window: &Window, content: impl IntoElement) -> AnyElement {
    let view = window.viewport_size();
    deferred(
        anchored().position(point(px(0.0), px(0.0))).child(
            div()
                .relative()
                .w(view.width)
                .h(view.height)
                .occlude()
                .child(content),
        ),
    )
    .with_priority(priority)
    .into_any_element()
}
