//! Each control is put in a headless window, clicked or dragged, and asked what it reported.
//! The value goes back into the component, as an app would do it.

use std::{cell::RefCell, rc::Rc};

use glint::{
    components::{
        actions::{ToggleButton, ToggleGroup},
        button::Button,
        controls::{
            Checkbox, CheckboxGroup, Chip, RadioGroup, Rating, SegmentedControl, Slider, Stepper, Switch,
        },
        navigation::{Pagination, Tabs},
        overlays::{DropdownMenu, MenuItem},
        pickers::Select,
        workbench::{Attachment, Autocomplete, Questionnaire, StatusBar, StatusItem, Toolbar},
    },
    prelude::*,
};
use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px, size};

/// What the component reported, oldest first.
type Log<T> = Rc<RefCell<Vec<T>>>;

struct Host(Box<dyn Fn() -> AnyElement>);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(20.0)).child((self.0)())
    }
}

/// Keep the value the component reports, so the next frame shows it.
fn keep<T: Clone + 'static>(
    value: &Rc<RefCell<T>>,
    log: &Log<T>,
) -> impl Fn(&T, &mut Window, &mut App) + use<T> {
    let (value, log) = (value.clone(), log.clone());
    move |new: &T, window: &mut Window, _: &mut App| {
        *value.borrow_mut() = new.clone();
        log.borrow_mut().push(new.clone());
        window.refresh();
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
    cx.run_until_parked();
    cx
}

/// Click across the window until `done`; returns where that happened.
fn click_until(cx: &mut VisualTestContext, mut done: impl FnMut() -> bool) -> gpui::Point<gpui::Pixels> {
    for y in (22..360).step_by(6) {
        for x in (22..600).step_by(6) {
            let at = point(px(x as f32), px(y as f32));
            cx.simulate_click(at, Modifiers::none());
            if done() {
                return at;
            }
        }
    }
    panic!("no click did it");
}

/// A toggle reports on, then off again when clicked in the same place.
fn toggles<E: IntoElement>(
    app: &mut TestAppContext,
    build: impl Fn(bool, Rc<RefCell<bool>>, Log<bool>) -> E + 'static,
) {
    let (value, log) = (Rc::new(RefCell::new(false)), Log::<bool>::default());
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || build(*v.borrow(), v.clone(), l.clone()));
    let at = click_until(cx, || !log.borrow().is_empty());
    cx.simulate_click(at, Modifiers::none());
    assert_eq!(*log.borrow(), [true, false]);
}

/// A disabled control says nothing wherever it is clicked.
fn silent<E: IntoElement>(app: &mut TestAppContext, build: impl Fn(Log<()>) -> E + 'static) {
    let log = Log::<()>::default();
    let l = log.clone();
    let cx = show(app, move || build(l.clone()));
    for y in (22..120).step_by(6) {
        for x in (22..400).step_by(6) {
            cx.simulate_click(point(px(x as f32), px(y as f32)), Modifiers::none());
        }
    }
    assert!(log.borrow().is_empty());
}

/// Every option can be picked by clicking it.
fn picks_each<E: IntoElement>(
    app: &mut TestAppContext,
    count: usize,
    build: impl Fn(usize, Rc<RefCell<usize>>, Log<usize>) -> E + 'static,
) {
    let (value, log) = (Rc::new(RefCell::new(0)), Log::<usize>::default());
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || build(*v.borrow(), v.clone(), l.clone()));
    for wanted in (0..count).rev() {
        click_until(cx, || log.borrow().last() == Some(&wanted));
        assert_eq!(*value.borrow(), wanted);
    }
}

#[gpui::test]
fn switch(app: &mut TestAppContext) {
    toggles(app, |on, v, l| {
        Switch::new("s").checked(on).on_change(keep(&v, &l))
    });
}

#[gpui::test]
fn checkbox(app: &mut TestAppContext) {
    toggles(app, |on, v, l| {
        Checkbox::new("c")
            .label("Accept")
            .checked(on)
            .on_change(keep(&v, &l))
    });
}

#[gpui::test]
fn toggle_button(app: &mut TestAppContext) {
    toggles(app, |on, v, l| {
        ToggleButton::new("t")
            .label("Bold")
            .pressed(on)
            .on_change(keep(&v, &l))
    });
}

#[gpui::test]
fn chip(app: &mut TestAppContext) {
    toggles(app, |on, v, l| {
        Chip::new("c", "Rust").selected(on).on_change(keep(&v, &l))
    });
}

#[gpui::test]
fn disabled_switch(app: &mut TestAppContext) {
    silent(app, |log| {
        Switch::new("s")
            .disabled(true)
            .on_change(move |_, _, _| log.borrow_mut().push(()))
    });
}

#[gpui::test]
fn disabled_checkbox(app: &mut TestAppContext) {
    silent(app, |log| {
        Checkbox::new("c")
            .label("Accept")
            .disabled(true)
            .on_change(move |_, _, _| log.borrow_mut().push(()))
    });
}

#[gpui::test]
fn disabled_button(app: &mut TestAppContext) {
    silent(app, |log| {
        Button::new("b")
            .label("Save")
            .disabled(true)
            .on_click(move |_, _, _| log.borrow_mut().push(()))
    });
}

#[gpui::test]
fn loading_button(app: &mut TestAppContext) {
    silent(app, |log| {
        Button::new("b")
            .label("Save")
            .loading(true)
            .on_click(move |_, _, _| log.borrow_mut().push(()))
    });
}

#[gpui::test]
fn button(app: &mut TestAppContext) {
    let log = Log::<()>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let l = l.clone();
        Button::new("b")
            .label("Save")
            .on_click(move |_, _, _| l.borrow_mut().push(()))
    });
    let at = click_until(cx, || !log.borrow().is_empty());
    cx.simulate_click(at, Modifiers::none());
    assert_eq!(log.borrow().len(), 2);
}

#[gpui::test]
fn radio_group(app: &mut TestAppContext) {
    picks_each(app, 3, |ix, v, l| {
        RadioGroup::new("r")
            .option("One")
            .option("Two")
            .option("Three")
            .selected(ix)
            .on_change(keep(&v, &l))
    });
}

#[gpui::test]
fn segmented_control(app: &mut TestAppContext) {
    picks_each(app, 3, |ix, v, l| {
        SegmentedControl::new("s")
            .item("Day")
            .item("Week")
            .item("Month")
            .selected(ix)
            .on_change(keep(&v, &l))
    });
}

#[gpui::test]
fn tabs(app: &mut TestAppContext) {
    picks_each(app, 3, |ix, v, l| {
        Tabs::new("t")
            .tab("One")
            .tab("Two")
            .tab("Three")
            .selected(ix)
            .on_change(keep(&v, &l))
    });
}

#[gpui::test]
fn pagination(app: &mut TestAppContext) {
    let (value, log) = (Rc::new(RefCell::new(1_usize)), Log::<usize>::default());
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || {
        Pagination::new("p")
            .total(4)
            .page(*v.borrow())
            .on_change(keep(&v, &l))
    });
    for wanted in [4, 3, 2, 1] {
        click_until(cx, || *value.borrow() == wanted);
    }
}

#[gpui::test]
fn select_opens_and_chooses(app: &mut TestAppContext) {
    let (value, log) = (Rc::new(RefCell::new(0_usize)), Log::<usize>::default());
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || {
        Select::new("s", ["One", "Two", "Three"])
            .selected(Some(*v.borrow()))
            .on_change(keep(&v, &l))
    });
    for wanted in [2, 1, 0] {
        // Open the list from the trigger, then try one height below it after another.
        let chosen = (60..300).step_by(6).any(|y| {
            cx.simulate_keystrokes("escape");
            cx.simulate_click(point(px(60.0), px(38.0)), Modifiers::none());
            cx.simulate_click(point(px(60.0), px(y as f32)), Modifiers::none());
            *value.borrow() == wanted
        });
        assert!(chosen, "option {wanted} could not be clicked");
    }
}

#[gpui::test]
fn checkbox_group(app: &mut TestAppContext) {
    let (value, log) = (Rc::new(RefCell::new(Vec::new())), Log::<Vec<usize>>::default());
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || {
        CheckboxGroup::new("g")
            .option("One")
            .option("Two")
            .selected(v.borrow().clone())
            .on_change(keep(&v, &l))
    });
    let first = click_until(cx, || *value.borrow() == [0]);
    click_until(cx, || value.borrow().len() == 2);
    cx.simulate_click(first, Modifiers::none());
    assert_eq!(*value.borrow(), [1]);
}

#[gpui::test]
fn toggle_group(app: &mut TestAppContext) {
    let (value, log) = (Rc::new(RefCell::new(Vec::new())), Log::<Vec<usize>>::default());
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || {
        ToggleGroup::new("g")
            .multiple()
            .item("Bold")
            .item("Italic")
            .selected(v.borrow().clone())
            .on_change(keep(&v, &l))
    });
    click_until(cx, || *value.borrow() == [0]);
    click_until(cx, || value.borrow().len() == 2);
}

#[gpui::test]
fn rating(app: &mut TestAppContext) {
    let (value, log) = (Rc::new(RefCell::new(0.0_f32)), Log::<f32>::default());
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || {
        Rating::new("r").value(*v.borrow()).on_change(keep(&v, &l))
    });
    click_until(cx, || *value.borrow() == 5.0);
    click_until(cx, || *value.borrow() == 1.0);
}

#[gpui::test]
fn stepper_stays_in_range(app: &mut TestAppContext) {
    let (value, log) = (Rc::new(RefCell::new(0_i64)), Log::<i64>::default());
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || {
        Stepper::new("s")
            .range(0, 2)
            .value(*v.borrow())
            .on_change(keep(&v, &l))
    });
    let plus = click_until(cx, || *value.borrow() == 1);
    for _ in 0..5 {
        cx.simulate_click(plus, Modifiers::none());
    }
    assert_eq!(*value.borrow(), 2);
}

#[gpui::test]
fn slider_drags_to_both_ends(app: &mut TestAppContext) {
    let (value, log) = (Rc::new(RefCell::new(50.0_f32)), Log::<f32>::default());
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || {
        Slider::new("s")
            .range(0.0, 100.0)
            .width(200.0)
            .value(*v.borrow())
            .on_change(keep(&v, &l))
    });
    let from = click_until(cx, || !log.borrow().is_empty());
    for (x, end) in [(690.0, 100.0), (0.0, 0.0)] {
        let to = point(px(x), from.y);
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(
            from + point(px(8.0), px(0.0)),
            Some(MouseButton::Left),
            Modifiers::none(),
        );
        cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        assert_eq!(*value.borrow(), end);
    }
}

#[gpui::test]
fn toolbar_reports_which_tool(app: &mut TestAppContext) {
    let log = Log::<usize>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let l = l.clone();
        Toolbar::new("t")
            .tool("star", "Star")
            .divider()
            .tool("copy", "Copy")
            .on_action(move |ix, _, _| l.borrow_mut().push(*ix))
    });
    for wanted in [1, 0] {
        click_until(cx, || log.borrow().last() == Some(&wanted));
    }
}

#[gpui::test]
fn status_bar_item_and_attachment_remove(app: &mut TestAppContext) {
    let (status, removed) = (Log::<()>::default(), Log::<()>::default());
    let (s, r) = (status.clone(), removed.clone());
    let cx = show(app, move || {
        let (s, r) = (s.clone(), r.clone());
        div()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(StatusBar::new("s").left(StatusItem::new("main").on_click(move |_, _| s.borrow_mut().push(()))))
            .child(Attachment::new("a", "brief.pdf").on_remove(move |_, _| r.borrow_mut().push(())))
    });
    click_until(cx, || !status.borrow().is_empty());
    click_until(cx, || !removed.borrow().is_empty());
}

#[gpui::test]
fn questionnaire_finishes_with_every_answer(app: &mut TestAppContext) {
    let log = Log::<Vec<SharedString>>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let l = l.clone();
        Questionnaire::new("q")
            .question("One?", ["Yes"])
            .question("Two?", ["No"])
            .on_finish(move |all, _, _| l.borrow_mut().push(all.clone()))
    });
    // Each sweep presses the choice, then Next, then the same again.
    for _ in 0..4 {
        for y in (22..300).step_by(6) {
            for x in (22..680).step_by(12) {
                if log.borrow().is_empty() {
                    cx.simulate_click(point(px(x as f32), px(y as f32)), Modifiers::none());
                }
            }
        }
    }
    assert_eq!(log.borrow().first().map(Vec::len), Some(2));
}

#[gpui::test]
fn autocomplete_takes_the_highlighted_suggestion(app: &mut TestAppContext) {
    let log = Log::<SharedString>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let l = l.clone();
        Autocomplete::new("a")
            .options(["Apple", "Apricot", "Banana"])
            .on_change(move |v, _, _| l.borrow_mut().push(v.clone()))
    });
    cx.simulate_click(point(px(120.0), px(38.0)), Modifiers::none());
    cx.simulate_input("ap");
    cx.run_until_parked();
    cx.simulate_keystrokes("down enter");
    assert_eq!(log.borrow().last().map(|v| v.to_string()), Some("Apricot".to_string()));
}

#[gpui::test]
fn menu_link_and_custom_rows_open(app: &mut TestAppContext) {
    let log = Log::<()>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let l = l.clone();
        DropdownMenu::new("m")
            .trigger(Button::new("open").label("Open"))
            .items(vec![
                MenuItem::new("Docs").link("https://example.com"),
                MenuItem::new("Own")
                    .content(|_, _| div().child("Drawn by the app").into_any_element())
                    .on_select(move |_, _| l.borrow_mut().push(())),
            ])
    });
    let chosen = (60..160).step_by(6).any(|y| {
        cx.simulate_keystrokes("escape");
        cx.simulate_click(point(px(40.0), px(36.0)), Modifiers::none());
        cx.simulate_click(point(px(60.0), px(y as f32)), Modifiers::none());
        !log.borrow().is_empty()
    });
    assert!(chosen, "the custom row could not be clicked");
}
