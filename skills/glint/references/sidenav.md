# `glint::components::sidenav`

## API

### SideNavStyle

The overall design.

```rust
SideNavStyle::{Expanded, Rail, Dock, Split, Inset, Drawer}
```

### NavHover

What the pointer does to a row.

```rust
NavHover::{Fill, Slide, Scale, Glow}
```

### NavIndicator

How the current row is marked.

```rust
NavIndicator::{Pill, Solid, Bar, Dot}
```

### Spacing

The measures of a [`SideNav`], in pixels.

```rust
pub fn rail() -> Self
```

### SideNav

A side menu. Items are [`NavItem`]s numbered depth first, as in `Sidebar`.

```rust
pub fn new(id: impl Into<ElementId>, style: SideNavStyle) -> Self
pub fn item(mut self, item: NavItem) -> Self
pub fn items(mut self, items: impl IntoIterator<Item = NavItem>) -> Self
pub fn selected(mut self, ix: usize) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn footer(mut self, footer: impl IntoElement) -> Self
pub fn hover(mut self, hover: NavHover) -> Self
pub fn indicator(mut self, indicator: NavIndicator) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn collapsed(mut self, collapsed: bool) -> Self
pub fn open(mut self, open: bool) -> Self
pub fn right(mut self, right: bool) -> Self
pub fn show_first(mut self, n: usize) -> Self
pub fn on_toggle(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self
pub fn spacing(mut self, spacing: Spacing) -> Self
pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
pub fn on_dismiss(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```
