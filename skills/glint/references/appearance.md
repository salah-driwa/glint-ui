# `glint::components::appearance`

## API

### LayoutMode

How a [`WidgetBoard`] packs its widgets.

```rust
LayoutMode::{Grid, Columns, Stack}
```

### AppearancePanel

Controls for the theme preset, accent, corner radius, density, shadows, sidebar and layout. Every change applies at once to the whole app.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn theme(mut self, on: bool) -> Self
pub fn sidebar(mut self, on: bool) -> Self
pub fn layout(mut self, on: bool) -> Self
pub fn width(mut self, width: f32) -> Self
```

### Widget

One tile of a [`WidgetBoard`].

```rust
pub fn new( key: impl Into<SharedString>, title: impl Into<SharedString>, build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static, ) -> Self
pub fn span(mut self, span: usize) -> Self
```

### WidgetBoard

Widgets in rows that follow the app's layout choice, which the user can reorder and hide while `.editing(true)`. Pair with an [`AppearancePanel`].

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn widget(mut self, widget: Widget) -> Self
pub fn layout(mut self, layout: LayoutMode) -> Self
pub fn editing(mut self, editing: bool) -> Self
pub fn gap(mut self, gap: f32) -> Self
pub fn initial_order(mut self, order: Vec<SharedString>) -> Self
pub fn on_change( mut self, f: impl Fn(&Vec<SharedString>, &HashSet<SharedString>, &mut Window, &mut App) + 'static, ) -> Self
```
