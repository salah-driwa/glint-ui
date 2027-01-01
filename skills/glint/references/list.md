# `glint::components::list`

## API

### ListRow

One row of a [`List`].

```rust
pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn detail(mut self, detail: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn keywords(mut self, words: impl Into<SharedString>) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn key(&self) -> &SharedString
pub fn label(&self) -> &SharedString
```

### List

A list of any length with section headers, search and keyboard selection.  Up, Down, Home and End move the cursor, Enter confirms. The cursor is remembered by the list unless you hold it ([`List::selected`]).

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn rows(mut self, rows: impl IntoIterator<Item = ListRow>) -> Self
pub fn section( mut self, title: impl Into<SharedString>, rows: impl IntoIterator<Item = ListRow>, ) -> Self
pub fn lazy( mut self, title: Option<SharedString>, count: usize, make: impl Fn(usize) -> ListRow + 'static, ) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn row_height(mut self, height: f32) -> Self
pub fn header_height(mut self, height: f32) -> Self
pub fn bordered(mut self, bordered: bool) -> Self
pub fn searchable(mut self) -> Self
pub fn selected(mut self, key: Option<impl Into<SharedString>>) -> Self
pub fn on_select(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
pub fn on_confirm(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
pub fn render_row<E: IntoElement>( mut self, f: impl Fn(&ListRow, bool, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn empty(mut self, text: impl Into<SharedString>) -> Self
pub fn scrollbar(mut self, style: ScrollbarStyle) -> Self
```
