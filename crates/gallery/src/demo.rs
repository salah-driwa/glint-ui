//! What a gallery page is made of.

use glint::prelude::*;

pub type Render = fn(&mut Window, &mut App) -> AnyElement;

/// One card in the gallery.
pub struct Demo {
    pub name: &'static str,
    pub summary: &'static str,
    pub render: Render,
}

pub fn demo(name: &'static str, summary: &'static str, render: Render) -> Demo {
    Demo {
        name,
        summary,
        render,
    }
}

/// Variants side by side, wrapping.
pub fn row() -> gpui::Div {
    div().flex().flex_wrap().items_center().gap_3()
}

/// Variants one under another.
pub fn column() -> gpui::Div {
    div().flex().flex_col().gap_3()
}

/// A small caption above or beside a variant.
pub fn label(text: impl Into<SharedString>, cx: &App) -> gpui::Div {
    div()
        .text_size(px(11.0))
        .text_color(cx.theme().fg_subtle)
        .child(text.into())
}
