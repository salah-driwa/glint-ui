//! The states every screen has: loading, ready, failed and empty.

use crate::components::feedback::EmptyState;
use crate::prelude::*;

/// Something that is on its way.
pub enum Load<T> {
    Loading,
    Ready(T),
    /// Why it did not arrive.
    Failed(SharedString),
}

impl<T> Load<T> {
    /// The value, once it is there.
    pub fn ready(&self) -> Option<&T> {
        match self {
            Load::Ready(value) => Some(value),
            _ => None,
        }
    }

    /// Draw the state: `waiting` is a skeleton shaped like what `show` draws.
    pub fn view(
        &self,
        waiting: impl FnOnce() -> AnyElement,
        show: impl FnOnce(&T) -> AnyElement,
    ) -> AnyElement {
        match self {
            Load::Loading => waiting(),
            Load::Ready(value) => show(value),
            Load::Failed(why) => problem(why.clone()),
        }
    }
}

/// Something went wrong, and what.
pub fn problem(message: impl Into<SharedString>) -> AnyElement {
    EmptyState::new("load-failed", "Could not load")
        .icon("triangle-alert")
        .tone(Tone::Danger)
        .description(message)
        .into_any_element()
}

/// It loaded, and there is nothing in it.
pub fn nothing(title: impl Into<SharedString>, hint: impl Into<SharedString>) -> AnyElement {
    EmptyState::new("nothing-here", title)
        .icon("inbox")
        .description(hint)
        .into_any_element()
}

/// Which state the preview control forces on every screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Preview {
    /// Show what the app really has.
    #[default]
    Normal,
    /// The skeletons.
    Loading,
    /// The "nothing here" state.
    Empty,
    /// The failed state.
    Error,
}

impl Preview {
    pub const ALL: [Preview; 4] = [Preview::Normal, Preview::Loading, Preview::Empty, Preview::Error];

    pub fn name(self) -> &'static str {
        match self {
            Preview::Normal => "Normal",
            Preview::Loading => "Loading",
            Preview::Empty => "Empty",
            Preview::Error => "Error",
        }
    }
}

impl gpui::Global for Preview {}

/// The forced state; `Normal` unless a preview control changed it.
pub fn preview(cx: &App) -> Preview {
    cx.try_global::<Preview>().copied().unwrap_or_default()
}

pub fn set_preview(state: Preview, cx: &mut App) {
    cx.set_global(state);
    cx.refresh_windows();
}

/// Draw a screen that honours the preview control: `normal` when nothing is forced, else
/// the skeleton from `waiting`, the empty state or the failed state.
pub fn screen(
    cx: &App,
    normal: impl FnOnce() -> AnyElement,
    waiting: impl FnOnce() -> AnyElement,
) -> AnyElement {
    match preview(cx) {
        Preview::Normal => normal(),
        Preview::Loading => waiting(),
        Preview::Empty => nothing("Nothing here yet", "When there is something, it shows up here."),
        Preview::Error => problem("Previewing the error state."),
    }
}

/// The control for the title bar: switches every screen between the four states.
pub fn preview_control(cx: &App) -> impl IntoElement {
    use crate::components::controls::SegmentedControl;
    let at = Preview::ALL.iter().position(|p| *p == preview(cx)).unwrap_or(0);
    let mut control = SegmentedControl::new("preview-control").item_width(62.0).selected(at);
    for p in Preview::ALL {
        control = control.item(p.name());
    }
    control.on_change(|ix, _, cx| set_preview(Preview::ALL[*ix], cx))
}
