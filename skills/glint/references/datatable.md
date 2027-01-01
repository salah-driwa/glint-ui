# `glint::components::datatable`

## API

### GridSort

The column a grid is sorted by.

```rust
pub fn new(column: impl Into<SharedString>, ascending: bool) -> Self
```

### DataGrid

A virtualised table for large or remote data.  Give it columns and either rows ([`DataGrid::row`]) or a [`GridSource`]. Columns can be resized, dragged into another order and frozen; a table wider than its frame scrolls sideways. Up, Down, Home, End, Page Up and Page Down move the cursor, Space ticks the row under it, Enter opens it and Escape clears.  Selection, sort and page are remembered by the grid unless you pass them in ([`DataGrid::selected`], [`DataGrid::sort`], [`DataGrid::page`]).

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn column(mut self, column: Column) -> Self
pub fn row(mut self, key: impl Into<SharedString>, cells: impl IntoIterator<Item = Cell>) -> Self
pub fn source(mut self, source: Rc<dyn GridSource>) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn density(mut self, density: Density) -> Self
pub fn striped(mut self, striped: bool) -> Self
pub fn bordered(mut self, bordered: bool) -> Self
pub fn selectable(mut self) -> Self
pub fn selected<S: Into<SharedString>>(mut self, keys: impl IntoIterator<Item = S>) -> Self
pub fn on_select( mut self, f: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static, ) -> Self
pub fn select_on_click(mut self) -> Self
pub fn sort(mut self, sort: Option<GridSort>) -> Self
pub fn on_sort( mut self, f: impl Fn(&Option<GridSort>, &mut Window, &mut App) + 'static, ) -> Self
pub fn page_size(mut self, size: usize) -> Self
pub fn page(mut self, page: usize, pages: usize) -> Self
pub fn on_page(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
pub fn on_open(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
pub fn on_columns( mut self, f: impl Fn(&Vec<(SharedString, f32)>, &mut Window, &mut App) + 'static, ) -> Self
pub fn context_menu( mut self, f: impl Fn(&SharedString, &mut Window, &mut App) -> Vec<MenuItem> + 'static, ) -> Self
pub fn empty<E: IntoElement>(mut self, f: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self
pub fn loading(mut self, loading: bool) -> Self
pub fn load_more(mut self, more: bool, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
pub fn loading_more(mut self, loading: bool) -> Self
pub fn scroll_to(mut self, row: usize) -> Self
```
