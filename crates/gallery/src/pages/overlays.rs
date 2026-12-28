use std::time::Duration;

use glint::{
    components::{button::*, overlays::*, pickers::Select},
    overlay::trigger_bounds,
    prelude::*,
    reveal::{Entrance, Motion},
    state::{keyed, update},
};

use super::feedback::{choice, toggle};
use crate::demo::{Demo, column, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo(
            "Dialog",
            "Fades and rises; Escape or a click outside closes",
            dialog,
        ),
        demo("AlertDialog", "A question that has to be answered", alert_dialog),
        demo("Drawer", "Slides in from any of four edges", drawer),
        demo("BottomSheet", "Drag the handle down to dismiss", bottom_sheet),
        demo("Popover", "A panel attached to its trigger", popover),
        demo("Popconfirm", "Confirm right next to the button", popconfirm),
        demo("Tooltip", "A label after a short rest", tooltip),
        demo("HoverCard", "A preview that stays while you read it", hover_card),
        demo(
            "DropdownMenu",
            "Icons, shortcuts, submenus and arrow keys",
            dropdown,
        ),
        demo("ContextMenu", "Right-click the area", context_menu),
        demo(
            "CommandPalette",
            "Type to filter, arrows and Enter to run",
            palette,
        ),
        demo("ToastStack", "Messages that slide in and leave", toasts),
        demo("NotificationBanner", "Folds away when closed", banner),
        demo("Tour", "A spotlight that glides between targets", tour),
        demo("Lightbox", "A full-window viewer with arrow keys", lightbox),
        demo(
            "Dialog from code",
            "open_dialog and DialogHost; this one only its button can close",
            dialog_from_code,
        ),
        demo("AlertDialog, one button", "A notice with its own content", alert_single),
        demo("Drawer footer", "Actions at the bottom, page left usable", drawer_footer),
        demo("Popover, controlled", "Your state says when it is open", popover_controlled),
        demo(
            "CommandPalette, inline",
            "In the page, with keywords, disabled rows and async results",
            palette_inline,
        ),
        demo(
            "Toast ids",
            "Update in place, stay until closed, click, clear",
            toast_ids,
        ),
    ]
}

const ENTRANCES: [(&str, Option<Entrance>); 8] = [
    ("Default", None),
    ("Fade", Some(Entrance::Fade)),
    ("Rise", Some(Entrance::Rise)),
    ("Drop", Some(Entrance::Drop)),
    ("Slide left", Some(Entrance::SlideLeft)),
    ("Slide right", Some(Entrance::SlideRight)),
    ("Zoom", Some(Entrance::Grow)),
    ("None", Some(Entrance::None)),
];

/// Pickers for how an overlay comes and goes. `None` keeps its own way.
fn entrance(window: &mut Window, cx: &mut App) -> (Option<Motion>, gpui::Div) {
    let state = keyed("entrance", window, cx, || 0usize);
    let chosen = *state.read(cx);
    let (speed, speeds) = choice("speed", ["Fast", "Normal", "Slow"], 1, window, cx);
    let motion = ENTRANCES[chosen]
        .1
        .map(|how| Motion::new(how).duration([140, 260, 700][speed]));
    let controls = row()
        .child(
            Select::new("entrance-pick", ENTRANCES.map(|e| e.0))
                .selected(Some(chosen))
                .width(140.0)
                .on_change(move |ix, _, cx| {
                    let ix = *ix;
                    update(&state, cx, |s| *s = ix);
                }),
        )
        // The speeds apply once an entrance is picked.
        .when(chosen > 0, |d| d.child(speeds));
    (motion, controls)
}

/// A remembered on/off value.
fn flag(key: &'static str, window: &mut Window, cx: &mut App) -> (bool, Entity<bool>) {
    let state = keyed(key, window, cx, || false);
    (*state.read(cx), state)
}

fn set(state: &Entity<bool>, value: bool) -> impl Fn(&mut Window, &mut App) + 'static + use<> {
    let state = state.clone();
    move |_, cx| update(&state, cx, |s| *s = value)
}

fn opener(id: &'static str, text: &'static str, state: &Entity<bool>) -> Button {
    let open = set(state, true);
    Button::new(id)
        .label(text)
        .variant(ButtonVariant::Outline)
        .tone(Tone::Neutral)
        .on_click(move |_, window, cx| open(window, cx))
}

/// A trigger with no click handler of its own.
fn trigger(id: &'static str, text: &'static str) -> Button {
    Button::new(id)
        .label(text)
        .variant(ButtonVariant::Outline)
        .tone(Tone::Neutral)
}

fn say(text: &'static str) -> impl Fn(&mut Window, &mut App) + 'static {
    move |window, cx| toast(Toast::new(text).tone(Tone::Success), window, cx)
}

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

fn menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::header("File"),
        MenuItem::new("New board")
            .icon("plus")
            .shortcut("Ctrl N")
            .on_select(say("New board")),
        MenuItem::new("Duplicate")
            .icon("copy")
            .shortcut("Ctrl D")
            .on_select(say("Duplicated")),
        MenuItem::new("Share").icon("share-2").submenu(vec![
            MenuItem::new("Copy link")
                .icon("link")
                .on_select(say("Link copied")),
            MenuItem::new("Send by mail")
                .icon("mail")
                .on_select(say("Mail ready")),
            MenuItem::new("Export").icon("download").submenu(vec![
                MenuItem::new("As PNG").on_select(say("PNG exported")),
                MenuItem::new("As PDF").on_select(say("PDF exported")),
            ]),
        ]),
        MenuItem::new("Locked").icon("lock").disabled(true),
        MenuItem::new("Documentation")
            .icon("book-open")
            .link("https://salah-driwa.github.io/glint-site/"),
        MenuItem::new("Storage").content(|_, cx| {
            column()
                .gap(px(3.0))
                .child(div().child("Storage"))
                .child(label("6.2 GB of 10 GB used", cx))
                .into_any_element()
        }),
        MenuItem::separator(),
        MenuItem::new("Delete")
            .icon("trash")
            .danger()
            .shortcut("Del")
            .on_select(say("Deleted")),
    ]
}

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

fn picture(ix: usize, width: f32, height: f32, cx: &App) -> gpui::Div {
    let t = cx.theme();
    div()
        .w(px(width))
        .h(px(height))
        .rounded(px(t.radius))
        .bg(linear_gradient(
            135.,
            linear_color_stop(t.series(ix), 0.),
            linear_color_stop(t.series(ix + 3), 1.),
        ))
}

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
