//! Lucide icons by name, e.g. `Icon::new("check")`.

use gpui::{
    AnimationExt as _, App, Hsla, IntoElement, RenderOnce, SharedString, Styled, Transformation, Window,
    percentage, prelude::FluentBuilder as _, px, svg,
};

use crate::{motion, theme::ActiveTheme as _};

#[derive(IntoElement)]
pub struct Icon {
    name: SharedString,
    size: f32,
    color: Option<Hsla>,
    rotate: f32,
    spin: bool,
}

impl Icon {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Icon {
            name: name.into(),
            size: 16.0,
            color: None,
            rotate: 0.0,
            spin: false,
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Turn by this fraction of a full circle.
    pub fn rotate(mut self, turns: f32) -> Self {
        self.rotate = turns;
        self
    }

    /// Turn for ever.
    pub fn spin(mut self) -> Self {
        self.spin = true;
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(cx.theme().fg);
        let rotate = self.rotate;
        let base = svg()
            .path(SharedString::from(format!("icons/{}.svg", self.name)))
            .size(px(self.size))
            .flex_none()
            .text_color(color)
            .when(rotate != 0.0, |s| {
                s.with_transformation(Transformation::rotate(percentage(rotate.rem_euclid(1.0))))
            });
        if self.spin {
            base.with_animation(
                SharedString::from(format!("spin-{}", self.name)),
                motion::looping(900),
                |s, t| s.with_transformation(Transformation::rotate(percentage(t))),
            )
            .into_any_element()
        } else {
            base.into_any_element()
        }
    }
}
