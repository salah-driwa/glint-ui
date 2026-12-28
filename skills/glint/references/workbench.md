# `glint::components::workbench`

## API

### Label

The name of a control: `Label::new("Email").required()`.

```rust
pub fn new(text: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn note(mut self, note: impl Into<SharedString>) -> Self
pub fn required(mut self) -> Self
pub fn disabled(mut self) -> Self
```

### Picture

A picture with a placeholder while it loads and a fallback when it cannot.

```rust
pub fn new(id: impl Into<ElementId>, source: impl Into<ImageSource>) -> Self
pub fn size(mut self, width: f32, height: f32) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn fit(mut self, fit: ObjectFit) -> Self
pub fn caption(mut self, caption: impl Into<SharedString>) -> Self
```

### Upload

Where an attached file is in its life.

```rust
Upload::{Done, Sending, Failed}
```

### Attachment

A file attached to a message or a form.

```rust
pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self
pub fn meta(mut self, meta: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn state(mut self, state: Upload) -> Self
pub fn on_remove(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
pub fn on_retry(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### MarkerKind

How a marker sits in a conversation or a feed.

```rust
MarkerKind::{Plain, Separator, Bordered}
```

### Marker

A quiet row between messages: "Unread", "Today", "Ana joined".

```rust
pub fn new(text: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn kind(mut self, kind: MarkerKind) -> Self
pub fn tone(mut self, tone: Tone) -> Self
```

### Autocomplete

A free text field that offers matching suggestions as you type.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self
pub fn options<T: Into<SharedString>>(mut self, options: impl IntoIterator<Item = T>) -> Self
pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### Toolbar

A row of icon tools with tooltips. Tools are numbered from 0, dividers not counted.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn tool(mut self, icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn divider(mut self) -> Self
pub fn active(mut self, active: impl IntoIterator<Item = usize>) -> Self
pub fn on_action(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### StatusItem

One entry of a status bar.

```rust
pub fn new(text: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### StatusBar

The thin strip along the bottom of an app window.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn left(mut self, item: StatusItem) -> Self
pub fn right(mut self, item: StatusItem) -> Self
```

### SettingRow

One setting: its name, what it does, and the control that changes it.

```rust
pub fn new(title: impl Into<SharedString>, control: impl IntoElement) -> Self
pub fn group(mut self, group: impl Into<SharedString>) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn on_reset(mut self, modified: bool, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
pub fn description(mut self, description: impl Into<SharedString>) -> Self
```

### Settings

A settings screen: pages down the side, their rows beside them.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn searchable(mut self) -> Self
pub fn selected(mut self, page: usize) -> Self
pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
pub fn page( mut self, title: impl Into<SharedString>, icon: impl Into<SharedString>, rows: impl IntoIterator<Item = SettingRow>, ) -> Self
pub fn height(mut self, height: f32) -> Self
```

### Questionnaire

Questions one at a time, as an assistant asks them before it starts.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn question<T: Into<SharedString>>( mut self, prompt: impl Into<SharedString>, choices: impl IntoIterator<Item = T>, ) -> Self
pub fn on_finish(mut self, f: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static) -> Self
```

### CodeEditor

An editable source file with line numbers, indent guides and search (Ctrl F). Colours for a language need that `gpui-component` tree-sitter feature.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: impl Into<SharedString>) -> Self
pub fn readonly(mut self, readonly: bool) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn line_numbers(mut self, line_numbers: bool) -> Self
pub fn soft_wrap(mut self, soft_wrap: bool) -> Self
pub fn state(mut self, state: &Entity<EditorState>) -> Self
pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
pub fn default_value(mut self, value: impl Into<SharedString>) -> Self
pub fn language(mut self, language: impl Into<SharedString>) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn height(mut self, height: f32) -> Self
```

### DockSide

Where a panel is docked.

```rust
DockSide::{Left, Center, Right, Bottom}
```

### DockLayout

Panels around a centre, as in an editor. Drag tabs to move or split, drag edges to resize, zoom a panel. Built on the `gpui-component` dock.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn panel<E: IntoElement>( mut self, side: DockSide, title: impl Into<SharedString>, body: impl Fn(&mut Window, &mut App) -> E + 'static, ) -> Self
pub fn height(mut self, height: f32) -> Self
```

### TitleBar

The window's own title bar, with minimise, maximise and close, built on the `gpui-component` title bar. Open the window with [`TitleBar::window_options`]. On Linux wrap the window's content in [`window_border`] for shadow and resizing.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn window_options() -> gpui::WindowOptions
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self
pub fn center(mut self, center: impl IntoElement) -> Self
pub fn action(mut self, action: impl IntoElement) -> Self
pub fn window_controls(mut self, visible: bool) -> Self
```
