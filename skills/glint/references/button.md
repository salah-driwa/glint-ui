# `glint::components::button`

## API

### ButtonVariant

```rust
ButtonVariant::{Primary, Secondary, Outline, Ghost, Soft}
```

### Size

```rust
Size::{Sm, Md, Lg}
```

### Button

`Button::new("save").label("Save").icon("check").on_click(|_, window, cx| ..)`. `.tone(Tone::Danger)` recolours any variant.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn trailing_icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn variant(mut self, variant: ButtonVariant) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn pill(mut self) -> Self
pub fn loading(mut self, loading: bool) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn full_width(mut self) -> Self
pub fn selected(mut self, selected: bool) -> Self
pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self
pub fn track_focus(mut self, handle: &FocusHandle) -> Self
pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self
```
