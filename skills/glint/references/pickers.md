# `glint::components::pickers`

## API

### SelectOption

One choice of a select, combobox or list.

```rust
pub fn new(label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn detail(mut self, detail: impl Into<SharedString>) -> Self
pub fn disabled(mut self) -> Self
```

### Select

A dropdown. Arrows move, enter picks, escape closes.

```rust
pub fn new<O: Into<SelectOption>>( id: impl Into<ElementId>, options: impl IntoIterator<Item = O>, ) -> Self
pub fn selected(mut self, selected: Option<usize>) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### MultiSelect

A dropdown that keeps several choices, shown as chips.

```rust
pub fn new<O: Into<SelectOption>>( id: impl Into<ElementId>, options: impl IntoIterator<Item = O>, ) -> Self
pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self
pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self
```

### Combobox

A field that filters its options while you type. Also the autocomplete: `on_input` reports free text that matches nothing.

```rust
pub fn new<O: Into<SelectOption>>( id: impl Into<ElementId>, options: impl IntoIterator<Item = O>, ) -> Self
pub fn default_selected(mut self, selected: usize) -> Self
pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
pub fn on_input(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### ListBox

A list that is always open, for one or several choices.

```rust
pub fn new<O: Into<SelectOption>>( id: impl Into<ElementId>, options: impl IntoIterator<Item = O>, ) -> Self
pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self
pub fn multiple(mut self) -> Self
pub fn size(mut self, width: f32, height: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self
```

### CascadeNode

A branch or leaf of a [`Cascader`].

```rust
pub fn new(label: impl Into<SharedString>) -> Self
pub fn child(mut self, child: CascadeNode) -> Self
pub fn leaves<S: Into<SharedString>>(mut self, labels: impl IntoIterator<Item = S>) -> Self
```

### Cascader

Pick a path through a tree, one column per level.

```rust
pub fn new(id: impl Into<ElementId>, nodes: Vec<CascadeNode>) -> Self
pub fn selected(mut self, path: impl IntoIterator<Item = usize>) -> Self
pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self
```

### TreeItem

A node of a [`TreeSelect`]. `id` must be unique in the whole tree.

```rust
pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn child(mut self, child: TreeItem) -> Self
```

### TreeSelect

Pick one node from a collapsible tree in a dropdown.

```rust
pub fn new(id: impl Into<ElementId>, items: Vec<TreeItem>) -> Self
pub fn selected(mut self, id: Option<SharedString>) -> Self
pub fn default_expanded<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self
pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### Transfer

Two lists; move items between them with the arrows or a double click.

```rust
pub fn new<S: Into<SharedString>>(id: impl Into<ElementId>, items: impl IntoIterator<Item = S>) -> Self
pub fn target(mut self, target: impl IntoIterator<Item = usize>) -> Self
pub fn titles(mut self, left: impl Into<SharedString>, right: impl Into<SharedString>) -> Self
pub fn on_change(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self
```

### Mentions

A field that offers names after `@`.

```rust
pub fn new<S: Into<SharedString>>(id: impl Into<ElementId>, names: impl IntoIterator<Item = S>) -> Self
pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
pub fn on_submit(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### IconPicker

A button that opens a grid of icons with groups and search.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn selected(mut self, name: Option<SharedString>) -> Self
pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### EmojiPicker

A button that opens emoji in tabs, with search.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn selected(mut self, emoji: Option<SharedString>) -> Self
pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### Select

```rust
fn select(window: &mut Window, cx: &mut App) -> AnyElement {
    let fruit = keyed("fruit", window, cx, || None::<usize>);
    let role = keyed("role", window, cx, || Some(1_usize));
    let (fruit_now, role_now) = (*fruit.read(cx), *role.read(cx));
    row()
        .items_start()
        .child(
            Select::new(
                "fruit",
                [
                    "Apple", "Banana", "Cherry", "Grape", "Mango", "Orange", "Peach", "Pear", "Plum",
                ],
            )
            .label("Fruit")
            .placeholder("Pick a fruit")
            .selected(fruit_now)
            .on_change(move |i, _, cx| {
                let i = *i;
                update(&fruit, cx, |s| *s = Some(i))
            }),
        )
        .child(
            Select::new(
                "role",
                [
                    SelectOption::new("Owner").icon("key").detail("all"),
                    SelectOption::new("Editor").icon("pencil").detail("write"),
                    SelectOption::new("Viewer").icon("eye").detail("read"),
                    SelectOption::new("Billing").icon("wallet").disabled(),
                ],
            )
            .label("Role")
            .selected(role_now)
            .on_change(move |i, _, cx| {
                let i = *i;
                update(&role, cx, |s| *s = Some(i))
            }),
        )
        .into_any_element()
}
```

### MultiSelect

```rust
fn multi_select(window: &mut Window, cx: &mut App) -> AnyElement {
    let chosen = keyed("chosen", window, cx, || vec![0_usize, 2]);
    let now = chosen.read(cx).clone();
    column()
        .child(
            MultiSelect::new(
                "langs",
                ["Rust", "TypeScript", "Python", "Go", "Swift", "Kotlin", "Zig"],
            )
            .selected(now)
            .on_change(move |v, _, cx| {
                let v = v.clone();
                update(&chosen, cx, |s| *s = v)
            }),
        )
        .into_any_element()
}
```

### Combobox

```rust
fn combobox(window: &mut Window, cx: &mut App) -> AnyElement {
    let typed = keyed("typed", window, cx, SharedString::default);
    let now = typed.read(cx).clone();
    column()
        .child(
            Combobox::new(
                "country",
                [
                    "Algeria",
                    "Argentina",
                    "Australia",
                    "Austria",
                    "Belgium",
                    "Brazil",
                    "Canada",
                    "Denmark",
                    "Egypt",
                    "France",
                    "Germany",
                    "India",
                    "Japan",
                    "Mexico",
                    "Morocco",
                    "Norway",
                    "Portugal",
                    "Spain",
                    "Tunisia",
                ],
            )
            .placeholder("Country")
            .on_input(move |v, _, cx| {
                let v = v.clone();
                update(&typed, cx, |s| *s = v)
            }),
        )
        .child(label(format!("Typed: {now}"), cx))
        .into_any_element()
}
```

### ListBox

```rust
fn list_box(window: &mut Window, cx: &mut App) -> AnyElement {
    let one = keyed("one", window, cx, || vec![0_usize]);
    let many = keyed("many", window, cx, || vec![1_usize, 2]);
    let (one_now, many_now) = (one.read(cx).clone(), many.read(cx).clone());
    let days = [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ];
    row()
        .items_start()
        .child(
            ListBox::new("single", days)
                .selected(one_now)
                .on_change(move |v, _, cx| {
                    let v = v.clone();
                    update(&one, cx, |s| *s = v)
                }),
        )
        .child(
            ListBox::new("multi", days)
                .multiple()
                .selected(many_now)
                .on_change(move |v, _, cx| {
                    let v = v.clone();
                    update(&many, cx, |s| *s = v)
                }),
        )
        .into_any_element()
}
```

### Cascader

```rust
fn cascader(window: &mut Window, cx: &mut App) -> AnyElement {
    let path = keyed("path", window, cx, Vec::<usize>::new);
    let now = path.read(cx).clone();
    let nodes = vec![
        CascadeNode::new("Europe")
            .child(CascadeNode::new("France").leaves(["Paris", "Lyon", "Nice"]))
            .child(CascadeNode::new("Spain").leaves(["Madrid", "Seville"])),
        CascadeNode::new("Africa")
            .child(CascadeNode::new("Tunisia").leaves(["Tunis", "Sfax", "Sousse"]))
            .child(CascadeNode::new("Egypt").leaves(["Cairo", "Luxor"])),
        CascadeNode::new("Antarctica"),
    ];
    column()
        .child(
            Cascader::new("place", nodes)
                .placeholder("Pick a city")
                .selected(now)
                .on_change(move |v, _, cx| {
                    let v = v.clone();
                    update(&path, cx, |s| *s = v)
                }),
        )
        .into_any_element()
}
```

### TreeSelect

```rust
fn tree_select(window: &mut Window, cx: &mut App) -> AnyElement {
    let chosen = keyed("node", window, cx, || None::<SharedString>);
    let now = chosen.read(cx).clone();
    let items = vec![
        TreeItem::new("src", "src")
            .icon("folder")
            .child(
                TreeItem::new("ui", "components")
                    .icon("folder")
                    .child(TreeItem::new("button", "button.rs").icon("file"))
                    .child(TreeItem::new("inputs", "inputs.rs").icon("file")),
            )
            .child(TreeItem::new("lib", "lib.rs").icon("file")),
        TreeItem::new("docs", "docs")
            .icon("folder")
            .child(TreeItem::new("catalog", "CATALOG.md").icon("file-text")),
        TreeItem::new("cargo", "Cargo.toml").icon("file"),
    ];
    column()
        .child(
            TreeSelect::new("files", items)
                .default_expanded(["src"])
                .placeholder("Pick a file")
                .selected(now)
                .on_change(move |v, _, cx| {
                    let v = v.clone();
                    update(&chosen, cx, |s| *s = Some(v))
                }),
        )
        .into_any_element()
}
```

### Transfer

```rust
fn transfer(window: &mut Window, cx: &mut App) -> AnyElement {
    let target = keyed("target", window, cx, || vec![3_usize]);
    let now = target.read(cx).clone();
    column()
        .child(label("Click to mark, double click to move", cx))
        .child(
            Transfer::new(
                "perms",
                [
                    "Read", "Write", "Comment", "Share", "Export", "Delete", "Invite", "Billing",
                ],
            )
            .target(now)
            .on_change(move |v, _, cx| {
                let v = v.clone();
                update(&target, cx, |s| *s = v)
            }),
        )
        .into_any_element()
}
```

### Mentions

```rust
fn mentions(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(Mentions::new(
            "who",
            ["ada", "grace", "linus", "margaret", "alan", "barbara"],
        ))
        .into_any_element()
}
```

### IconPicker

```rust
fn icon_picker(window: &mut Window, cx: &mut App) -> AnyElement {
    let chosen = keyed("icon", window, cx, || Some(SharedString::from("rocket")));
    let now = chosen.read(cx).clone();
    let name = now.clone().unwrap_or_default();
    row()
        .child(IconPicker::new("pick").selected(now).on_change(move |v, _, cx| {
            let v = v.clone();
            update(&chosen, cx, |s| *s = Some(v))
        }))
        .child(label(name, cx))
        .into_any_element()
}
```

### EmojiPicker

```rust
fn emoji_picker(window: &mut Window, cx: &mut App) -> AnyElement {
    let chosen = keyed("emoji", window, cx, || None::<SharedString>);
    let now = chosen.read(cx).clone();
    row()
        .child(EmojiPicker::new("pick").selected(now).on_change(move |v, _, cx| {
            let v = v.clone();
            update(&chosen, cx, |s| *s = Some(v))
        }))
        .child(label("Choose a reaction", cx))
        .into_any_element()
}
```
