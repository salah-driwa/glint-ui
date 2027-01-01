# `glint::components::shell`

## API

### PageTransition

How a new screen arrives when the side menu changes it.

```rust
PageTransition::{None, Fade, Rise, Slide, Drift}
```

### Shell

A whole window: fills its parent with a title bar, a side menu and the children as the screen.

```rust
pub fn new(name: impl Into<SharedString>, icon: impl Into<SharedString>) -> Self
pub fn id(mut self, id: impl Into<SharedString>) -> Self
pub fn header(mut self, header: Header) -> Self
pub fn status(mut self, status: impl Into<SharedString>) -> Self
pub fn search(mut self, search: impl IntoElement) -> Self
pub fn item(mut self, icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn selected(mut self, selected: usize) -> Self
pub fn design(mut self, style: SideNavStyle) -> Self
pub fn nav_hover(mut self, hover: NavHover) -> Self
pub fn nav_indicator(mut self, indicator: NavIndicator) -> Self
pub fn nav(mut self, nav: impl IntoElement) -> Self
pub fn sidebar_mode(mut self, mode: SidebarMode) -> Self
pub fn sidebar_side(mut self, side: Side) -> Self
pub fn transition(mut self, kind: PageTransition, ms: u64) -> Self
pub fn preview(mut self) -> Self
pub fn settings(mut self) -> Self
pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self
```
