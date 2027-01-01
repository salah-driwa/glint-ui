use glint::components::shell::{Shell, page};
use glint::components::button::{Button, ButtonVariant, Size};
use glint::components::workbench::{StatusBar, StatusItem, TitleBar, Toolbar};
use glint::{
    components::{navigation::*, overlays::MenuItem},
    prelude::*,
    state::{keyed, update},
};
use gpui::ScrollHandle;

use crate::demo::{Demo, column, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("Tabs", "A marker that slides: underline or pill", tabs),
        demo("Breadcrumbs", "Long paths fold into a menu", breadcrumbs),
        demo("Pagination", "A pill that follows the current page", pagination),
        demo("Steps", "The line fills as you move on", steps),
        demo("Sidebar", "Narrows to icons; the highlight glides", sidebar),
        demo("Navbar", "Brand, links and actions", navbar),
        demo("FloatingDock", "Icons swell under the pointer", dock),
        demo("Menubar", "Point along the bar to switch menus", menubar),
        demo("TableOfContents", "A bar beside the current heading", contents),
        demo("BottomNav", "The tab bar of a phone screen", bottom_nav),
        demo("Burger", "Lines that turn into a cross", burger),
        demo("BackToTop", "Scroll the list, then ride back up", back_to_top),
        demo("Toolbar", "Icon tools with tooltips and toggles", toolbar),
        demo("TitleBar", "The window's own title bar, with its buttons", title_bar),
        demo("StatusBar", "The strip at the bottom of a window", status_bar),
        demo(
            "Tabs that close",
            "Scrolls, closes, disables; arrows move with the keyboard",
            tabs_more,
        ),
        demo("Pagination, compact", "Small, and disabled", pagination_compact),
        demo("Steps with icons", "Icons and a disabled stage", steps_icons),
        demo(
            "Sidebar, nested",
            "Folding groups, suffix, disabled rows, footer",
            sidebar_nested,
        ),
        demo("History", "Undo and redo for any value", history),
        demo("Shell", "Title bar, side menu, theme switch and a screen", shell),
    ]
}

/// A remembered index and the handler that changes it.
fn index(
    key: &'static str,
    start: usize,
    window: &mut Window,
    cx: &mut App,
) -> (usize, impl Fn(&usize, &mut Window, &mut App) + 'static + use<>) {
    let state = keyed(key, window, cx, move || start);
    let value = *state.read(cx);
    (value, move |v: &usize, _: &mut Window, cx: &mut App| {
        let v = *v;
        update(&state, cx, |s| *s = v)
    })
}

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

fn pagination(window: &mut Window, cx: &mut App) -> AnyElement {
    let (page, set) = index("page", 1, window, cx);
    Pagination::new("pages")
        .page(page)
        .total(20)
        .on_change(set)
        .into_any_element()
}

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

fn toolbar(window: &mut Window, cx: &mut App) -> AnyElement {
    let on = keyed("on", window, cx, || vec![0usize]);
    let active = on.read(cx).clone();
    column()
        .h(px(90.0))
        .justify_end()
        .items_start()
        .child(
            Toolbar::new("tools")
                .tool("star", "Favourite")
                .tool("eye", "Preview")
                .tool("bell", "Notify")
                .divider()
                .tool("copy", "Copy")
                .tool("search", "Find")
                .active(active)
                .on_action(move |ix, _, cx| {
                    let ix = *ix;
                    update(&on, cx, |on| {
                        match on.iter().position(|v| *v == ix) {
                            Some(at) => {
                                on.remove(at);
                            }
                            None => on.push(ix),
                        }
                    })
                }),
        )
        .into_any_element()
}

fn status_bar(window: &mut Window, cx: &mut App) -> AnyElement {
    let problems = keyed("problems", window, cx, || 2usize);
    let count = *problems.read(cx);
    StatusBar::new("status")
        .left(StatusItem::new("main").icon("folder"))
        .left(
            StatusItem::new(format!("{count} problems"))
                .icon("triangle-alert")
                .tone(if count > 0 { Tone::Warning } else { Tone::Success })
                .on_click(move |_, cx| update(&problems, cx, |p| *p = p.checked_sub(1).unwrap_or(3))),
        )
        .right(StatusItem::new("Ln 12, Col 4"))
        .right(StatusItem::new("UTF-8"))
        .right(StatusItem::new("Ready").icon("check").tone(Tone::Success))
        .into_any_element()
}

fn title_bar(window: &mut Window, cx: &mut App) -> AnyElement {
    let saved = keyed("saved", window, cx, || false);
    let done = *saved.read(cx);
    let t = cx.theme().clone();
    div()
        .w_full()
        .rounded(px(t.radius))
        .border_1()
        .border_color(t.border)
        .overflow_hidden()
        .child(
            TitleBar::new("title")
                .icon("folder")
                .title("Planner")
                .subtitle(if done { "roadmap.md" } else { "roadmap.md (edited)" })
                .action(
                    Button::new("save")
                        .icon("check")
                        .variant(ButtonVariant::Ghost)
                        .size(Size::Sm)
                        .on_click(move |_, _, cx| update(&saved, cx, |s| *s = !*s)),
                ),
        )
        .child(div().h(px(90.0)))
        .into_any_element()
}

fn tabs_more(window: &mut Window, cx: &mut App) -> AnyElement {
    let names = keyed("names", window, cx, || (1..9).collect::<Vec<usize>>());
    let (at, set) = index("at", 0, window, cx);
    let list = names.read(cx).clone();
    let (add, close) = (names.clone(), names);
    let mut tabs = Tabs::new("files")
        .scrollable()
        .selected(at)
        .on_change(set)
        .on_close(move |ix, _, cx| {
            let ix = *ix;
            update(&close, cx, |n| {
                n.remove(ix);
            });
        })
        .suffix(
            Button::new("new-tab")
                .icon("plus")
                .variant(ButtonVariant::Ghost)
                .size(Size::Sm)
                .tooltip("New file")
                .on_click(move |_, _, cx| {
                    update(&add, cx, |n| n.push(n.last().map_or(1, |l| l + 1)))
                }),
        );
    for (ix, n) in list.into_iter().enumerate() {
        tabs = tabs.tab(Tab::new(format!("File {n}")).disabled(ix == 2));
    }
    div().w(px(460.0)).child(tabs).into_any_element()
}

fn pagination_compact(window: &mut Window, cx: &mut App) -> AnyElement {
    let (at, set) = index("at", 3, window, cx);
    column()
        .child(
            Pagination::new("compact")
                .compact()
                .page(at.max(1))
                .total(12)
                .on_change(set),
        )
        .child(Pagination::new("off").disabled(true).page(2).total(5))
        .into_any_element()
}

fn steps_icons(window: &mut Window, cx: &mut App) -> AnyElement {
    let (at, set) = index("at", 1, window, cx);
    Steps::new("icons")
        .item(Step::new("Cart").icon("inbox"))
        .item(Step::new("Address").icon("house").description("Where to"))
        .item(Step::new("Gift wrap").icon("sparkles").disabled(true))
        .item(Step::new("Done").icon("check"))
        .current(at)
        .on_change(set)
        .into_any_element()
}

fn sidebar_nested(window: &mut Window, cx: &mut App) -> AnyElement {
    let (at, set) = index("at", 2, window, cx);
    let t = cx.theme().clone();
    div()
        .h(px(300.0))
        .flex()
        .rounded(px(t.radius))
        .border_1()
        .border_color(t.border)
        .overflow_hidden()
        .child(
            Sidebar::new("nested")
                .title("Docs")
                .item(NavItem::new("house", "Home"))
                .item(
                    NavItem::new("folder", "Guides")
                        .child(NavItem::new("image", "Theming"))
                        .child(NavItem::new("sparkles", "Motion")),
                )
                .item(
                    NavItem::new("inbox", "Updates").suffix(|_, cx| {
                        div()
                            .size(px(8.0))
                            .rounded_full()
                            .bg(cx.theme().accent)
                            .into_any_element()
                    }),
                )
                .item(NavItem::new("settings", "Admin").disabled(true))
                .footer(label("Signed in as Sam", cx))
                .selected(at)
                .on_select(set),
        )
        .into_any_element()
}

fn history(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = keyed("history", window, cx, || {
        glint::components::history::History::new(0i64)
    });
    let h = state.read(cx);
    let (value, can_undo, can_redo) = (*h.get(), h.can_undo(), h.can_redo());
    let button = |id: &'static str, text: &'static str, off: bool, step: i8| {
        let state = state.clone();
        Button::new(id)
            .label(text)
            .size(Size::Sm)
            .variant(ButtonVariant::Secondary)
            .disabled(off)
            .on_click(move |_, _, cx| {
                update(&state, cx, |h| match step {
                    0 => h.push(*h.get() + 1),
                    1 => {
                        h.redo();
                    }
                    _ => {
                        h.undo();
                    }
                })
            })
    };
    row()
        .child(button("undo", "Undo", !can_undo, -1))
        .child(button("redo", "Redo", !can_redo, 1))
        .child(button("bump", "Add one", false, 0))
        .child(div().child(value.to_string()))
        .into_any_element()
}

fn shell(window: &mut Window, cx: &mut App) -> AnyElement {
    let (selected, select) = index("shell-screen", 0, window, cx);
    let t = cx.theme().clone();
    div()
        .w_full()
        .h(px(320.0))
        .rounded(px(t.radius))
        .border_1()
        .border_color(t.border)
        .overflow_hidden()
        .child(
            Shell::new("Planner", "folder")
                .status("sample data")
                .item("house", "Home")
                .item("inbox", "Inbox")
                .selected(selected)
                .on_select(move |ix, window, cx| select(&ix, window, cx))
                .child(page("shell-page", [div().child(format!("Screen {}", selected + 1)).into_any_element()])),
        )
        .into_any_element()
}
