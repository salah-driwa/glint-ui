//! Callbacks and the small pieces of state components keep between frames.

use std::rc::Rc;

use gpui::{App, ElementId, Entity, Window};

/// `on_click`-style callback with no value.
pub type Handler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// `on_change`-style callback carrying the new value.
pub type ValueHandler<T> = Rc<dyn Fn(&T, &mut Window, &mut App) + 'static>;

/// State that lives as long as the element with this id is on screen.
pub fn keyed<S: 'static>(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
    init: impl FnOnce() -> S,
) -> Entity<S> {
    window.use_keyed_state(id.into(), cx, |_, _| init())
}

/// Change the state and repaint.
pub fn update<S: 'static>(state: &Entity<S>, cx: &mut App, f: impl FnOnce(&mut S)) {
    state.update(cx, |state, cx| {
        f(state);
        cx.notify();
    });
}

/// A child id made from a component id, e.g. `sub_id(&self.id, "knob")`.
pub fn sub_id(id: &ElementId, part: impl std::fmt::Display) -> ElementId {
    ElementId::Name(format!("{id}-{part}").into())
}
