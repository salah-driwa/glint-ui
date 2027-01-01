//! Keyboard, focus, overlays, toasts, lists and layout: driven in a headless window.

use std::{cell::RefCell, rc::Rc};

use glint::{
    components::{
        ai::MessageList,
        button::Button,
        history::History,
        layout::{Accordion, AccordionItem, SplitPane, SplitPanes, dashboard_grid},
        layout::{GridArea, GridItem, GridLayoutState},
        motion_fx::Carousel,
        navigation::{NavItem, Pagination, Sidebar, Tab, Tabs},
        shell::Shell,
        overlays::{
            AlertDialog, Command, CommandPalette, Dialog, DialogHost, Popover, Toast, ToastStack,
            clear_toasts, dismiss_toast, open_dialog, toast, toast_showing,
        },
        text::Markdown,
    },
    prelude::*,
};
use gpui::{
    KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton, ScrollHandle, TestAppContext,
    VisualTestContext, point, px, size,
};

type Log<T> = Rc<RefCell<Vec<T>>>;

struct Host(Box<dyn Fn() -> AnyElement>);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(20.0)).child((self.0)())
    }
}

fn show<E: IntoElement>(app: &mut TestAppContext, build: impl Fn() -> E + 'static) -> &mut VisualTestContext {
    app.update(|cx| {
        glint::init(cx);
        cx.set_reduce_motion(true);
    });
    let (_, cx) = app.add_window_view(move |window, cx| {
        let host = cx.new(|_| Host(Box::new(move || build().into_any_element())));
        gpui_kit::base::Root::new(host, window, cx)
    });
    cx.simulate_resize(size(px(700.0), px(500.0)));
    draw(cx);
    cx
}

/// Settle, then paint once more so measured things and focus catch up.
fn draw(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
    }
    cx.run_until_parked();
}

/// A whole key press: Enter and Space click on the way up.
fn press(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    draw(cx);
}

/// A callback that notes a value.
fn note<T: Clone + 'static>(log: &Log<T>, value: T) -> impl Fn(&mut Window, &mut App) + 'static {
    let log = log.clone();
    move |_, _| log.borrow_mut().push(value.clone())
}

#[test]
fn history_steps_back_and_forward() {
    let mut h = History::new(0).limit(2);
    for n in 1..=3 {
        h.push(n);
    }
    h.push(3);
    assert!(h.undo() && h.undo());
    assert!(!h.undo(), "only two steps are kept");
    assert_eq!(*h.get(), 1);
    assert!(h.redo());
    h.push(9);
    assert!(!h.can_redo());
    assert_eq!(*h.get(), 9);
}

#[gpui::test]
fn buttons_work_from_the_keyboard(app: &mut TestAppContext) {
    let log = Log::<usize>::default();
    let l = log.clone();
    let cx = show(app, move || {
        div()
            .flex()
            .child(Button::new("a").label("A").on_click({
                let f = note(&l, 0);
                move |_, w, cx| f(w, cx)
            }))
            .child(Button::new("off").label("Off").disabled(true))
            .child(Button::new("b").label("B").on_click({
                let f = note(&l, 1);
                move |_, w, cx| f(w, cx)
            }))
    });
    press(cx, "tab");
    press(cx, "enter");
    press(cx, "tab");
    press(cx, "space");
    assert_eq!(*log.borrow(), [0, 1], "the disabled button is skipped");
}

#[gpui::test]
fn tabs_move_with_arrows_and_skip_disabled(app: &mut TestAppContext) {
    let (value, log) = (Rc::new(RefCell::new(0_usize)), Log::<usize>::default());
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || {
        let (v2, l) = (v.clone(), l.clone());
        Tabs::new("t")
            .tab("One")
            .tab(Tab::new("Two").disabled(true))
            .tab("Three")
            .selected(*v.borrow())
            .on_change(move |ix, window, _| {
                *v2.borrow_mut() = *ix;
                l.borrow_mut().push(*ix);
                window.refresh();
            })
    });
    press(cx, "tab");
    press(cx, "right");
    press(cx, "right");
    press(cx, "end");
    assert_eq!(*log.borrow(), [2, 0, 2]);
}

#[gpui::test]
fn accordion_is_controlled_and_keyed(app: &mut TestAppContext) {
    let (open, log) = (Rc::new(RefCell::new(Vec::new())), Log::<Vec<usize>>::default());
    let (o, l) = (open.clone(), log.clone());
    let cx = show(app, move || {
        let (o2, l) = (o.clone(), l.clone());
        Accordion::new("a")
            .open(o.borrow().clone())
            .on_toggle(move |next, window, _| {
                *o2.borrow_mut() = next.clone();
                l.borrow_mut().push(next.clone());
                window.refresh();
            })
            .item(AccordionItem::new("Off").disabled(true))
            .item(AccordionItem::new("On").child("body"))
    });
    press(cx, "tab");
    press(cx, "enter");
    press(cx, "enter");
    assert_eq!(*log.borrow(), [vec![1], vec![]]);
}

#[gpui::test]
fn sidebar_numbers_nested_items_and_walks_with_keys(app: &mut TestAppContext) {
    let log = Log::<usize>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let l = l.clone();
        div().h(px(400.0)).child(
            Sidebar::new("s")
                .item(NavItem::new("house", "Home"))
                .item(NavItem::new("folder", "Group").child(NavItem::new("image", "Inside")))
                .item(NavItem::new("inbox", "Off").disabled(true))
                .item(NavItem::new("settings", "Last"))
                .on_select(move |ix, _, _| l.borrow_mut().push(*ix)),
        )
    });
    press(cx, "tab");
    for _ in 0..3 {
        press(cx, "down");
    }
    press(cx, "enter");
    assert_eq!(*log.borrow(), [4]);
    // Left folds the group; the row after it is then the one below the group.
    press(cx, "up");
    press(cx, "up");
    press(cx, "left");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(*log.borrow(), [4, 4]);
}

#[gpui::test]
fn shell_side_menu_selects_a_screen(app: &mut TestAppContext) {
    let log = Log::<usize>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let l = l.clone();
        div().h(px(400.0)).child(
            Shell::new("App", "folder")
                .item("house", "Home")
                .item("inbox", "Inbox")
                .on_select(move |ix, _, _| l.borrow_mut().push(ix)),
        )
    });
    // Past the title bar's buttons to the menu.
    for _ in 0..6 {
        press(cx, "tab");
        press(cx, "down");
        press(cx, "enter");
        if !log.borrow().is_empty() {
            break;
        }
    }
    assert_eq!(log.borrow().first(), Some(&1));
}

#[gpui::test]
fn dialog_traps_focus_and_gives_it_back(app: &mut TestAppContext) {
    let open = Rc::new(RefCell::new(false));
    let log = Log::<&'static str>::default();
    let (o, l) = (open.clone(), log.clone());
    let cx = show(app, move || {
        let (show_it, hide) = (o.clone(), o.clone());
        let (a, b) = (note(&l, "opener"), note(&l, "inside"));
        div()
            .child(Button::new("opener").label("Open").on_click(move |_, w, cx| {
                a(w, cx);
                *show_it.borrow_mut() = true;
                w.refresh();
            }))
            .child(Button::new("after").label("After"))
            .child(
                Dialog::new("d")
                    .open(*o.borrow())
                    .close_button(false)
                    .footer(Button::new("in").label("In").on_click(move |_, w, cx| b(w, cx)))
                    .on_close(move |w, _| {
                        *hide.borrow_mut() = false;
                        w.refresh();
                    }),
            )
    });
    press(cx, "tab");
    press(cx, "enter");
    assert!(*open.borrow());
    // Round and round stays inside.
    for _ in 0..3 {
        press(cx, "tab");
        press(cx, "enter");
    }
    assert_eq!(*log.borrow(), ["opener", "inside", "inside", "inside"]);
    press(cx, "escape");
    assert!(!*open.borrow());
    press(cx, "enter");
    assert_eq!(log.borrow().last(), Some(&"opener"));
    assert!(*open.borrow());
}

#[gpui::test]
fn dialog_can_refuse_to_be_dismissed(app: &mut TestAppContext) {
    let log = Log::<()>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let f = note(&l, ());
        Dialog::new("d").open(true).dismissible(false).on_close(f)
    });
    press(cx, "escape");
    cx.simulate_click(point(px(5.0), px(5.0)), Modifiers::none());
    assert!(log.borrow().is_empty());
}

#[gpui::test]
fn enter_confirms_an_alert(app: &mut TestAppContext) {
    let log = Log::<&'static str>::default();
    let l = log.clone();
    let cx = show(app, move || {
        AlertDialog::new("a")
            .open(true)
            .on_confirm(note(&l, "yes"))
            .on_cancel(note(&l, "no"))
    });
    press(cx, "enter");
    // Tab moves to the other button, and Enter then presses that one.
    press(cx, "tab");
    press(cx, "enter");
    press(cx, "escape");
    assert_eq!(*log.borrow(), ["yes", "no", "no"]);
}

#[gpui::test]
fn a_dialog_opened_from_code_closes_from_code(app: &mut TestAppContext) {
    let log = Log::<()>::default();
    let cx = show(app, || DialogHost::new("host"));
    let l = log.clone();
    cx.update(|_, cx| {
        let l = l.clone();
        open_dialog("x", cx, move |dialog, _, _| {
            dialog.title("Hi").on_close(note(&l, ()))
        });
    });
    draw(cx);
    press(cx, "escape");
    press(cx, "escape");
    assert_eq!(log.borrow().len(), 1, "it is gone after the first Escape");
}

#[gpui::test]
fn toasts_update_by_id_and_can_be_closed(app: &mut TestAppContext) {
    let cx = show(app, || ToastStack::new("t").max(2));
    cx.update(|window, cx| {
        toast(Toast::new("Sending").id("send").persistent(), window, cx);
        toast(Toast::new("Sent").id("send"), window, cx);
        toast(Toast::new("Other").id("other").persistent(), window, cx);
    });
    cx.executor().advance_clock(std::time::Duration::from_secs(10));
    draw(cx);
    cx.update(|window, cx| {
        // The update carried a time limit, so it left by itself.
        assert!(!toast_showing("send", cx));
        assert!(toast_showing("other", cx));
        dismiss_toast("other", window, cx);
        assert!(!toast_showing("other", cx));
        toast(Toast::new("Again").id("again").persistent(), window, cx);
        clear_toasts(window, cx);
        assert!(!toast_showing("again", cx));
    });
}

#[gpui::test]
fn palette_finds_keywords_and_skips_disabled(app: &mut TestAppContext) {
    let log = Log::<&'static str>::default();
    let l = log.clone();
    let cx = show(app, move || {
        CommandPalette::new("p").inline().commands(vec![
            Command::new("Publish")
                .disabled(true)
                .on_run(note(&l, "publish")),
            Command::new("Theme")
                .keywords(["dark"])
                .on_run(note(&l, "theme")),
            Command::new("Settings").on_run(note(&l, "settings")),
        ])
    });
    cx.simulate_click(point(px(120.0), px(40.0)), Modifiers::none());
    draw(cx);
    press(cx, "enter");
    press(cx, "down");
    press(cx, "enter");
    cx.simulate_input("dark");
    draw(cx);
    press(cx, "enter");
    assert_eq!(*log.borrow(), ["theme", "settings", "theme"]);
}

#[gpui::test]
fn controlled_popover_asks_before_it_changes(app: &mut TestAppContext) {
    let log = Log::<bool>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let l = l.clone();
        Popover::new("p")
            .open(false)
            .on_open_change(move |to, _, _| l.borrow_mut().push(*to))
            .trigger(Button::new("t").label("Details"))
    });
    press(cx, "tab");
    press(cx, "enter");
    cx.simulate_click(point(px(40.0), px(36.0)), Modifiers::none());
    assert_eq!(*log.borrow(), [true, true]);
}

#[gpui::test]
fn message_list_follows_only_from_the_bottom(app: &mut TestAppContext) {
    let count = Rc::new(RefCell::new(30_usize));
    let handle = ScrollHandle::new();
    let (c, h) = (count.clone(), handle.clone());
    let cx = show(app, move || {
        let mut list = MessageList::new("m").handle(&h).h(px(200.0));
        for i in 0..*c.borrow() {
            list = list.child(div().h(px(30.0)).flex_none().child(format!("{i}")));
        }
        list
    });
    let end = |handle: &ScrollHandle| handle.max_offset().y + handle.offset().y;
    assert!(end(&handle) < px(2.0), "starts at the newest");
    *count.borrow_mut() = 40;
    draw(cx);
    assert!(end(&handle) < px(2.0), "follows new messages");

    cx.simulate_event(gpui::ScrollEvent {
        position: point(px(100.0), px(100.0)),
        delta: gpui::ScrollDelta::Pixels(point(px(0.0), px(300.0))),
        ..Default::default()
    });
    draw(cx);
    let at = handle.offset().y;
    *count.borrow_mut() = 50;
    draw(cx);
    assert_eq!(handle.offset().y, at, "stays where the reader is");
    assert!(end(&handle) > px(100.0));
}

#[gpui::test]
fn split_panes_keep_to_their_ranges(app: &mut TestAppContext) {
    let log = Log::<Vec<f32>>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let l = l.clone();
        SplitPanes::new("s")
            .height(200.0)
            .pane(SplitPane::new(div()).size(0.25).range(0.2, 0.4))
            .pane(SplitPane::new(div()))
            .pane(SplitPane::new(div()).size(0.25))
            .on_change(move |shares, _, _| l.borrow_mut().push(shares.clone()))
    });
    // The first bar sits a quarter of the way across.
    let from = point(px(20.0 + 660.0 * 0.25 + 1.0), px(100.0));
    let to = point(px(690.0), px(100.0));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(from + point(px(8.0), px(0.0)), Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    let shares = log.borrow().last().cloned().expect("the bar was dragged");
    assert!((shares[0] - 0.4).abs() < 0.001, "{shares:?}");
    assert!((shares.iter().sum::<f32>() - 1.0).abs() < 0.001);
}

#[gpui::test]
fn carousel_turns_with_arrows(app: &mut TestAppContext) {
    let log = Log::<usize>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let l = l.clone();
        Carousel::new("c", 5, |_, _, _| div().into_any_element())
            .per_view(2)
            .on_change(move |to, _, _| l.borrow_mut().push(*to))
    });
    press(cx, "tab");
    press(cx, "right");
    press(cx, "end");
    press(cx, "right");
    assert_eq!(*log.borrow(), [1, 3, 0]);
}

#[gpui::test]
fn disabled_pagination_says_nothing(app: &mut TestAppContext) {
    let log = Log::<usize>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let l = l.clone();
        Pagination::new("p")
            .total(4)
            .page(2)
            .disabled(true)
            .on_change(move |p, _, _| l.borrow_mut().push(*p))
    });
    for x in (22..300).step_by(8) {
        cx.simulate_click(point(px(x as f32), px(36.0)), Modifiers::none());
    }
    press(cx, "tab");
    press(cx, "enter");
    assert!(log.borrow().is_empty());
}

#[gpui::test]
fn markdown_and_grid_draw(app: &mut TestAppContext) {
    let state: Rc<RefCell<Option<Entity<GridLayoutState>>>> = Rc::default();
    let s = state.clone();
    let cx = show(app, move || {
        let s = s.clone();
        div()
            .child(Markdown::new("m", "# Title\n\n```rust\nfn main() {}\n```").streaming(true))
            .child(Grid(s))
    });
    draw(cx);
    let state = state.borrow().clone().expect("the grid was built");
    cx.update(|_, cx| assert_eq!(state.read(cx).areas().len(), 2));
}

#[derive(IntoElement)]
struct Grid(Rc<RefCell<Option<Entity<GridLayoutState>>>>);

impl RenderOnce for Grid {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self
            .0
            .borrow_mut()
            .get_or_insert_with(|| {
                cx.new(|cx| {
                    GridLayoutState::new(cx).cols(4).default_areas([
                        GridArea::new("a").col_span(2).row_span(1),
                        GridArea::new("b").col(2).col_span(2).row_span(1),
                    ])
                })
            })
            .clone();
        dashboard_grid("grid", &state, cx)
            .item(GridItem::new("a").child(div().child("A")))
            .item(GridItem::new("b").child(div().child("B")))
    }
}
