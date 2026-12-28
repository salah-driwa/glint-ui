//! Rich text: Markdown and HTML in Glint's colours, ready for streamed answers.
//!
//! Parsing, layout, selection and the streaming fade are `gpui-base`'s text view; this is the
//! Glint-styled way to use it.

use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash as _, Hasher as _},
    sync::Arc,
    time::Duration,
};

use gpui::{ClipboardItem, HighlightStyle, StyleRefinement, rems};
use gpui_kit::base::{TextView, TextViewMotion, TextViewStyle};

use crate::components::button::{Button, ButtonVariant, Size};
use crate::prelude::*;
use crate::state::{keyed, update};

type LinkHandler = Arc<dyn Fn(&SharedString, &mut Window, &mut App) + Send + Sync>;

/// A Markdown or HTML document. Give the same id each frame and hand it the whole text so far:
/// text that only grew is appended rather than parsed again.
///
/// `Markdown::new("answer", text).streaming(true)`
#[derive(IntoElement)]
pub struct Markdown {
    id: SharedString,
    text: SharedString,
    html: bool,
    streaming: bool,
    selectable: bool,
    scrollable: bool,
    copy_code: bool,
    text_size: f32,
    max_lines: Option<usize>,
    on_link: Option<LinkHandler>,
}

impl Markdown {
    /// Markdown source.
    pub fn new(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Markdown {
            id: id.into(),
            text: text.into(),
            html: false,
            streaming: false,
            selectable: true,
            scrollable: false,
            copy_code: true,
            text_size: 13.0,
            max_lines: None,
            on_link: None,
        }
    }

    /// HTML source.
    pub fn html(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        let mut view = Markdown::new(id, text);
        view.html = true;
        view
    }

    /// Fade in the words that are added, as an answer arrives.
    pub fn streaming(mut self, streaming: bool) -> Self {
        self.streaming = streaming;
        self
    }

    /// Whether the text can be selected with the mouse. On by default.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// The view scrolls its own content; give its parent a height. For long documents.
    pub fn scrollable(mut self) -> Self {
        self.scrollable = true;
        self
    }

    /// The copy button on code blocks. On by default.
    pub fn copy_code(mut self, show: bool) -> Self {
        self.copy_code = show;
        self
    }

    /// Body text size in pixels.
    pub fn text_size(mut self, size: f32) -> Self {
        self.text_size = size;
        self
    }

    /// Cut off after this many lines.
    pub fn max_lines(mut self, lines: usize) -> Self {
        self.max_lines = Some(lines);
        self
    }

    /// Handle link clicks instead of opening the address.
    pub fn on_link(
        mut self,
        f: impl Fn(&SharedString, &mut Window, &mut App) + Send + Sync + 'static,
    ) -> Self {
        self.on_link = Some(Arc::new(f));
        self
    }
}

/// The text view's colours, taken from the Glint theme.
fn style_of(t: &Theme) -> TextViewStyle {
    let corners = StyleRefinement::default().rounded(px(t.radius - 2.0));
    TextViewStyle::default()
        .with_foreground(t.fg)
        .with_muted_foreground(t.fg_muted)
        .with_link(t.accent)
        .with_link_hover(motion::mix(t.accent, t.fg, 0.2))
        .with_selection(t.accent.opacity(0.3))
        .with_code_background(t.surface_sunken)
        .with_border(t.border)
        .with_paragraph_gap(rems(0.75))
        .with_code_block(corners.clone())
        .with_table(corners)
        .with_table_head(StyleRefinement::default().bg(t.surface_raised).text_color(t.fg))
        .with_table_row_hover(t.surface_raised.opacity(0.6))
        .with_inline_code(HighlightStyle {
            background_color: Some(t.accent.opacity(0.14)),
            ..Default::default()
        })
        .with_dark(t.bg.l < 0.5)
}

impl RenderOnce for Markdown {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let id: ElementId = ElementId::Name(self.id.clone());
        let mut view = if self.html {
            TextView::html(id, self.text)
        } else {
            TextView::markdown(id, self.text)
        }
        .style(style_of(&t))
        .selectable(self.selectable)
        .scrollable(self.scrollable);
        view = view.motion(if self.streaming && !cx.reduce_motion() {
            TextViewMotion::default().with_stream_fade(Duration::from_millis(280))
        } else {
            TextViewMotion::default()
        });
        if let Some(lines) = self.max_lines {
            view = view.max_lines(lines);
        }
        if let Some(on_link) = self.on_link {
            view = view.on_link_click(move |url, _, window, cx| on_link(url, window, cx));
        }
        if self.copy_code {
            let id = self.id.clone();
            view = view.code_block_actions(move |block, window, cx| {
                let code = block.code();
                let mut hasher = DefaultHasher::new();
                code.hash(&mut hasher);
                let key = format!("{id}-code-{:x}", hasher.finish());
                let copied = keyed(
                    ElementId::Name(format!("{key}-done").into()),
                    window,
                    cx,
                    || false,
                );
                let done = *copied.read(cx);
                Button::new(ElementId::Name(key.into()))
                    .icon(if done { "check" } else { "copy" })
                    .variant(ButtonVariant::Ghost)
                    .tone(Tone::Neutral)
                    .size(Size::Sm)
                    .on_click(move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(code.to_string()));
                        update(&copied, cx, |c| *c = true);
                    })
            });
        }
        div()
            .w_full()
            .when(self.scrollable, |d| d.h_full())
            .text_size(px(self.text_size))
            .line_height(relative(1.55))
            .text_color(t.fg)
            .child(view)
    }
}
