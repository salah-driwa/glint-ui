# `glint::components::navigation`

## API

### Tab

```rust
pub fn new(label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn badge(mut self, text: impl Into<SharedString>) -> Self
```

### TabsVariant

```rust
TabsVariant::{Underline, Pill}
```

### Tabs

A row of choices with a marker that slides to the chosen one. Draw the panel yourself.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn tab(mut self, tab: impl Into<Tab>) -> Self
pub fn selected(mut self, ix: usize) -> Self
pub fn variant(mut self, variant: TabsVariant) -> Self
pub fn plain(mut self) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### Breadcrumbs

The path to here. Long paths fold their middle into a menu.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(mut self, label: impl Into<SharedString>) -> Self
pub fn max(mut self, max: usize) -> Self
pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### Pagination

Page numbers, counted from 1, with a pill that slides to the current one.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn page(mut self, page: usize) -> Self
pub fn total(mut self, total: usize) -> Self
pub fn siblings(mut self, siblings: usize) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### Steps

Progress through numbered stages; the line between them fills as you go.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn step(mut self, title: impl Into<SharedString>) -> Self
pub fn step_with(mut self, title: impl Into<SharedString>, description: impl Into<SharedString>) -> Self
pub fn current(mut self, current: usize) -> Self
pub fn vertical(mut self) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### NavItem

```rust
pub fn new(icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn badge(mut self, text: impl Into<SharedString>) -> Self
pub fn section(mut self, title: impl Into<SharedString>) -> Self
```

### Sidebar

A side menu that narrows to icons. Give it a parent with a height.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn item(mut self, item: NavItem) -> Self
pub fn selected(mut self, ix: usize) -> Self
pub fn collapsed(mut self, collapsed: bool) -> Self
pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
pub fn on_toggle(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self
```

### Navbar

A top bar: brand, links with a sliding underline, and your actions on the right.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn brand(mut self, name: impl Into<SharedString>) -> Self
pub fn brand_icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn link(mut self, link: impl Into<Tab>) -> Self
pub fn selected(mut self, ix: usize) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### FloatingDock

An icon bar whose icons swell as the pointer passes.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(mut self, icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn action( mut self, icon: impl Into<SharedString>, label: impl Into<SharedString>, f: impl Fn(&mut Window, &mut App) + 'static, ) -> Self
```

### Menubar

File, Edit, View: once one menu is open, pointing at another switches to it.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn menu(mut self, title: impl Into<SharedString>, items: Vec<MenuItem>) -> Self
```

### TableOfContents

Headings of a page, with a bar that slides to the one being read.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn entry(mut self, label: impl Into<SharedString>, level: usize) -> Self
pub fn active(mut self, ix: usize) -> Self
pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### BottomNav

The tab bar at the bottom of a phone screen.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(mut self, item: NavItem) -> Self
pub fn selected(mut self, ix: usize) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### Burger

Three lines that turn into a cross.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn open(mut self, open: bool) -> Self
pub fn on_toggle(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self
```

### BackToTop

Appears once a list is scrolled down and glides it back up. Place it as a sibling of the scrolling element, inside a `.relative()` box.

```rust
pub fn new(id: impl Into<ElementId>, scroll: &ScrollHandle) -> Self
pub fn threshold(mut self, pixels: f32) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### Tabs

```rust
fn tabs(window: &mut Window, cx: &mut App) -> AnyElement {
    let (line, set_line) = index("line", 0, window, cx);
    let (pill, set_pill) = index("pill", 1, window, cx);
    column()
        .child(
            Tabs::new("underline")
                .tab(Tab::new("Overview").icon("house"))
                .tab(Tab::new("Activity").badge("12"))
                .tab("Settings")
                .selected(line)
                .on_change(set_line),
        )
        .child(motion::enter(
            ("panel", line),
            (0.0, 8.0),
            motion::BASE,
            div().child(["The overview panel.", "Twelve new events.", "Your settings."][line.min(2)]),
        ))
        .child(
            Tabs::new("pills")
                .variant(TabsVariant::Pill)
                .tab("Day")
                .tab("Week")
                .tab("Month")
                .tab("Year")
                .selected(pill)
                .on_change(set_pill),
        )
        .into_any_element()
}
```

### Breadcrumbs

```rust
fn breadcrumbs(window: &mut Window, cx: &mut App) -> AnyElement {
    let (picked, set) = index("picked", 5, window, cx);
    let names = ["Home", "Projects", "Glint", "Crates", "Components", "Navigation"];
    let mut crumbs = Breadcrumbs::new("crumbs").max(4).on_select(set);
    for name in names.into_iter().take(picked + 1) {
        crumbs = crumbs.item(name);
    }
    let reset = keyed("picked", window, cx, || 5usize);
    column()
        .child(crumbs)
        .child(
            div()
                .id("reset")
                .cursor_pointer()
                .child(label("Show the full path again", cx))
                .on_click(move |_, _, cx| update(&reset, cx, |s| *s = 5)),
        )
        .into_any_element()
}
```

### Pagination

```rust
fn pagination(window: &mut Window, cx: &mut App) -> AnyElement {
    let (page, set) = index("page", 1, window, cx);
    Pagination::new("pages")
        .page(page)
        .total(20)
        .on_change(set)
        .into_any_element()
}
```

### Steps

```rust
fn steps(window: &mut Window, cx: &mut App) -> AnyElement {
    let (at, set) = index("at", 1, window, cx);
    let (down, set_down) = index("down", 2, window, cx);
    column()
        .gap(px(24.0))
        .child(
            Steps::new("across")
                .step_with("Account", "Your details")
                .step_with("Shop", "Name and logo")
                .step_with("Payment", "How you are paid")
                .step("Done")
                .current(at)
                .on_change(set),
        )
        .child(
            Steps::new("down")
                .vertical()
                .step_with("Ordered", "Monday")
                .step_with("Printed", "Tuesday")
                .step_with("Shipped", "Today")
                .step("Delivered")
                .current(down)
                .on_change(set_down),
        )
        .into_any_element()
}
```

### Sidebar

```rust
fn sidebar(window: &mut Window, cx: &mut App) -> AnyElement {
    let (at, set) = index("at", 0, window, cx);
    let folded = keyed("folded", window, cx, || false);
    let collapsed = *folded.read(cx);
    let t = cx.theme().clone();
    div()
        .h(px(380.0))
        .flex()
        .rounded(px(t.radius))
        .border_1()
        .border_color(t.border)
        .overflow_hidden()
        .child(
            Sidebar::new("side")
                .title("Workspace")
                .item(NavItem::new("house", "Home").section("MAIN"))
                .item(NavItem::new("inbox", "Inbox").badge("4"))
                .item(NavItem::new("calendar", "Calendar"))
                .item(NavItem::new("folder", "Projects").section("LIBRARY"))
                .item(NavItem::new("image", "Media"))
                .item(NavItem::new("settings", "Settings"))
                .selected(at)
                .collapsed(collapsed)
                .on_select(set)
                .on_toggle(move |v, _, cx| {
                    let v = *v;
                    update(&folded, cx, |s| *s = v)
                }),
        )
        .child(div().flex_1().p_4().text_color(t.fg_muted).child("Page content"))
        .into_any_element()
}
```

### Navbar

```rust
fn navbar(window: &mut Window, cx: &mut App) -> AnyElement {
    let (at, set) = index("at", 0, window, cx);
    Navbar::new("top")
        .brand("Glint")
        .link("Components")
        .link("Themes")
        .link("Docs")
        .selected(at)
        .on_change(set)
        .child(Icon::new("search"))
        .child(Icon::new("bell"))
        .into_any_element()
}
```

### FloatingDock

```rust
fn dock(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .justify_center()
        .pt(px(16.0))
        .child(
            FloatingDock::new("dock")
                .item("house", "Home")
                .item("search", "Search")
                .item("mail", "Mail")
                .item("calendar", "Calendar")
                .item("image", "Photos")
                .item("terminal", "Terminal")
                .item("settings", "Settings"),
        )
        .into_any_element()
}
```

### Menubar

```rust
fn menubar(window: &mut Window, cx: &mut App) -> AnyElement {
    let chosen = keyed("chosen", window, cx, || SharedString::from("Nothing yet"));
    let item = |name: &'static str, keys: &'static str| {
        let chosen = chosen.clone();
        MenuItem::new(name)
            .shortcut(keys)
            .on_select(move |_, cx| update(&chosen, cx, |s| *s = name.into()))
    };
    let text = chosen.read(cx).clone();
    column()
        .child(
            Menubar::new("bar")
                .menu(
                    "File",
                    vec![
                        item("New", "Ctrl N"),
                        item("Open", "Ctrl O"),
                        MenuItem::separator(),
                        MenuItem::new("Recent").submenu(vec![item("Board one", ""), item("Board two", "")]),
                        item("Quit", "Alt F4"),
                    ],
                )
                .menu("Edit", vec![item("Undo", "Ctrl Z"), item("Redo", "Ctrl Y")])
                .menu(
                    "View",
                    vec![item("Zoom in", "Ctrl +"), item("Zoom out", "Ctrl -")],
                ),
        )
        .child(label(format!("Last chosen: {text}"), cx))
        .into_any_element()
}
```

### TableOfContents

```rust
fn contents(window: &mut Window, cx: &mut App) -> AnyElement {
    let (at, set) = index("at", 0, window, cx);
    TableOfContents::new("toc")
        .entry("Introduction", 0)
        .entry("Installation", 0)
        .entry("Cargo features", 1)
        .entry("Theming", 0)
        .entry("Accent colours", 1)
        .entry("Motion", 0)
        .active(at)
        .on_select(set)
        .into_any_element()
}
```

### BottomNav

```rust
fn bottom_nav(window: &mut Window, cx: &mut App) -> AnyElement {
    let (at, set) = index("at", 0, window, cx);
    let t = cx.theme().clone();
    div()
        .w(px(340.0))
        .rounded(px(t.radius))
        .border_1()
        .border_color(t.border)
        .child(
            BottomNav::new("phone")
                .item(NavItem::new("house", "Home"))
                .item(NavItem::new("search", "Search"))
                .item(NavItem::new("bell", "Alerts").badge("3"))
                .item(NavItem::new("user", "Me"))
                .selected(at)
                .on_change(set),
        )
        .into_any_element()
}
```

### Burger

```rust
fn burger(window: &mut Window, cx: &mut App) -> AnyElement {
    let open = keyed("open", window, cx, || false);
    let value = *open.read(cx);
    row()
        .child(Burger::new("burger").open(value).on_toggle(move |v, _, cx| {
            let v = *v;
            update(&open, cx, |s| *s = v)
        }))
        .child(label(if value { "Open" } else { "Closed" }, cx))
        .into_any_element()
}
```

### BackToTop

```rust
fn back_to_top(window: &mut Window, cx: &mut App) -> AnyElement {
    let scroll = keyed("scroll", window, cx, ScrollHandle::new).read(cx).clone();
    let t = cx.theme().clone();
    let mut list = div()
        .id("list")
        .h(px(220.0))
        .p_3()
        .flex()
        .flex_col()
        .gap_2()
        .overflow_y_scroll()
        .track_scroll(&scroll);
    for n in 1..=40 {
        list = list.child(div().flex_none().child(format!("Row {n}")));
    }
    div()
        .relative()
        .rounded(px(t.radius))
        .border_1()
        .border_color(t.border)
        .child(list)
        .child(BackToTop::new("top", &scroll).threshold(80.0))
        .into_any_element()
}
```
