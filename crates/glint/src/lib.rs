//! Glint: animated components for GPUI.

pub mod components;
#[cfg(all(feature = "desktop", not(target_family = "wasm")))]
pub mod desktop;
pub mod fx;
pub mod icon;
pub mod input;
pub mod motion;
pub mod overlay;
pub mod presence;
pub mod reveal;
pub mod scroll;
pub mod state;
pub mod theme;

use gpui::App;

/// Call once before opening windows. Needs `gpui_kit::assets::AllAssets` for the icons.
pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    theme::init(cx);
}

/// What almost every file using Glint needs.
pub mod prelude {
    pub use crate::icon::Icon;
    pub use crate::motion::{self, lerp};
    pub use crate::state::{Handler, ValueHandler};
    pub use crate::theme::{Accent, ActiveTheme as _, Mode, Theme, Tone};
    pub use gpui::prelude::*;
    pub use gpui::{
        Anchor, AnyElement, App, Bounds, Context, ElementId, Entity, FocusHandle, FontWeight, Hsla,
        MouseButton, Pixels, Point, SharedString, Window, anchored, canvas, deferred, div, hsla,
        linear_color_stop, linear_gradient, point, px, relative, size,
    };
}
