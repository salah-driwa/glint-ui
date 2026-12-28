# `glint::components::overlays`

## API

### Placement

Which side of the trigger a popup opens on, and how it lines up.

```rust
Placement::{BottomStart, Bottom, BottomEnd, TopStart, Top, TopEnd, Left, Right}
```

### Dialog

A centred window over the page. Controlled: the caller owns `open`.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn close_on_escape(mut self, close: bool) -> Self
pub fn close_on_backdrop(mut self, close: bool) -> Self
pub fn dismissible(mut self, dismissible: bool) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn close_button(mut self, show: bool) -> Self
pub fn open(mut self, open: bool) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn footer(mut self, action: impl IntoElement) -> Self
pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### DialogHost

Draws the dialogs opened with [`open_dialog`]. Put one in the window.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
```

### AlertDialog

A question that must be answered: outside clicks do not close it.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn single(mut self) -> Self
pub fn open(mut self, open: bool) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn confirm_label(mut self, label: impl Into<SharedString>) -> Self
pub fn cancel_label(mut self, label: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn on_confirm(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
pub fn on_cancel(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### Side

```rust
Side::{Left, Right, Top, Bottom}
```

### Drawer

A panel that slides in from an edge. `size` is its width or height.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn footer(mut self, action: impl IntoElement) -> Self
pub fn overlay(mut self, overlay: bool) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn close_button(mut self, show: bool) -> Self
pub fn open(mut self, open: bool) -> Self
pub fn side(mut self, side: Side) -> Self
pub fn size(mut self, size: f32) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### BottomSheet

A sheet from the bottom edge. Drag the handle down far enough to close it.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn open(mut self, open: bool) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### Popover

A panel next to its trigger, opened by clicking it.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn open(mut self, open: bool) -> Self
pub fn on_open_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self
pub fn trigger(mut self, trigger: impl IntoElement) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn padding(mut self, padding: f32) -> Self
pub fn content(mut self, f: impl Fn(Handler, &mut Window, &mut App) -> AnyElement + 'static) -> Self
pub fn placement(mut self, placement: Placement) -> Self
pub fn width(mut self, width: f32) -> Self
```

### Popconfirm

A small "are you sure?" popover next to the button that asks for it.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn trigger(mut self, trigger: impl IntoElement) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn confirm_label(mut self, label: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn placement(mut self, placement: Placement) -> Self
pub fn on_confirm(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### Tooltip

A short label that appears while the pointer rests on its child.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn delay(mut self, open_ms: u64, close_ms: u64) -> Self
pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self
pub fn placement(mut self, placement: Placement) -> Self
```

### HoverCard

A rich preview card on hover; it stays open while the pointer is over it.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn delay(mut self, open_ms: u64, close_ms: u64) -> Self
pub fn trigger(mut self, trigger: impl IntoElement) -> Self
pub fn placement(mut self, placement: Placement) -> Self
pub fn width(mut self, width: f32) -> Self
```

### MenuItem

One row of a menu.

```rust
pub fn new(label: impl Into<SharedString>) -> Self
pub fn separator() -> Self
pub fn header(label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self
pub fn danger(mut self) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn selected(mut self, selected: bool) -> Self
pub fn submenu(mut self, items: Vec<MenuItem>) -> Self
pub fn on_select(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
pub fn link(mut self, url: impl Into<SharedString>) -> Self
pub fn content(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self
```

### DropdownMenu

A menu that opens from a trigger, with icons, shortcuts, submenus and arrow keys.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn trigger(mut self, trigger: impl IntoElement) -> Self
pub fn items(mut self, items: Vec<MenuItem>) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn placement(mut self, placement: Placement) -> Self
```

### ContextMenu

Right-click its children to open a menu at the pointer.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn items(mut self, items: Vec<MenuItem>) -> Self
```

### Command

An entry of the command palette.

```rust
pub fn new(label: impl Into<SharedString>) -> Self
pub fn keywords<S: Into<SharedString>>(mut self, words: impl IntoIterator<Item = S>) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn group(mut self, group: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self
pub fn on_run(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### CommandPalette

Search and run anything from the keyboard.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn inline(mut self) -> Self
pub fn loading(mut self, loading: bool) -> Self
pub fn filter(mut self, filter: bool) -> Self
pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self
pub fn on_query( mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn open(mut self, open: bool) -> Self
pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self
pub fn commands(mut self, commands: Vec<Command>) -> Self
pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### Toast

A short message that leaves by itself. Show it with [`toast`].

```rust
pub fn new(title: impl Into<SharedString>) -> Self
pub fn id(mut self, id: impl Into<SharedString>) -> Self
pub fn persistent(mut self) -> Self
pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn action( mut self, label: impl Into<SharedString>, f: impl Fn(&mut Window, &mut App) + 'static, ) -> Self
pub fn duration(mut self, duration: Duration) -> Self
```

### ToastCorner

```rust
ToastCorner::{TopLeft, TopRight, BottomLeft, BottomRight}
```

### ToastVariant

```rust
ToastVariant::{Surface, Soft, Accent}
```

### ToastStack

Draws the queued toasts in a corner. Put one in the window.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn max(mut self, max: usize) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn variant(mut self, variant: ToastVariant) -> Self
pub fn corner(mut self, corner: ToastCorner) -> Self
```

### NotificationBanner

A full-width notice inside the page that folds away when closed.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn open(mut self, open: bool) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn action( mut self, label: impl Into<SharedString>, f: impl Fn(&mut Window, &mut App) + 'static, ) -> Self
pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### TourStep

One stop of a tour. Fill `target` by putting [`measure`]`(&target)` inside the element.

```rust
pub fn new( target: &Entity<TriggerBounds>, title: impl Into<SharedString>, body: impl Into<SharedString>, ) -> Self
```

### Tour

A guided walk: the page dims except for a hole that moves from target to target.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn open(mut self, open: bool) -> Self
pub fn step(mut self, step: usize) -> Self
pub fn steps(mut self, steps: Vec<TourStep>) -> Self
pub fn on_step(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### LightboxItem

One picture (or any element) shown by the lightbox.

```rust
pub fn new(draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self
pub fn caption(mut self, caption: impl Into<SharedString>) -> Self
```

### Lightbox

A full-window viewer with previous and next.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn open(mut self, open: bool) -> Self
pub fn index(mut self, index: usize) -> Self
pub fn items(mut self, items: Vec<LightboxItem>) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### Dialog

```rust
fn dialog(window: &mut Window, cx: &mut App) -> AnyElement {
    let (open, state) = flag("open", window, cx);
    let save = set(&state, false);
    let cancel = set(&state, false);
    let (motion, controls) = entrance(window, cx);
    let (closable, closes) = toggle("closable", "Close button", true, window, cx);
    let mut dialog = Dialog::new("dialog").close_button(closable);
    if let Some(motion) = motion {
        dialog = dialog.motion(motion);
    }
    column()
        .child(controls)
        .child(closes)
        .child(row().child(opener("open-dialog", "Edit profile", &state)))
        .child(
            dialog
                .open(open)
                .title("Edit profile")
                .description("Changes are saved when you press Save.")
                .on_close(set(&state, false))
                .child("Any elements can go here.")
                .child(
                    DropdownMenu::new("in-dialog")
                        .trigger(trigger("role", "Menu inside a dialog"))
                        .items(vec![MenuItem::new("Owner"), MenuItem::new("Member")]),
                )
                .footer(trigger("cancel", "Cancel").on_click(move |_, window, cx| cancel(window, cx)))
                .footer(
                    Button::new("save")
                        .label("Save")
                        .on_click(move |_, window, cx| save(window, cx)),
                ),
        )
        .into_any_element()
}
```

### AlertDialog

```rust
fn alert_dialog(window: &mut Window, cx: &mut App) -> AnyElement {
    let (open, state) = flag("open", window, cx);
    let done = set(&state, false);
    row()
        .child(opener("open-alert", "Delete project", &state))
        .child(
            AlertDialog::new("alert")
                .open(open)
                .title("Delete this project?")
                .description("Its boards and files are removed. This cannot be undone.")
                .confirm_label("Delete")
                .tone(Tone::Danger)
                .on_cancel(set(&state, false))
                .on_confirm(move |window, cx| {
                    done(window, cx);
                    say("Project deleted")(window, cx);
                }),
        )
        .into_any_element()
}
```

### Drawer

```rust
fn drawer(window: &mut Window, cx: &mut App) -> AnyElement {
    let side = keyed("side", window, cx, || None::<Side>);
    let last = keyed("last", window, cx, || Side::Right);
    let open = side.read(cx).is_some();
    let shown = *last.read(cx);
    let mut buttons = row();
    for (id, text, value) in [
        ("left", "Left", Side::Left),
        ("right", "Right", Side::Right),
        ("top", "Top", Side::Top),
        ("bottom", "Bottom", Side::Bottom),
    ] {
        let (side, last) = (side.clone(), last.clone());
        buttons = buttons.child(trigger(id, text).on_click(move |_, _, cx| {
            update(&last, cx, |s| *s = value);
            update(&side, cx, |s| *s = Some(value));
        }));
    }
    let size = match shown {
        Side::Left | Side::Right => 360.0,
        Side::Top | Side::Bottom => 260.0,
    };
    let (motion, controls) = entrance(window, cx);
    let mut drawer = Drawer::new("drawer");
    if let Some(motion) = motion {
        drawer = drawer.motion(motion);
    }
    column()
        .child(controls)
        .child(buttons)
        .child(
            drawer
                .open(open)
                .side(shown)
                .size(size)
                .title("Filters")
                .description("The page stays where it is behind.")
                .on_close(move |_, cx| update(&side, cx, |s| *s = None))
                .child("Put a form or a list here."),
        )
        .into_any_element()
}
```

### BottomSheet

```rust
fn bottom_sheet(window: &mut Window, cx: &mut App) -> AnyElement {
    let (open, state) = flag("open", window, cx);
    row()
        .child(opener("open-sheet", "Share", &state))
        .child(
            BottomSheet::new("sheet")
                .open(open)
                .title("Share this board")
                .on_close(set(&state, false))
                .child("Pull the handle down to close.")
                .child(
                    row()
                        .child(Button::new("copy").label("Copy link").icon("link"))
                        .child(trigger("mail", "Send by mail").icon("mail")),
                ),
        )
        .into_any_element()
}
```

### Popover

```rust
fn popover(window: &mut Window, cx: &mut App) -> AnyElement {
    let (motion, controls) = entrance(window, cx);
    let mut all = row();
    for (id, text, placement) in [
        ("below", "Below", Placement::BottomStart),
        ("above", "Above", Placement::Top),
        ("right", "Right", Placement::Right),
    ] {
        let mut popover = Popover::new(id);
        if let Some(motion) = motion {
            popover = popover.motion(motion);
        }
        all = all.child(
            popover
                .trigger(trigger("trigger", text))
                .placement(placement)
                .content(|close, _, cx| {
                    column()
                        .child("Dimensions")
                        .child(label("Width 100%, height auto", cx))
                        .child(
                            Button::new("done")
                                .label("Done")
                                .size(Size::Sm)
                                .on_click(move |_, window, cx| close(window, cx)),
                        )
                        .into_any_element()
                }),
        );
    }
    column().child(controls).child(all).into_any_element()
}
```

### Popconfirm

```rust
fn popconfirm(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(
            Popconfirm::new("remove")
                .trigger(trigger("remove-button", "Remove member").tone(Tone::Danger))
                .title("Remove this member?")
                .description("They lose access at once.")
                .confirm_label("Remove")
                .on_confirm(say("Member removed")),
        )
        .into_any_element()
}
```

### Tooltip

```rust
fn tooltip(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(
            Tooltip::new("save", "Save")
                .shortcut("Ctrl S")
                .child(trigger("a", "Above")),
        )
        .child(
            Tooltip::new("copy", "Copy to clipboard")
                .placement(Placement::Bottom)
                .child(trigger("b", "Below")),
        )
        .child(
            Tooltip::new("more", "More options")
                .placement(Placement::Right)
                .child(
                    Button::new("c")
                        .icon("ellipsis")
                        .variant(ButtonVariant::Secondary),
                ),
        )
        .into_any_element()
}
```

### HoverCard

```rust
fn hover_card(_: &mut Window, cx: &mut App) -> AnyElement {
    let t = cx.theme().clone();
    row()
        .child(
            HoverCard::new("person")
                .trigger(
                    div()
                        .text_color(t.accent)
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("@glint"),
                )
                .child(div().font_weight(FontWeight::SEMIBOLD).child("Glint"))
                .child(
                    div()
                        .text_color(t.fg_muted)
                        .child("Animated components for GPUI."),
                )
                .child(label("Rest the pointer here; the card stays.", cx)),
        )
        .into_any_element()
}
```

### DropdownMenu

```rust
fn dropdown(window: &mut Window, cx: &mut App) -> AnyElement {
    let (motion, controls) = entrance(window, cx);
    let menu = |id: &'static str| {
        let menu = DropdownMenu::new(id).items(menu_items());
        match motion {
            Some(motion) => menu.motion(motion),
            None => menu,
        }
    };
    column()
        .child(controls)
        .child(
            row()
                .child(
                    menu("actions")
                        .trigger(trigger("actions-button", "Actions").trailing_icon("chevron-down")),
                )
                .child(
                    menu("end")
                        .placement(Placement::BottomEnd)
                        .trigger(Button::new("dots").icon("ellipsis").variant(ButtonVariant::Ghost)),
                ),
        )
        .into_any_element()
}
```

### ContextMenu

```rust
fn context_menu(_: &mut Window, cx: &mut App) -> AnyElement {
    let t = cx.theme().clone();
    ContextMenu::new("context")
        .items(menu_items())
        .child(
            div()
                .h(px(120.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(t.radius))
                .border_1()
                .border_dashed()
                .border_color(t.border_strong)
                .text_color(t.fg_muted)
                .child("Right-click here"),
        )
        .into_any_element()
}
```

### CommandPalette

```rust
fn palette(window: &mut Window, cx: &mut App) -> AnyElement {
    let (open, state) = flag("open", window, cx);
    row()
        .child(opener("open-palette", "Open palette", &state).icon("command"))
        .child(
            CommandPalette::new("palette")
                .open(open)
                .on_close(set(&state, false))
                .commands(vec![
                    Command::new("New board")
                        .group("Create")
                        .icon("plus")
                        .shortcut("Ctrl N")
                        .on_run(say("New board")),
                    Command::new("New note")
                        .group("Create")
                        .icon("sticky-note")
                        .on_run(say("New note")),
                    Command::new("Search files")
                        .group("Go to")
                        .icon("search")
                        .on_run(say("Searching")),
                    Command::new("Calendar")
                        .group("Go to")
                        .icon("calendar")
                        .on_run(say("Calendar")),
                    Command::new("Settings")
                        .group("Go to")
                        .icon("settings")
                        .shortcut("Ctrl ,")
                        .on_run(say("Settings")),
                ]),
        )
        .into_any_element()
}
```

### ToastStack

```rust
fn toasts(window: &mut Window, cx: &mut App) -> AnyElement {
    let (motion, controls) = entrance(window, cx);
    let (variant, variants) = choice("variant", ["Surface", "Soft", "Accent"], 0, window, cx);
    let (corner, corners) = choice(
        "corner",
        ["Top left", "Top right", "Low left", "Low right"],
        3,
        window,
        cx,
    );
    let mut stack = ToastStack::new("toasts")
        .variant([ToastVariant::Surface, ToastVariant::Soft, ToastVariant::Accent][variant])
        .corner(
            [
                ToastCorner::TopLeft,
                ToastCorner::TopRight,
                ToastCorner::BottomLeft,
                ToastCorner::BottomRight,
            ][corner],
        );
    if let Some(motion) = motion {
        stack = stack.motion(motion);
    }
    let buttons =
        row()
            .child(trigger("plain", "Message").on_click(|_, window, cx| {
                toast(Toast::new("Draft saved").description("Just now."), window, cx)
            }))
            .child(trigger("success", "Success").on_click(|_, window, cx| say("Upload finished")(window, cx)))
            .child(trigger("danger", "Error with action").on_click(|_, window, cx| {
                toast(
                    Toast::new("Could not sync")
                        .description("The server did not answer.")
                        .tone(Tone::Danger)
                        .duration(Duration::from_secs(7))
                        .action("Retry", say("Synced")),
                    window,
                    cx,
                )
            }))
            .child(stack);
    column()
        .child(controls)
        .child(variants)
        .child(corners)
        .child(buttons)
        .into_any_element()
}
```

### NotificationBanner

```rust
fn banner(window: &mut Window, cx: &mut App) -> AnyElement {
    let (hidden, state) = flag("hidden", window, cx);
    let show = set(&state, false);
    column()
        .child(
            NotificationBanner::new("update", "Version 2 is ready to install.")
                .open(!hidden)
                .icon("sparkles")
                .action("Restart", say("Restarting"))
                .on_close(set(&state, true)),
        )
        .child(row().child(trigger("show", "Show again").on_click(move |_, window, cx| show(window, cx))))
        .into_any_element()
}
```

### Tour

```rust
fn tour(window: &mut Window, cx: &mut App) -> AnyElement {
    let (open, state) = flag("open", window, cx);
    let step = keyed("step", window, cx, || 0usize);
    let search = trigger_bounds("search", window, cx);
    let create = trigger_bounds("create", window, cx);
    let share = trigger_bounds("share", window, cx);
    let target = |bounds, child: Button| div().relative().child(measure(bounds)).child(child);
    let start = {
        let (state, step) = (state.clone(), step.clone());
        move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
            update(&step, cx, |s| *s = 0);
            update(&state, cx, |s| *s = true);
        }
    };
    let current = *step.read(cx);
    row()
        .child(Button::new("start").label("Start tour").on_click(start))
        .child(target(&search, trigger("s", "Search").icon("search")))
        .child(target(&create, trigger("c", "Create").icon("plus")))
        .child(target(&share, trigger("h", "Share").icon("share-2")))
        .child(
            Tour::new("tour")
                .open(open)
                .step(current)
                .steps(vec![
                    TourStep::new(&search, "Search", "Find any board or note."),
                    TourStep::new(&create, "Create", "Start something new here."),
                    TourStep::new(&share, "Share", "Invite people to work with you."),
                ])
                .on_step(move |ix, _, cx| {
                    let ix = *ix;
                    update(&step, cx, |s| *s = ix)
                })
                .on_close(set(&state, false)),
        )
        .into_any_element()
}
```

### Lightbox

```rust
fn lightbox(window: &mut Window, cx: &mut App) -> AnyElement {
    let (open, state) = flag("open", window, cx);
    let index = keyed("index", window, cx, || 0usize);
    let current = *index.read(cx);
    let mut thumbs = row();
    for (ix, id) in ["one", "two", "three"].into_iter().enumerate() {
        let (state, index) = (state.clone(), index.clone());
        thumbs = thumbs.child(
            picture(ix, 110.0, 76.0, cx)
                .id(id)
                .cursor_pointer()
                .hover(|s| s.opacity(0.85))
                .on_click(move |_, _, cx| {
                    update(&index, cx, |s| *s = ix);
                    update(&state, cx, |s| *s = true);
                }),
        );
    }
    let items = (0..3)
        .map(|ix| {
            LightboxItem::new(move |_, cx| picture(ix, 640.0, 420.0, cx).into_any_element())
                .caption(["Dawn", "Harbour", "Meadow"][ix])
        })
        .collect();
    thumbs
        .child(
            Lightbox::new("lightbox")
                .open(open)
                .index(current)
                .items(items)
                .on_change(move |ix, _, cx| {
                    let ix = *ix;
                    update(&index, cx, |s| *s = ix)
                })
                .on_close(set(&state, false)),
        )
        .into_any_element()
}
```

### Dialog from code

```rust
fn dialog_from_code(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(trigger("code-dialog", "Open from code").on_click(|_, _, cx| {
            open_dialog("terms", cx, |dialog, _, _| {
                dialog
                    .title("Accept the terms")
                    .description("Escape and clicks outside do nothing here.")
                    .dismissible(false)
                    .footer(
                        Button::new("accept")
                            .label("Accept")
                            .on_click(|_, window, cx| close_dialog("terms", window, cx)),
                    )
            })
        }))
        .child(DialogHost::new("dialogs"))
        .into_any_element()
}
```

### AlertDialog, one button

```rust
fn alert_single(window: &mut Window, cx: &mut App) -> AnyElement {
    let (open, state) = flag("open", window, cx);
    row()
        .child(opener("open-notice", "Show a notice", &state))
        .child(
            AlertDialog::new("notice")
                .single()
                .open(open)
                .title("Export finished")
                .confirm_label("Got it")
                .child(div().text_size(px(12.0)).child("3 files were written."))
                .on_confirm(set(&state, false)),
        )
        .into_any_element()
}
```

### Drawer footer

```rust
fn drawer_footer(window: &mut Window, cx: &mut App) -> AnyElement {
    let (open, state) = flag("open", window, cx);
    let done = set(&state, false);
    let (dim, dims) = toggle("dim", "Dim the page", false, window, cx);
    row()
        .child(opener("open-filters", "Filters", &state))
        .child(dims)
        .child(
            Drawer::new("filters")
                .open(open)
                .overlay(dim)
                .title("Filters")
                .on_close(set(&state, false))
                .child("The list behind stays usable when the page is not dimmed.")
                .footer(
                    Button::new("apply")
                        .label("Apply")
                        .on_click(move |_, window, cx| done(window, cx)),
                ),
        )
        .into_any_element()
}
```

### Popover, controlled

```rust
fn popover_controlled(window: &mut Window, cx: &mut App) -> AnyElement {
    let (open, state) = flag("open", window, cx);
    row()
        .child(
            Popover::new("controlled")
                .open(open)
                .on_open_change(move |to, _, cx| {
                    let to = *to;
                    update(&state, cx, |s| *s = to);
                })
                .trigger(trigger("controlled-trigger", "Details"))
                .content(|_, _, _| div().child("Opened by your state.").into_any_element()),
        )
        .child(label(if open { "open" } else { "closed" }, cx))
        .into_any_element()
}
```

### CommandPalette, inline

```rust
fn palette_inline(window: &mut Window, cx: &mut App) -> AnyElement {
    let (loading, loads) = toggle("searching", "Searching", false, window, cx);
    column()
        .w(px(360.0))
        .child(loads)
        .child(
            CommandPalette::new("inline")
                .inline()
                .loading(loading)
                .placeholder("Try \"dark\"...")
                .commands(vec![
                    Command::new("Toggle theme")
                        .icon("sun")
                        .keywords(["dark", "light"]),
                    Command::new("New project").icon("plus"),
                    Command::new("Publish").icon("sparkles").disabled(true),
                    Command::new("Open settings").icon("settings"),
                ]),
        )
        .into_any_element()
}
```

### Toast ids

```rust
fn toast_ids(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(trigger("upload", "Start upload").on_click(|_, window, cx| {
            let note = Toast::new("Uploading...").id("upload").persistent();
            toast(note, window, cx)
        }))
        .child(trigger("uploaded", "Finish it").on_click(|_, window, cx| {
            let note = Toast::new("Uploaded")
                .id("upload")
                .tone(Tone::Success)
                .description("Click to dismiss")
                .on_click(|_, _| {});
            toast(note, window, cx)
        }))
        .child(trigger("clear", "Clear all").on_click(|_, window, cx| clear_toasts(window, cx)))
        .child(ToastStack::new("id-toasts").max(3))
        .into_any_element()
}
```
