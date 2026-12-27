//! The one button every other component builds with.

use std::rc::Rc;

use gpui::{AnimationExt as _, ClickEvent, prelude::*};

use crate::prelude::*;
use crate::state::{keyed, sub_id, update};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Outline,
    Ghost,
    Soft,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Size {
    Sm,
    #[default]
    Md,
    Lg,
}

impl Size {
    /// Height, side padding, text size.
    pub fn metrics(self) -> (f32, f32, f32) {
        match self {
            Size::Sm => (28.0, 10.0, 12.0),
            Size::Md => (34.0, 14.0, 13.0),
            Size::Lg => (42.0, 20.0, 15.0),
        }
    }
}

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// `Button::new("save").label("Save").icon("check").on_click(|_, window, cx| ..)`.
/// `.tone(Tone::Danger)` recolours any variant.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: Option<SharedString>,
    icon: Option<SharedString>,
    trailing_icon: Option<SharedString>,
    variant: ButtonVariant,
    tone: Tone,
    size: Size,
    pill: bool,
    loading: bool,
    disabled: bool,
    full_width: bool,
    on_click: Option<Click>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Button {
            id: id.into(),
            label: None,
            icon: None,
            trailing_icon: None,
            variant: ButtonVariant::Primary,
            tone: Tone::Accent,
            size: Size::Md,
            pill: false,
            loading: false,
            disabled: false,
            full_width: false,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn trailing_icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.trailing_icon = Some(icon.into());
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn pill(mut self) -> Self {
        self.pill = true;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let hovered = keyed(sub_id(&self.id, "hover"), window, cx, || false);
        let hover = *hovered.read(cx) && !self.disabled && !self.loading;
        let (height, pad, text) = self.size.metrics();
        let tone = match self.tone {
            Tone::Neutral => t.fg,
            other => t.tone(other),
        };
        let on_tone = if self.tone == Tone::Neutral {
            t.bg
        } else {
            t.accent_fg
        };
        let (rest, over, ink) = match self.variant {
            ButtonVariant::Primary => (tone, motion::mix(tone, t.fg, 0.12), on_tone),
            ButtonVariant::Secondary => (t.surface_raised, motion::mix(t.surface_raised, t.fg, 0.08), t.fg),
            ButtonVariant::Outline => (t.surface.opacity(0.0), t.surface_raised, t.fg),
            ButtonVariant::Ghost => (t.surface.opacity(0.0), t.surface_raised, tone),
            ButtonVariant::Soft => (tone.opacity(0.14), tone.opacity(0.24), tone),
        };
        let glow = self.variant == ButtonVariant::Primary;
        let shadow = t.glow(tone, 0.8);
        let busy = self.disabled || self.loading;
        let icon_size = text + 2.0;
        let icon_only = self.label.is_none();

        let face = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .h(px(height))
            .map(|d| if icon_only { d.w(px(height)) } else { d.px(px(pad)) })
            .when(self.full_width, |d| d.w_full())
            .rounded(px(if self.pill { height / 2.0 } else { t.radius - 2.0 }))
            .text_size(px(text))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .when(self.variant == ButtonVariant::Outline, |d| {
                d.border_1().border_color(t.border_strong)
            })
            .when(self.disabled, |d| d.opacity(0.45))
            .when(!busy, |d| {
                d.cursor_pointer().active(|s| s.opacity(0.8).top(px(1.0)))
            })
            .when(self.loading, |d| {
                d.child(Icon::new("loader-circle").size(icon_size).color(ink).spin())
            })
            .when_some(self.icon.filter(|_| !self.loading), |d, name| {
                d.child(Icon::new(name).size(icon_size).color(ink))
            })
            .when_some(self.label, |d, label| d.child(label))
            .when_some(self.trailing_icon, |d, name| {
                d.child(Icon::new(name).size(icon_size).color(ink))
            })
            .on_hover(move |over, _, cx| {
                let over = *over;
                update(&hovered, cx, |h| *h = over);
            })
            .when_some(self.on_click.filter(|_| !busy), |d, click| {
                d.on_click(move |event, window, cx| click(event, window, cx))
            });

        face.with_spring(
            sub_id(&self.id, "fill"),
            motion::spring(motion::SNAPPY, if hover { 1.0 } else { 0.0 }),
            move |face, v| {
                let v = v.clamp(0.0, 1.0);
                face.bg(motion::mix(rest, over, v)).when(glow && v > 0.01, |d| {
                    d.shadow(
                        shadow
                            .into_iter()
                            .map(|mut s| {
                                s.color = s.color.opacity(v);
                                s
                            })
                            .collect(),
                    )
                })
            },
        )
    }
}
