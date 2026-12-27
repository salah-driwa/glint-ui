# `glint::components::actions`

## API

### IconButton

A round button with one icon that grows on hover, with an optional count badge.

```rust
pub fn new(id: impl Into<ElementId>, icon: impl Into<SharedString>) -> Self
pub fn variant(mut self, variant: ButtonVariant) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn badge(mut self, count: usize) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### ButtonGroup

Related actions joined into one bar. `on_click` gets the index of the item.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(mut self, label: impl Into<SharedString>) -> Self
pub fn icon_item(mut self, icon: impl Into<SharedString>) -> Self
pub fn labeled_item(mut self, icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn on_click(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self
```

### ToggleButton

A button that stays pressed.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn pressed(mut self, pressed: bool) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self
```

### ToggleGroup

Joined toggles. One choice by default, any number with `multiple`.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(mut self, label: impl Into<SharedString>) -> Self
pub fn icon_item(mut self, icon: impl Into<SharedString>) -> Self
pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self
pub fn multiple(mut self) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn on_change(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self
```

### SplitButton

A main action with a chevron that opens the other choices.

```rust
pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn option(mut self, label: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### FloatingActionButton

A round button that fans out more actions above it (speed dial).

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn action(mut self, icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### CopyButton

Copies its text and answers with a tick for a moment.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
```

### RippleButton

A wave spreads from where the mouse went down.

```rust
pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn pill(mut self) -> Self
pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### ShimmerButton

A band of light sweeps across again and again.

```rust
pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### GlowButton

A halo that breathes, and burns brighter under the mouse.

```rust
pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### HoldToConfirmButton

Fire only after the button has been held down long enough.

```rust
pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self
pub fn done_label(mut self, label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn duration(mut self, duration: Duration) -> Self
pub fn on_confirm(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### SlideToConfirm

Drag the knob to the far end to confirm.

```rust
pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self
pub fn done_label(mut self, label: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn on_confirm(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### ButtonStatus

```rust
ButtonStatus::{Idle, Loading, Done}
```

### StatefulButton

One button for idle, working and finished; the content rolls between them.

```rust
pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self
pub fn status(mut self, status: ButtonStatus) -> Self
pub fn loading_label(mut self, label: impl Into<SharedString>) -> Self
pub fn done_label(mut self, label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### Link

Text that draws its underline on hover. With `href` it opens the browser.

```rust
pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self
pub fn href(mut self, href: impl Into<SharedString>) -> Self
pub fn external(mut self) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### Button

```rust
fn buttons(_: &mut Window, cx: &mut App) -> AnyElement {
    let variants = [
        ("Primary", ButtonVariant::Primary),
        ("Secondary", ButtonVariant::Secondary),
        ("Outline", ButtonVariant::Outline),
        ("Ghost", ButtonVariant::Ghost),
        ("Soft", ButtonVariant::Soft),
    ];
    let tones = [
        ("Neutral", Tone::Neutral),
        ("Success", Tone::Success),
        ("Warning", Tone::Warning),
        ("Danger", Tone::Danger),
        ("Info", Tone::Info),
    ];
    column()
        .child(label("Variants", cx))
        .child(row().children(variants.map(|(name, v)| Button::new(name).label(name).variant(v))))
        .child(label("Tones", cx))
        .child(row().children(tones.map(|(name, t)| Button::new(name).label(name).tone(t))))
        .child(label("Sizes, icons and states", cx))
        .child(
            row()
                .child(Button::new("sm").label("Small").size(Size::Sm))
                .child(Button::new("md").label("Save").icon("check"))
                .child(Button::new("lg").label("Large").size(Size::Lg).pill())
                .child(Button::new("icon").icon("settings"))
                .child(Button::new("loading").label("Saving").loading(true))
                .child(Button::new("disabled").label("Disabled").disabled(true)),
        )
        .into_any_element()
}
```

### IconButton

```rust
fn icon_buttons(window: &mut Window, cx: &mut App) -> AnyElement {
    let count = keyed("count", window, cx, || 3usize);
    let value = *count.read(cx);
    let more = count.clone();
    row()
        .child(
            IconButton::new("bell", "bell")
                .badge(value)
                .on_click(move |_, cx| update(&more, cx, |c| *c += 1)),
        )
        .child(IconButton::new("heart", "heart").tone(Tone::Danger))
        .child(IconButton::new("gear", "settings").variant(ButtonVariant::Secondary))
        .child(IconButton::new("plus", "plus").variant(ButtonVariant::Outline))
        .child(
            IconButton::new("send", "send")
                .variant(ButtonVariant::Primary)
                .tone(Tone::Accent)
                .size(Size::Lg),
        )
        .child(
            IconButton::new("star", "star")
                .variant(ButtonVariant::Soft)
                .tone(Tone::Warning)
                .size(Size::Sm),
        )
        .child(IconButton::new("off", "trash").disabled(true))
        .into_any_element()
}
```

### ButtonGroup

```rust
fn button_group(window: &mut Window, cx: &mut App) -> AnyElement {
    let last = keyed("last", window, cx, || None::<usize>);
    let value = *last.read(cx);
    let set = last.clone();
    row()
        .child(
            ButtonGroup::new("edit")
                .labeled_item("copy", "Copy")
                .labeled_item("share-2", "Share")
                .labeled_item("download", "Export")
                .on_click(move |ix, _, cx| update(&set, cx, |l| *l = Some(ix))),
        )
        .child(
            ButtonGroup::new("align")
                .icon_item("bold")
                .icon_item("italic")
                .icon_item("underline")
                .size(Size::Sm),
        )
        .child(label(
            value.map_or("Nothing clicked".to_string(), |ix| format!("Clicked item {ix}")),
            cx,
        ))
        .into_any_element()
}
```

### SplitButton

```rust
fn split_button(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("picked", window, cx, || "Pick an option".to_string());
    let text = picked.read(cx).clone();
    let set = picked.clone();
    row()
        .child(
            SplitButton::new("merge", "Merge")
                .icon("git-merge")
                .option("Create a merge commit")
                .option("Squash and merge")
                .option("Rebase and merge")
                .on_select(move |ix, _, cx| {
                    let ix = *ix;
                    update(&set, cx, |p| *p = format!("Chose option {}", ix + 1))
                }),
        )
        .child(
            SplitButton::new("delete", "Delete")
                .tone(Tone::Danger)
                .option("Archive instead")
                .option("Delete for everyone"),
        )
        .child(label(text, cx))
        .into_any_element()
}
```

### ToggleButton

```rust
fn toggle_button(window: &mut Window, cx: &mut App) -> AnyElement {
    let pinned = keyed("pinned", window, cx, || false);
    let muted = keyed("muted", window, cx, || true);
    let (a, b) = (*pinned.read(cx), *muted.read(cx));
    row()
        .child(
            ToggleButton::new("pin")
                .icon("bookmark")
                .label("Bookmark")
                .pressed(a)
                .on_change(move |v, _, cx| update(&pinned, cx, |s| *s = *v)),
        )
        .child(
            ToggleButton::new("mute")
                .icon("bell-off")
                .pressed(b)
                .on_change(move |v, _, cx| update(&muted, cx, |s| *s = *v)),
        )
        .child(ToggleButton::new("off").label("Disabled").disabled(true))
        .into_any_element()
}
```

### ToggleGroup

```rust
fn toggle_group(window: &mut Window, cx: &mut App) -> AnyElement {
    let one = keyed("one", window, cx, || vec![0usize]);
    let many = keyed("many", window, cx, || vec![0usize, 2]);
    let (a, b) = (one.read(cx).clone(), many.read(cx).clone());
    row()
        .child(
            ToggleGroup::new("view")
                .item("Day")
                .item("Week")
                .item("Month")
                .selected(a)
                .on_change(move |v, _, cx| update(&one, cx, |s| *s = v.clone())),
        )
        .child(
            ToggleGroup::new("format")
                .icon_item("bold")
                .icon_item("italic")
                .icon_item("underline")
                .multiple()
                .selected(b)
                .on_change(move |v, _, cx| update(&many, cx, |s| *s = v.clone())),
        )
        .into_any_element()
}
```

### FloatingActionButton

```rust
fn fab(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .h(px(200.0))
        .items_end()
        .gap(px(120.0))
        .pl(px(120.0))
        .child(
            FloatingActionButton::new("create")
                .action("file-text", "New document")
                .action("image", "Upload image")
                .action("folder-plus", "New folder"),
        )
        .child(
            FloatingActionButton::new("compose")
                .icon("pencil")
                .tone(Tone::Success),
        )
        .into_any_element()
}
```

### CopyButton

```rust
fn copy(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(CopyButton::new("icon", "cargo add glint"))
        .child(CopyButton::new("text", "cargo add glint").label("Copy command"))
        .into_any_element()
}
```

### RippleButton

```rust
fn ripple(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(RippleButton::new("a", "Press me").size(Size::Lg))
        .child(RippleButton::new("b", "Pill ripple").tone(Tone::Success).pill())
        .child(RippleButton::new("c", "Neutral").tone(Tone::Neutral))
        .into_any_element()
}
```

### ShimmerButton

```rust
fn shimmer(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(ShimmerButton::new("a", "Get started").icon("sparkles"))
        .child(ShimmerButton::new("b", "Upgrade").tone(Tone::Warning))
        .into_any_element()
}
```

### GlowButton

```rust
fn glow(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .p(px(16.0))
        .gap(px(32.0))
        .child(GlowButton::new("a", "Launch").icon("rocket"))
        .child(GlowButton::new("b", "Go live").tone(Tone::Success))
        .into_any_element()
}
```

### HoldToConfirmButton

```rust
fn hold(window: &mut Window, cx: &mut App) -> AnyElement {
    let times = keyed("times", window, cx, || 0usize);
    let value = *times.read(cx);
    let count = times.clone();
    row()
        .child(
            HoldToConfirmButton::new("delete", "Hold to delete")
                .done_label("Deleted")
                .on_confirm(move |_, cx| update(&count, cx, |c| *c += 1)),
        )
        .child(
            HoldToConfirmButton::new("publish", "Hold to publish")
                .done_label("Published")
                .icon("upload")
                .tone(Tone::Accent),
        )
        .child(label(format!("Deleted {value} times"), cx))
        .into_any_element()
}
```

### SlideToConfirm

```rust
fn slide(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(SlideToConfirm::new("pay", "Slide to pay").done_label("Paid"))
        .child(
            SlideToConfirm::new("off", "Slide to power off")
                .tone(Tone::Danger)
                .width(340.0),
        )
        .into_any_element()
}
```

### StatefulButton

```rust
fn stateful(window: &mut Window, cx: &mut App) -> AnyElement {
    let status = keyed("status", window, cx, ButtonStatus::default);
    let value = *status.read(cx);
    let run = status.clone();
    row()
        .child(
            StatefulButton::new("send", "Send message")
                .status(value)
                .loading_label("Sending")
                .done_label("Sent")
                .on_click(move |window, cx| {
                    update(&run, cx, |s| *s = ButtonStatus::Loading);
                    let state = run.clone();
                    window
                        .spawn(cx, async move |cx| {
                            let steps = [(1400, ButtonStatus::Done), (1600, ButtonStatus::Idle)];
                            for (wait, next) in steps {
                                cx.background_executor().timer(Duration::from_millis(wait)).await;
                                cx.update(|_, cx| update(&state, cx, |s| *s = next)).ok();
                            }
                        })
                        .detach();
                }),
        )
        .into_any_element()
}
```

### Link

```rust
fn links(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .gap(px(24.0))
        .child(Link::new("plain", "Read the guide"))
        .child(Link::new("out", "gpui.rs").href("https://www.gpui.rs").external())
        .child(Link::new("quiet", "Privacy").tone(Tone::Neutral))
        .into_any_element()
}
```
