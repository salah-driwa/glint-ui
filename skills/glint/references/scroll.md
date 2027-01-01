# `glint::scroll`

## API

### ScrollbarVisibility

```rust
ScrollbarVisibility::{Always, Hover}
```

### ScrollbarStyle

Colours left `None` follow the theme.

```rust
pub fn standard() -> Self
pub fn width(mut self, width: f32) -> Self
pub fn hover_width(mut self, width: f32) -> Self
pub fn thumb(mut self, color: Hsla) -> Self
pub fn thumb_hover(mut self, color: Hsla) -> Self
pub fn track(mut self, color: Hsla) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn track_radius(mut self, radius: f32) -> Self
pub fn corner_radius(mut self, radius: f32) -> Self
pub fn inset(mut self, inset: f32) -> Self
pub fn visibility(mut self, visibility: ScrollbarVisibility) -> Self
```

### Scrollbar

```rust
pub fn new(id: impl Into<ElementId>, handle: &ScrollHandle) -> Self
pub fn style(mut self, style: ScrollbarStyle) -> Self
pub fn horizontal(mut self) -> Self
```

### ScrollView

A vertically scrolling box with a `Scrollbar`. Give it a height, or let a flex parent size it.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn horizontal(mut self) -> Self
pub fn handle(mut self, handle: &ScrollHandle) -> Self
pub fn style(mut self, style: ScrollbarStyle) -> Self
pub fn height(mut self, height: f32) -> Self
```
