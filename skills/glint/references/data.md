# `glint::components::data`

## API

### Density

How tightly rows are packed.

```rust
Density::{Compact, Cozy, Comfortable}
```

### ColumnAlign

```rust
ColumnAlign::{Left, Center, Right}
```

### Column

```rust
pub fn new(title: impl Into<SharedString>) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn align(mut self, align: ColumnAlign) -> Self
pub fn sortable(mut self) -> Self
```

### Cell

One table value: what is shown, and what it sorts and filters by.

```rust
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

Draws only the rows in view, so it can hold any number. Rows must be the same height.

```rust
pub fn new<E: IntoElement + 'static>( id: impl Into<ElementId>, count: usize, item: impl Fn(usize, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn bordered(mut self, bordered: bool) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn scrollbar(mut self, style: ScrollbarStyle) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn scroll_to(mut self, ix: usize) -> Self
```

### TreeNode

```rust
pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn detail(mut self, detail: impl Into<SharedString>) -> Self
pub fn child(mut self, child: TreeNode) -> Self
```

### Tree

Nested rows that unfold.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn density(mut self, density: Density) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn node(mut self, node: TreeNode) -> Self
pub fn expanded<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self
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
pub fn item(self, label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self
pub fn wide(mut self, label: impl Into<SharedString>, value: impl Into<SharedString>, span: u16) -> Self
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
