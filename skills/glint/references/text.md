# `glint::components::text`

## API

### Markdown

A Markdown or HTML document. Give the same id each frame and hand it the whole text so far: text that only grew is appended rather than parsed again.  `Markdown::new("answer", text).streaming(true)`

```rust
pub fn new(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self
pub fn html(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self
pub fn streaming(mut self, streaming: bool) -> Self
pub fn selectable(mut self, selectable: bool) -> Self
pub fn scrollable(mut self) -> Self
pub fn copy_code(mut self, show: bool) -> Self
pub fn text_size(mut self, size: f32) -> Self
pub fn max_lines(mut self, lines: usize) -> Self
pub fn on_link( mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
```
