//! Text editing state, taken from `gpui-kit`, kept alive by element id.
//!
//! Draw it with `gpui_kit::component::input::Input::new(&state).appearance(false).bordered(false)`
//! (or `Textarea`) inside a frame Glint styles itself. Read it with `state.read(cx).value()`.

use gpui::{App, ElementId, Entity, SharedString, Window};
pub use gpui_kit::component::input::{EditorState, Input, InputState, Textarea, TextareaState};

pub fn text_state(
    id: impl Into<ElementId>,
    placeholder: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    let placeholder = placeholder.into();
    window.use_keyed_state(id.into(), cx, move |window, cx| {
        InputState::new(window, cx).placeholder(placeholder)
    })
}

pub fn masked_state(
    id: impl Into<ElementId>,
    placeholder: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    let placeholder = placeholder.into();
    window.use_keyed_state(id.into(), cx, move |window, cx| {
        InputState::new(window, cx).placeholder(placeholder).masked(true)
    })
}

pub fn textarea_state(
    id: impl Into<ElementId>,
    placeholder: impl Into<SharedString>,
    (min_rows, max_rows): (usize, usize),
    window: &mut Window,
    cx: &mut App,
) -> Entity<TextareaState> {
    let placeholder = placeholder.into();
    window.use_keyed_state(id.into(), cx, move |window, cx| {
        TextareaState::new(window, cx)
            .auto_grow(min_rows, max_rows)
            .placeholder(placeholder)
    })
}
