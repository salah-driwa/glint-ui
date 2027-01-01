# `glint::components::data`

## API

### Density

How tightly rows are packed.

```rust
Density::{Compact, Cozy, Comfortable}
```

### ColumnAlign

Which side of a column its values sit on.

```rust
ColumnAlign::{Left, Center, Right}
```

### Column

A column of a [`Table`] or a [`DataGrid`](crate::components::datatable::DataGrid).

```rust
pub fn new(title: impl Into<SharedString>) -> Self
pub fn key(mut self, key: impl Into<SharedString>) -> Self
pub fn name(&self) -> &SharedString
pub fn frozen(mut self) -> Self
pub fn resizable(mut self, resizable: bool) -> Self
pub fn movable(mut self, movable: bool) -> Self
pub fn limits(mut self, min: f32, max: f32) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn align(mut self, align: ColumnAlign) -> Self
pub fn sortable(mut self) -> Self
```

### Cell

One table value: what is shown, and what it sorts and filters by.

```rust
pub fn text(&self) -> &SharedString
pub fn sort_key(mut self, key: f64) -> Self
pub fn custom<E: IntoElement + 'static>( text: impl Into<SharedString>, f: impl Fn(&mut Window, &mut App) -> E + 'static, ) -> Self
```

### Table

Sortable, selectable rows under a header that stays put.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn striped(mut self, striped: bool) -> Self
pub fn bordered(mut self, bordered: bool) -> Self
pub fn hover(mut self, hover: bool) -> Self
pub fn density(mut self, density: Density) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn scrollbar(mut self, style: ScrollbarStyle) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn column(mut self, column: Column) -> Self
pub fn row(mut self, cells: impl IntoIterator<Item = Cell>) -> Self
pub fn selectable(mut self) -> Self
pub fn max_height(mut self, height: f32) -> Self
pub fn filterable(mut self) -> Self
pub fn page_size(mut self, size: usize) -> Self
pub fn on_select(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self
```

### DataTable

A [`Table`] with a filter box and pages.

```rust
pub fn new(id: impl Into<ElementId>) -> Table
```

### VirtualList

Draws only the rows in view, so it can hold any number. Rows are the same height unless sizes are given with [`VirtualList::item_sizes`].

```rust
pub fn new<E: IntoElement + 'static>( id: impl Into<ElementId>, count: usize, item: impl Fn(usize, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn item_sizes(mut self, size: impl Fn(usize) -> f32 + 'static) -> Self
pub fn horizontal(mut self) -> Self
pub fn handle(mut self, handle: &VirtualHandle) -> Self
pub fn follow_end(mut self) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn bordered(mut self, bordered: bool) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn scrollbar(mut self, style: ScrollbarStyle) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn scroll_to(mut self, ix: usize) -> Self
```

### TreeNode

One node of a [`Tree`].

```rust
pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn detail(mut self, detail: impl Into<SharedString>) -> Self
pub fn child(mut self, child: TreeNode) -> Self
pub fn folder(mut self) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn id(&self) -> &SharedString
pub fn label(&self) -> &SharedString
```

### Tree

Nested rows that unfold.  Up and Down move, Right opens or steps in, Left closes or steps out, Enter opens and reports, Home and End jump. With [`Tree::multiple`], Ctrl or Shift click and Shift with the arrows select several, and Space ticks one.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn density(mut self, density: Density) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn node(mut self, node: TreeNode) -> Self
pub fn expanded<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self
pub fn open<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self
pub fn on_toggle( mut self, f: impl Fn(&(SharedString, bool), &mut Window, &mut App) + 'static, ) -> Self
pub fn selected<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self
pub fn on_selection( mut self, f: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static, ) -> Self
pub fn multiple(mut self) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn context_menu( mut self, f: impl Fn(&SharedString, &mut Window, &mut App) -> Vec<MenuItem> + 'static, ) -> Self
pub fn render_row<E: IntoElement>( mut self, f: impl Fn(&TreeNode, TreeRowState, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn on_select(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### FileTree

A [`Tree`] built from slash separated paths, folders first, with icons by file type.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn density(mut self, density: Density) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn paths<S: Into<SharedString>>(mut self, paths: impl IntoIterator<Item = S>) -> Self
pub fn expanded<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self
pub fn on_select(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
pub fn tree(mut self, f: impl FnOnce(Tree) -> Tree) -> Self
```

### TimelineItem

```rust
pub fn new(title: impl Into<SharedString>) -> Self
pub fn time(mut self, time: impl Into<SharedString>) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn pending(mut self) -> Self
```

### Timeline

Events down a line, arriving one after another.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn density(mut self, density: Density) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn item(mut self, item: TimelineItem) -> Self
```

### Descriptions

Labelled values in columns.

```rust
pub fn new(cols: u16) -> Self
pub fn bordered(mut self) -> Self
pub fn horizontal(mut self) -> Self
pub fn label_width(mut self, width: f32) -> Self
pub fn item(self, label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self
pub fn wide(mut self, label: impl Into<SharedString>, value: impl Into<SharedString>, span: u16) -> Self
pub fn element(self, label: impl Into<SharedString>, value: impl IntoElement) -> Self
pub fn wide_element( mut self, label: impl Into<SharedString>, value: impl IntoElement, span: u16, ) -> Self
```

### Stat

One big figure with its name and change. A number counts up into place.

```rust
pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self
pub fn value(mut self, value: impl Into<SharedString>) -> Self
pub fn number(mut self, value: f32, format: impl Fn(f32) -> String + 'static) -> Self
pub fn delta(mut self, percent: f32) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn fill(mut self) -> Self
pub fn chart(mut self, chart: impl IntoElement) -> Self
pub fn caption(mut self, caption: impl Into<SharedString>) -> Self
pub fn caption_wrap(mut self) -> Self
pub fn footer(mut self, footer: impl IntoElement) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn variant(mut self, variant: CardVariant) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn index(mut self, index: usize, count: usize) -> Self
```

### BadgeVariant

```rust
BadgeVariant::{Soft, Solid, Outline}
```

### Badge

A short label for a state.

```rust
pub fn new(text: impl Into<SharedString>) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn variant(mut self, variant: BadgeVariant) -> Self
pub fn dot(mut self) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
```

### BadgeGroup

Badges in a wrapping row, arriving one after another.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn badge(mut self, badge: Badge) -> Self
pub fn badges(mut self, badges: impl IntoIterator<Item = Badge>) -> Self
pub fn motion(mut self, motion: Motion) -> Self
```

### Indicator

A dot or count pinned to the corner of something.

```rust
pub fn new(id: impl Into<ElementId>, child: impl IntoElement) -> Self
pub fn count(mut self, count: usize) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn processing(mut self) -> Self
```

### Tag

A keyword chip, removable when given `on_close`.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn variant(mut self, variant: BadgeVariant) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### Avatar

A person as a picture, or their initials on a colour of their own.

```rust
pub fn new(name: impl Into<SharedString>) -> Self
pub fn image(mut self, source: impl Into<ImageSource>) -> Self
pub fn size(mut self, size: f32) -> Self
pub fn square(mut self) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn ring(mut self, tone: Tone) -> Self
pub fn status(mut self, tone: Tone) -> Self
```

### AvatarGroup

Overlapping avatars; the one under the pointer rises and names itself.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn names<S: Into<SharedString>>(mut self, names: impl IntoIterator<Item = S>) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn max(mut self, max: usize) -> Self
pub fn size(mut self, size: f32) -> Self
```

### Kbd

Keys drawn as keycaps.

```rust
pub fn new(key: impl Into<SharedString>) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn combo<S: Into<SharedString>>(keys: impl IntoIterator<Item = S>) -> Self
```

### CodeBlock

Code with line numbers, light colouring and a copy button.

```rust
pub fn new(id: impl Into<ElementId>, code: impl Into<SharedString>) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn language(mut self, language: impl Into<SharedString>) -> Self
pub fn line_numbers(mut self, numbers: bool) -> Self
pub fn max_height(mut self, height: f32) -> Self
```

### JsonViewer

JSON as a tree whose objects and lists fold.

```rust
pub fn new(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self
pub fn open_depth(mut self, depth: usize) -> Self
```

### DiffView

What changed between two texts, line by line.

```rust
pub fn new(id: impl Into<ElementId>, old: impl Into<SharedString>, new: impl Into<SharedString>) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn max_height(mut self, height: f32) -> Self
```

### KanbanCard

```rust
pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn tag(mut self, text: impl Into<SharedString>, tone: Tone) -> Self
```

### KanbanColumn

```rust
pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self
pub fn card(mut self, card: KanbanCard) -> Self
```

### KanbanBoard

Columns of cards that can be dragged between them. The caller owns the columns.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn columns(mut self, columns: impl IntoIterator<Item = KanbanColumn>) -> Self
pub fn on_move(mut self, f: impl Fn(&KanbanMove, &mut Window, &mut App) + 'static) -> Self
```

### SortableItem

```rust
pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn detail(mut self, detail: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
```

### SortableList

Rows reordered by dragging; the others glide out of the way. The caller owns the order.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn items(mut self, items: impl IntoIterator<Item = SortableItem>) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn row_height(mut self, height: f32) -> Self
pub fn on_reorder(mut self, f: impl Fn(&(usize, usize), &mut Window, &mut App) + 'static) -> Self
```

### SwipeAction

A button hidden behind a [`SwipeRow`].

```rust
pub fn new( icon: impl Into<SharedString>, label: impl Into<SharedString>, on_click: impl Fn(&mut Window, &mut App) + 'static, ) -> Self
pub fn tone(mut self, tone: Tone) -> Self
```

### SwipeRow

Drag a row to the left to reveal its actions.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn index(mut self, index: usize, count: usize) -> Self
pub fn action(mut self, action: SwipeAction) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### Table

```rust
fn table(window: &mut Window, cx: &mut App) -> AnyElement {
    let (density, densities) = choice("density", DENSITY_NAMES, 1, window, cx);
    let (striped, stripes) = toggle("striped", "Striped", false, window, cx);
    let (bordered, borders) = toggle("bordered", "Bordered", false, window, cx);
    let (hover, hovers) = toggle("hover", "Hover", true, window, cx);
    let (motion, motions) = arrival(window, cx);
    column()
        .child(row().child(densities).child(stripes).child(borders).child(hovers))
        .child(motions)
        .child(people(
            Table::new("people")
                .selectable()
                .max_height(220.0)
                .density(DENSITIES[density])
                .striped(striped)
                .bordered(bordered)
                .hover(hover)
                .motion(motion),
        ))
        .into_any_element()
}
```

### DataTable

```rust
fn data_table(_window: &mut Window, _cx: &mut App) -> AnyElement {
    let mut table = DataTable::new("orders")
        .page_size(5)
        .column(Column::new("Order").width(90.0).sortable())
        .column(Column::new("Customer").sortable())
        .column(Column::new("Status").width(120.0).sortable());
    for (ix, (name, _, _)) in PEOPLE.iter().enumerate() {
        let (status, tone) = match ix % 3 {
            0 => ("Paid", Tone::Success),
            1 => ("Pending", Tone::Warning),
            _ => ("Failed", Tone::Danger),
        };
        table = table.row([
            Cell::from((1000 + ix) as f64),
            (*name).into(),
            Cell::custom(status, move |_, _| Badge::new(status).tone(tone).dot()),
        ]);
    }
    table.into_any_element()
}
```

### DataGrid

```rust
fn data_grid(window: &mut Window, cx: &mut App) -> AnyElement {
    let note = keyed("grid-note", window, cx, || SharedString::from("Right-click or double-click a row"));
    let csv = keyed("grid-csv", window, cx, || false);
    let (striped, stripes) = toggle("striped", "Striped", false, window, cx);
    let columns = [
        Column::new("Name").key("name").width(180.0).frozen().sortable(),
        Column::new("Team").key("team").width(140.0).sortable(),
        Column::new("Commits")
            .key("commits")
            .width(110.0)
            .align(ColumnAlign::Right)
            .sortable(),
        Column::new("Status").key("status").width(130.0),
        Column::new("Office").key("office").width(160.0),
        Column::new("Since").key("since").width(110.0),
    ];
    let cells = |ix: usize| {
        let (name, team, commits) = PEOPLE[ix];
        let tone = [Tone::Success, Tone::Warning, Tone::Info][ix % 3];
        let status = ["Active", "Away", "New"][ix % 3];
        [
            Cell::from(name),
            team.into(),
            Cell::from(commits),
            Cell::custom(status, move |_, _| Badge::new(status).tone(tone).dot()),
            ["London", "Zurich", "New York"][ix % 3].into(),
            (2010 + ix).to_string().into(),
        ]
    };
    let (opened, menued, picked) = (note.clone(), note.clone(), note.clone());
    let mut grid = DataGrid::new("people-grid")
        .selectable()
        .striped(striped)
        .height(280.0)
        .on_select(move |keys, _, cx| {
            let text = format!("Selected: {}", keys.join(", "));
            update(&picked, cx, |n| *n = text.into());
        })
        .on_open(move |key, _, cx| {
            let text = format!("Opened {key}");
            update(&opened, cx, |n| *n = text.into());
        })
        .context_menu(move |key, _, _| {
            let (note, key) = (menued.clone(), key.clone());
            vec![MenuItem::new("Say hello").icon("hand").on_select(move |_, cx| {
                let text = format!("Hello, {key}");
                update(&note, cx, |n| *n = text.into());
            })]
        });
    for column in columns.clone() {
        grid = grid.column(column);
    }
    for (ix, person) in PEOPLE.iter().enumerate() {
        grid = grid.row(person.0, cells(ix));
    }
    let text = note.read(cx).clone();
    let shown = *csv.read(cx);
    column()
        .child(stripes)
        .child(grid)
        .child(label(text, cx))
        .child(
            row().child(
                Button::new("export")
                    .label("Export CSV")
                    .variant(ButtonVariant::Outline)
                    .size(Size::Sm)
                    .on_click(move |_, _, cx| update(&csv, cx, |s| *s = !*s)),
            ),
        )
        .when(shown, |d| {
            let code = to_csv(&columns, &People);
            d.child(CodeBlock::new("grid-csv-text", code).max_height(160.0))
        })
        .into_any_element()
}
```

### DataGridRemote

```rust
fn data_grid_remote(window: &mut Window, cx: &mut App) -> AnyElement {
    const TOTAL: usize = 1_000_000;
    const PAGE: usize = 10_000;
    let state = keyed("remote", window, cx, || (1usize, true));
    let (loading, loadings) = toggle("loading", "Loading", false, window, cx);
    let (none, nones) = toggle("none", "No results", false, window, cx);
    let (page, ascending) = *state.read(cx);
    let (sorted, paged) = (state.clone(), state.clone());
    let source = Orders {
        total: TOTAL,
        first: (page - 1) * PAGE,
        count: if none { 0 } else { PAGE },
        ascending,
    };
    let grid = DataGrid::new("orders-grid")
        .column(Column::new("Order").width(130.0).sortable())
        .column(Column::new("Customer").width(220.0))
        .column(Column::new("Total").width(120.0).align(ColumnAlign::Right))
        .source(Rc::new(source))
        .height(260.0)
        .density(Density::Compact)
        .loading(loading)
        .sort(Some(GridSort::new("Order", ascending)))
        .on_sort(move |sort, _, cx| {
            let up = sort.as_ref().is_none_or(|s| s.ascending);
            update(&sorted, cx, |s| *s = (1, up));
        })
        .page(page, TOTAL / PAGE)
        .on_page(move |page, _, cx| {
            let page = *page;
            update(&paged, cx, |s| s.0 = page);
        })
        .empty(|_, _| div().child("No orders match"));
    column()
        .child(row().child(loadings).child(nones))
        .child(grid)
        .into_any_element()
}
```

### List

```rust
fn list(window: &mut Window, cx: &mut App) -> AnyElement {
    let note = keyed("list-note", window, cx, || SharedString::from("Arrows move, Enter confirms"));
    let confirmed = note.clone();
    let text = note.read(cx).clone();
    column()
        .w(px(340.0))
        .child(
            List::new("commands")
                .searchable()
                .height(240.0)
                .section(
                    "People",
                    PEOPLE.iter().map(|p| ListRow::new(p.0, p.0).icon("user").detail(p.1)),
                )
                .lazy(Some("Tickets".into()), 5_000, |ix| {
                    ListRow::new(format!("T-{ix}"), format!("Ticket {ix}"))
                        .icon("ticket")
                        .disabled(ix % 7 == 3)
                })
                .on_confirm(move |key, _, cx| {
                    let text = format!("Confirmed {key}");
                    update(&confirmed, cx, |n| *n = text.into());
                }),
        )
        .child(label(text, cx))
        .into_any_element()
}
```

### VirtualList

```rust
fn virtual_list(window: &mut Window, cx: &mut App) -> AnyElement {
    let (bordered, borders) = toggle("bordered", "Bordered", true, window, cx);
    let (motion, motions) = arrival(window, cx);
    let target = keyed("target", window, cx, || None::<usize>);
    let at = *target.read(cx);
    let mut list = VirtualList::new("numbers", 10_000, |ix, _, cx| {
        div()
            .flex()
            .items_center()
            .w_full()
            .h(px(30.0))
            .px_3()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(format!("Row {}", ix + 1))
    })
    .height(200.0)
    .bordered(bordered)
    .motion(motion);
    if let Some(ix) = at {
        list = list.scroll_to(ix);
    }
    column()
        .child(borders)
        .child(motions)
        .items_start()
        .child(
            Button::new("jump")
                .label("Jump ahead")
                .variant(ButtonVariant::Outline)
                .size(Size::Sm)
                .on_click(move |_, _, cx| {
                    update(&target, cx, |t| *t = Some((t.unwrap_or(0) + 500) % 10_000))
                }),
        )
        .child(list)
        .into_any_element()
}
```

### VirtualSizes

```rust
fn virtual_sizes(window: &mut Window, cx: &mut App) -> AnyElement {
    let lines = keyed("log", window, cx, || 30usize);
    let count = *lines.read(cx);
    let handle = keyed("log-handle", window, cx, VirtualHandle::new).read(cx).clone();
    let top = handle.clone();
    let line = |ix: usize, cx: &App| {
        div()
            .size_full()
            .px_3()
            .py_1()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(format!("Line {}", ix + 1))
    };
    column()
        .child(
            row()
                .child(
                    Button::new("more")
                        .label("Add a line")
                        .variant(ButtonVariant::Outline)
                        .size(Size::Sm)
                        .on_click(move |_, _, cx| update(&lines, cx, |n| *n += 1)),
                )
                .child(
                    Button::new("top")
                        .label("To the top")
                        .variant(ButtonVariant::Ghost)
                        .size(Size::Sm)
                        .on_click(move |_, window, _| {
                            top.scroll_to_item(0, gpui::ScrollStrategy::Top);
                            window.refresh();
                        }),
                ),
        )
        .child(
            VirtualList::new("log-list", count, move |ix, _, cx| line(ix, cx))
                .item_sizes(|ix| if ix % 5 == 0 { 52.0 } else { 28.0 })
                .handle(&handle)
                .follow_end()
                .height(180.0),
        )
        .child(label("sideways", cx))
        .child(
            VirtualList::new("columns", 1_000, |ix, _, cx| {
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_r_1()
                    .border_color(cx.theme().border)
                    .child(format!("{}", ix + 1))
            })
            .horizontal()
            .item_sizes(|ix| 60.0 + (ix % 3) as f32 * 30.0)
            .height(70.0),
        )
        .into_any_element()
}
```

### TreeExplorer

```rust
fn tree_explorer(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("explorer-picked", window, cx, Vec::<SharedString>::new);
    let open = keyed("explorer-open", window, cx, || vec![SharedString::from("dir-0")]);
    let (chosen, shown) = (picked.read(cx).clone(), open.read(cx).clone());
    let (select, toggled) = (picked.clone(), open.clone());
    let mut tree = Tree::new("explorer")
        .multiple()
        .height(240.0)
        .open(shown)
        .selected(chosen.clone())
        .on_selection(move |ids, _, cx| {
            let ids = ids.clone();
            update(&select, cx, |p| *p = ids);
        })
        .on_toggle(move |(id, opened), _, cx| {
            let (id, opened) = (id.clone(), *opened);
            update(&toggled, cx, |o| {
                o.retain(|other| *other != id);
                if opened {
                    o.push(id);
                }
            });
        })
        .context_menu(|id, _, _| vec![MenuItem::new(format!("Rename {id}")).icon("pencil")])
        .render_row(|node, state, _, cx| {
            let icon = match (state.branch, state.open) {
                (true, true) => "folder-open",
                (true, false) => "folder",
                _ => "file",
            };
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(Icon::new(icon).size(14.0).color(cx.theme().accent))
                .child(node.label().clone())
        });
    for d in 0..50 {
        let mut dir = TreeNode::new(format!("dir-{d}"), format!("Folder {d}")).folder();
        for f in 0..(d % 4) * 20 {
            dir = dir.child(
                TreeNode::new(format!("file-{d}-{f}"), format!("file-{f}.rs")).disabled(f == 2),
            );
        }
        tree = tree.node(dir);
    }
    column()
        .w(px(320.0))
        .child(tree)
        .child(label(format!("{} selected", chosen.len()), cx))
        .into_any_element()
}
```

### Tree

```rust
fn tree(window: &mut Window, cx: &mut App) -> AnyElement {
    let (density, densities) = choice("density", DENSITY_NAMES, 1, window, cx);
    let (motion, motions) = arrival(window, cx);
    column()
        .w(px(300.0))
        .child(densities)
        .child(motions)
        .child(
            Tree::new("org")
                .density(DENSITIES[density])
                .motion(motion)
                .expanded(["eng"])
                .node(
                    TreeNode::new("eng", "Engineering")
                        .icon("users")
                        .detail("3")
                        .child(
                            TreeNode::new("web", "Web")
                                .icon("globe")
                                .child(TreeNode::new("ada", "Ada").icon("user"))
                                .child(TreeNode::new("alan", "Alan").icon("user")),
                        )
                        .child(TreeNode::new("core", "Core").icon("cpu")),
                )
                .node(
                    TreeNode::new("ops", "Operations")
                        .icon("briefcase")
                        .child(TreeNode::new("support", "Support").icon("life-buoy")),
                ),
        )
        .into_any_element()
}
```

### FileTree

```rust
fn file_tree(_window: &mut Window, _cx: &mut App) -> AnyElement {
    div()
        .w(px(300.0))
        .child(
            FileTree::new("files")
                .paths([
                    "src/main.rs",
                    "src/components/button.rs",
                    "src/components/table.rs",
                    "assets/logo.png",
                    "Cargo.toml",
                    "Cargo.lock",
                    "README.md",
                ])
                .expanded(["src"]),
        )
        .into_any_element()
}
```

### Timeline

```rust
fn timeline(window: &mut Window, cx: &mut App) -> AnyElement {
    let (density, densities) = choice("density", DENSITY_NAMES, 1, window, cx);
    let (motion, motions) = arrival(window, cx);
    let line = Timeline::new("release")
        .density(DENSITIES[density])
        .motion(motion)
        .item(
            TimelineItem::new("Planned")
                .time("Mon")
                .icon("check")
                .tone(Tone::Success)
                .description("Scope agreed"),
        )
        .item(
            TimelineItem::new("Built")
                .time("Wed")
                .icon("check")
                .tone(Tone::Success),
        )
        .item(
            TimelineItem::new("Review")
                .time("Today")
                .icon("eye")
                .description("Two comments left"),
        )
        .item(TimelineItem::new("Release").pending().tone(Tone::Neutral));
    column()
        .child(densities)
        .child(motions)
        .child(line)
        .into_any_element()
}
```

### Descriptions

```rust
fn descriptions(_window: &mut Window, cx: &mut App) -> AnyElement {
    column()
        .child(
            Descriptions::new(3)
                .bordered()
                .item("Name", "Ada Lovelace")
                .item("Role", "Engineer")
                .item("Since", "1843")
                .wide("Address", "12 St James's Square, London", 3),
        )
        .child(label("plain", cx))
        .child(Descriptions::new(2).item("Plan", "Team").item("Seats", "14"))
        .child(label("elements, side by side", cx))
        .child(
            Descriptions::new(2)
                .bordered()
                .horizontal()
                .element("Status", Badge::new("Live").tone(Tone::Success).dot())
                .element("Keys", Kbd::combo(["Ctrl", "K"]))
                .wide("Note", "Values can be any element", 2),
        )
        .into_any_element()
}
```

### Stat

```rust
fn stat(window: &mut Window, cx: &mut App) -> AnyElement {
    let (variant, variants) = choice(
        "variant",
        ["Outlined", "Elevated", "Soft", "Ghost"],
        0,
        window,
        cx,
    );
    let variant = [
        CardVariant::Outlined,
        CardVariant::Elevated,
        CardVariant::Soft,
        CardVariant::Ghost,
    ][variant];
    let (size, sizes) = choice("size", SIZE_NAMES, 1, window, cx);
    let (tone, tones) = choice("tone", TONE_NAMES, 0, window, cx);
    let (motion, motions) = arrival(window, cx);
    let styled = move |stat: Stat, ix: usize| {
        stat.variant(variant)
            .size(SIZES[size])
            .tone(TONES[tone])
            .motion(motion)
            .index(ix, 3)
    };
    column()
        .child(row().child(variants).child(sizes))
        .child(tones)
        .child(motions)
        .child(
            row()
                .child(styled(
                    Stat::new("revenue", "Revenue")
                        .number(48_250.0, |v| format!("${v:.0}"))
                        .delta(12.4)
                        .icon("dollar-sign"),
                    0,
                ))
                .child(styled(
                    Stat::new("users", "Active users")
                        .number(1_284.0, |v| format!("{v:.0}"))
                        .delta(-3.1)
                        .icon("users"),
                    1,
                ))
                .child(styled(
                    Stat::new("uptime", "Uptime").value("99.98%").icon("activity"),
                    2,
                )),
        )
        .into_any_element()
}
```

### Badge

```rust
fn badge(window: &mut Window, cx: &mut App) -> AnyElement {
    let (size, sizes) = choice("size", SIZE_NAMES, 1, window, cx);
    let (square, squares) = toggle("square", "Square", false, window, cx);
    let (motion, motions) = arrival(window, cx);
    let tones = [
        ("Neutral", Tone::Neutral),
        ("Accent", Tone::Accent),
        ("Success", Tone::Success),
        ("Warning", Tone::Warning),
        ("Danger", Tone::Danger),
        ("Info", Tone::Info),
    ];
    let styled = move |badge: Badge| {
        let badge = badge.size(SIZES[size]);
        if square { badge.radius(4.0) } else { badge }
    };
    let line = |id: &'static str, variant| {
        BadgeGroup::new(id)
            .motion(motion)
            .badges(tones.map(|(n, t)| styled(Badge::new(n).tone(t).variant(variant))))
    };
    column()
        .child(row().child(sizes).child(squares))
        .child(motions)
        .child(line("soft", BadgeVariant::Soft))
        .child(line("solid", BadgeVariant::Solid))
        .child(line("outline", BadgeVariant::Outline))
        .child(label("with dot and icon", cx))
        .child(
            row()
                .child(styled(Badge::new("Live").tone(Tone::Success).dot()))
                .child(styled(Badge::new("Verified").icon("check"))),
        )
        .into_any_element()
}
```

### Indicator

```rust
fn indicator(window: &mut Window, cx: &mut App) -> AnyElement {
    let count = keyed("count", window, cx, || 3usize);
    let n = *count.read(cx);
    row()
        .gap_6()
        .py_2()
        .child(Indicator::new("bell", Icon::new("bell").size(24.0)).count(n))
        .child(
            Indicator::new("mail", Icon::new("mail").size(24.0))
                .tone(Tone::Success)
                .processing(),
        )
        .child(Indicator::new("cart", Icon::new("shopping-cart").size(24.0)).count(120))
        .child(
            Button::new("add")
                .label("Add one")
                .variant(ButtonVariant::Outline)
                .size(Size::Sm)
                .on_click(move |_, _, cx| update(&count, cx, |c| *c += 1)),
        )
        .into_any_element()
}
```

### Tag

```rust
fn tag(window: &mut Window, cx: &mut App) -> AnyElement {
    const ALL: [&str; 5] = ["rust", "gpui", "design", "motion", "desktop"];
    let tags = keyed("tags", window, cx, || ALL.to_vec());
    let current = tags.read(cx).clone();
    let restore = tags.clone();
    let (variant, variants) = choice("variant", ["Soft", "Solid", "Outline"], 0, window, cx);
    let variant = [BadgeVariant::Soft, BadgeVariant::Solid, BadgeVariant::Outline][variant];
    let (size, sizes) = choice("size", SIZE_NAMES, 1, window, cx);
    let (motion, motions) = arrival(window, cx);
    let chips = row()
        .children(current.into_iter().map(|name| {
            let tags = tags.clone();
            Tag::new(name, name)
                .tone(Tone::Accent)
                .icon("hash")
                .variant(variant)
                .size(SIZES[size])
                .motion(motion)
                .on_close(move |_, cx| update(&tags, cx, |t| t.retain(|n| *n != name)))
        }))
        .child(
            Button::new("restore")
                .label("Restore")
                .variant(ButtonVariant::Ghost)
                .size(Size::Sm)
                .on_click(move |_, _, cx| update(&restore, cx, |t| *t = ALL.to_vec())),
        );
    column()
        .child(row().child(variants).child(sizes))
        .child(motions)
        .child(chips)
        .into_any_element()
}
```

### Avatar

```rust
fn avatar(window: &mut Window, cx: &mut App) -> AnyElement {
    let (ring, rings) = toggle("ring", "Ring", false, window, cx);
    let styled = move |avatar: Avatar| {
        if ring { avatar.ring(Tone::Accent) } else { avatar }
    };
    column()
        .child(rings)
        .child(
            row()
                .child(styled(
                    Avatar::new("Ada Lovelace").size(48.0).status(Tone::Success),
                ))
                .child(styled(Avatar::new("Alan Turing").status(Tone::Warning)))
                .child(styled(Avatar::new("Grace Hopper").square()))
                .child(styled(Avatar::new("Ken").size(28.0).tone(Tone::Info))),
        )
        .into_any_element()
}
```

### AvatarGroup

```rust
fn avatar_group(window: &mut Window, cx: &mut App) -> AnyElement {
    let (motion, motions) = arrival(window, cx);
    column()
        .child(motions)
        .child(
            AvatarGroup::new("team")
                .names(PEOPLE.map(|p| p.0).into_iter().take(9))
                .max(5)
                .motion(motion),
        )
        .into_any_element()
}
```

### Kbd

```rust
fn kbd(window: &mut Window, cx: &mut App) -> AnyElement {
    let (size, sizes) = choice("size", SIZE_NAMES, 1, window, cx);
    let size = SIZES[size];
    column()
        .child(sizes)
        .child(
            row()
                .child(Kbd::new("Esc").size(size))
                .child(Kbd::combo(["Ctrl", "K"]).size(size))
                .child(Kbd::combo(["Ctrl", "Shift", "P"]).size(size)),
        )
        .into_any_element()
}
```

### CodeBlock

```rust
fn code_block(_window: &mut Window, _cx: &mut App) -> AnyElement {
    CodeBlock::new("code", CODE).title("greet.rs").into_any_element()
}
```

### JsonViewer

```rust
fn json_viewer(_window: &mut Window, _cx: &mut App) -> AnyElement {
    JsonViewer::new(
        "json",
        r#"{"name":"glint","version":"0.1.0","stable":false,"license":null,
            "crates":[{"name":"glint","lines":5200},{"name":"gallery","lines":1400}],
            "theme":{"radius":10,"accents":["violet","blue","cyan"]}}"#,
    )
    .into_any_element()
}
```

### DiffView

```rust
fn diff_view(_window: &mut Window, _cx: &mut App) -> AnyElement {
    DiffView::new(
        "diff",
        "fn total(items: &[u32]) -> u32 {\n    let mut sum = 0;\n    for i in items {\n        sum += i;\n    }\n    sum\n}",
        "fn total(items: &[u32]) -> u32 {\n    items.iter().sum()\n}",
    )
    .title("src/total.rs")
    .into_any_element()
}
```

### KanbanBoard

```rust
fn kanban(window: &mut Window, cx: &mut App) -> AnyElement {
    let columns = keyed("columns", window, cx, board);
    let current = columns.read(cx).clone();
    let (motion, motions) = arrival(window, cx);
    column()
        .child(motions)
        .child(
            KanbanBoard::new("board")
                .columns(current)
                .motion(motion)
                .on_move(move |mv, _, cx| update(&columns, cx, |c| apply_move(c, mv))),
        )
        .into_any_element()
}
```

### SortableList

```rust
fn sortable(window: &mut Window, cx: &mut App) -> AnyElement {
    let items = keyed("items", window, cx, || {
        vec![
            SortableItem::new("design", "Design").icon("palette").detail("2d"),
            SortableItem::new("build", "Build").icon("wrench").detail("5d"),
            SortableItem::new("test", "Test")
                .icon("flask-conical")
                .detail("2d"),
            SortableItem::new("ship", "Ship").icon("rocket").detail("1d"),
        ]
    });
    let current = items.read(cx).clone();
    let (motion, motions) = arrival(window, cx);
    column()
        .w(px(340.0))
        .child(motions)
        .child(
            SortableList::new("steps")
                .motion(motion)
                .items(current)
                .on_reorder(move |&(from, to), _, cx| update(&items, cx, |i| move_item(i, from, to))),
        )
        .into_any_element()
}
```

### SwipeRow

```rust
fn swipe(window: &mut Window, cx: &mut App) -> AnyElement {
    let last = keyed("last", window, cx, || {
        SharedString::from("Swipe a row to the left")
    });
    let message = last.read(cx).clone();
    let (motion, motions) = arrival(window, cx);
    let mut list = column().w(px(360.0)).gap_2().child(motions);
    for (ix, (name, team, _)) in PEOPLE.into_iter().take(3).enumerate() {
        let (archive, delete) = (last.clone(), last.clone());
        list = list.child(
            SwipeRow::new(name)
                .motion(motion)
                .index(ix, 3)
                .action(SwipeAction::new("archive", "Archive", move |_, cx| {
                    update(&archive, cx, |m| *m = format!("Archived {name}").into())
                }))
                .action(
                    SwipeAction::new("trash", "Delete", move |_, cx| {
                        update(&delete, cx, |m| *m = format!("Deleted {name}").into())
                    })
                    .tone(Tone::Danger),
                )
                .child(Avatar::new(name).size(32.0))
                .child(column().gap_0().child(name).child(team)),
        );
    }
    list.child(label(message, cx)).into_any_element()
}
```

### Picture

```rust
fn pictures(_: &mut Window, _: &mut App) -> AnyElement {
    let art = std::sync::Arc::new(gpui::Image::from_bytes(
        gpui::ImageFormat::Svg,
        br##"<svg xmlns="http://www.w3.org/2000/svg" width="480" height="320"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#8b7cff"/><stop offset="1" stop-color="#35c4dc"/></linearGradient></defs><rect width="480" height="320" fill="url(#g)"/><circle cx="360" cy="90" r="44" fill="#fff" fill-opacity=".8"/><path d="M0 320 160 140 270 260 340 190 480 320Z" fill="#1b1740"/></svg>"##.to_vec(),
    ));
    row()
        .child(Picture::new("art", art).size(240.0, 160.0).caption("Loaded"))
        .child(Picture::new("gone", "no-such-picture.png").size(160.0, 160.0).caption("Fallback"))
        .into_any_element()
}
```
