use std::time::Duration;

use glint::{
    components::{
        actions::*,
        button::{Button, ButtonVariant, Size},
    },
    prelude::*,
    state::{keyed, update},
};

use crate::demo::{Demo, column, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("Button", "Variants, tones, sizes and loading", buttons),
        demo(
            "IconButton",
            "The icon grows on hover, with a badge",
            icon_buttons,
        ),
        demo("ButtonGroup", "Related actions in one bar", button_group),
        demo(
            "SplitButton",
            "A main action with more behind the chevron",
            split_button,
        ),
        demo("ToggleButton", "Stays pressed", toggle_button),
        demo("ToggleGroup", "One choice or many", toggle_group),
        demo("FloatingActionButton", "A speed dial that fans out", fab),
        demo("CopyButton", "Copies and answers with a tick", copy),
        demo("RippleButton", "A wave from where you press", ripple),
        demo("ShimmerButton", "Light sweeping across", shimmer),
        demo("GlowButton", "A breathing halo", glow),
        demo("HoldToConfirmButton", "Keep holding to go through with it", hold),
        demo("SlideToConfirm", "Drag the knob to the end", slide),
        demo("StatefulButton", "Idle, loading, done", stateful),
        demo("Link", "The underline draws itself", links),
    ]
}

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

fn copy(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(CopyButton::new("icon", "cargo add glint"))
        .child(CopyButton::new("text", "cargo add glint").label("Copy command"))
        .into_any_element()
}

fn ripple(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(RippleButton::new("a", "Press me").size(Size::Lg))
        .child(RippleButton::new("b", "Pill ripple").tone(Tone::Success).pill())
        .child(RippleButton::new("c", "Neutral").tone(Tone::Neutral))
        .into_any_element()
}

fn shimmer(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(ShimmerButton::new("a", "Get started").icon("sparkles"))
        .child(ShimmerButton::new("b", "Upgrade").tone(Tone::Warning))
        .into_any_element()
}

fn glow(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .p(px(16.0))
        .gap(px(32.0))
        .child(GlowButton::new("a", "Launch").icon("rocket"))
        .child(GlowButton::new("b", "Go live").tone(Tone::Success))
        .into_any_element()
}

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

fn links(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .gap(px(24.0))
        .child(Link::new("plain", "Read the guide"))
        .child(Link::new("out", "gpui.rs").href("https://www.gpui.rs").external())
        .child(Link::new("quiet", "Privacy").tone(Tone::Neutral))
        .into_any_element()
}
