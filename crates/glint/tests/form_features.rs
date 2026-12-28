//! Controlled values, disabled states, the keyboard and the other form features.
//! Same headless window as `events.rs`; nothing here types into the code editor.

use std::{cell::RefCell, rc::Rc};

use glint::{
    components::{
        controls::{Checkbox, CheckboxGroup, RadioGroup, Rating, Slider, Switch},
        datetime::{Calendar, Date, DatePicker, Time, TimeField},
        inputs::{InputGroup, NumberField, PinInput},
        pickers::{Combobox, MultiSelect, Select, SelectOption},
        workbench::{CodeEditor, SettingRow, Settings},
    },
    input::EditorState,
    prelude::*,
};
use gpui::{KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, point, px, size};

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
    cx.run_until_parked();
    cx
}

/// A callback that records what it is given.
fn record<T: Clone + 'static>(log: &Log<T>) -> impl Fn(&T, &mut Window, &mut App) + use<T> {
    let log = log.clone();
    move |value: &T, window: &mut Window, _: &mut App| {
        log.borrow_mut().push(value.clone());
        window.refresh();
    }
}

fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

/// Move the keyboard to the next control.
fn tab(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.focus_next(cx));
    redraw(cx);
}

/// Press and release, which is what makes a focused control click.
fn press(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    redraw(cx);
}

fn click_everywhere(cx: &mut VisualTestContext) {
    for y in (22..200).step_by(7) {
        for x in (22..400).step_by(7) {
            cx.simulate_click(point(px(x as f32), px(y as f32)), Modifiers::none());
        }
    }
}

fn click_until(cx: &mut VisualTestContext, mut done: impl FnMut() -> bool) {
    for y in (22..400).step_by(6) {
        for x in (22..600).step_by(6) {
            cx.simulate_click(point(px(x as f32), px(y as f32)), Modifiers::none());
            if done() {
                return;
            }
        }
    }
    panic!("no click did it");
}

#[gpui::test]
fn space_and_enter_work_checkbox_and_switch(app: &mut TestAppContext) {
    let log = Log::<bool>::default();
    let l = log.clone();
    let cx = show(app, move || {
        div()
            .flex()
            .flex_col()
            .child(Checkbox::new("c").label("Accept").on_change(record(&l)))
            .child(Switch::new("s").label("Wifi").on_change(record(&l)))
    });
    tab(cx);
    press(cx, "space");
    tab(cx);
    press(cx, "enter");
    assert_eq!(*log.borrow(), [true, true]);
}

#[gpui::test]
fn arrows_move_a_radio_group_over_disabled_options(app: &mut TestAppContext) {
    let (value, log) = (Rc::new(RefCell::new(0)), Log::<usize>::default());
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || {
        let (v2, l2) = (v.clone(), l.clone());
        RadioGroup::new("r")
            .option("One")
            .disabled_option("Two")
            .option("Three")
            .selected(*v.borrow())
            .on_change(move |ix, window, _| {
                *v2.borrow_mut() = *ix;
                l2.borrow_mut().push(*ix);
                window.refresh();
            })
    });
    tab(cx);
    press(cx, "down");
    press(cx, "down");
    press(cx, "up");
    assert_eq!(*log.borrow(), [2, 0, 2]);
}

#[gpui::test]
fn slider_keys_change_and_release(app: &mut TestAppContext) {
    let (changed, released) = (Log::<f32>::default(), Log::<f32>::default());
    let (c, r) = (changed.clone(), released.clone());
    let cx = show(app, move || {
        Slider::new("s")
            .value(50.0)
            .step(5.0)
            .on_change(record(&c))
            .on_release(record(&r))
    });
    tab(cx);
    press(cx, "right");
    press(cx, "home");
    assert_eq!(*changed.borrow(), [55.0, 0.0]);
    assert_eq!(*released.borrow(), [55.0, 0.0]);
}

#[gpui::test]
fn a_vertical_slider_reads_the_height(app: &mut TestAppContext) {
    let (changed, released) = (Log::<f32>::default(), Log::<f32>::default());
    let (c, r) = (changed.clone(), released.clone());
    let cx = show(app, move || {
        Slider::new("s")
            .vertical()
            .width(200.0)
            .on_change(record(&c))
            .on_release(record(&r))
    });
    // Just below the top of the track, then near its foot.
    cx.simulate_click(point(px(32.0), px(34.0)), Modifiers::none());
    cx.simulate_click(point(px(32.0), px(205.0)), Modifiers::none());
    let changed = changed.borrow();
    assert!(changed[0] > 90.0 && changed[1] < 10.0, "{changed:?}");
    assert_eq!(*released.borrow(), *changed);
}

#[gpui::test]
fn a_logarithmic_slider_multiplies(app: &mut TestAppContext) {
    let log = Log::<f32>::default();
    let l = log.clone();
    let cx = show(app, move || {
        Slider::new("s")
            .range(1.0, 10_000.0)
            .logarithmic()
            .width(224.0)
            .on_change(record(&l))
    });
    // The middle of a track from 32 to 232.
    cx.simulate_click(point(px(132.0), px(32.0)), Modifiers::none());
    let value = log.borrow()[0];
    assert!((80.0..125.0).contains(&value), "{value}");
}

#[gpui::test]
fn rating_takes_arrows(app: &mut TestAppContext) {
    let log = Log::<f32>::default();
    let l = log.clone();
    let cx = show(app, move || Rating::new("r").value(3.0).on_change(record(&l)));
    tab(cx);
    press(cx, "right");
    press(cx, "left");
    press(cx, "end");
    assert_eq!(*log.borrow(), [4.0, 2.0, 5.0]);
}

#[gpui::test]
fn disabled_controls_say_nothing(app: &mut TestAppContext) {
    let log = Log::<()>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let (a, b, c, d, e, f) = (l.clone(), l.clone(), l.clone(), l.clone(), l.clone(), l.clone());
        div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .w(px(300.0))
            .child(
                RadioGroup::new("r")
                    .option("One")
                    .disabled(true)
                    .on_change(move |_, _, _| a.borrow_mut().push(())),
            )
            .child(
                CheckboxGroup::new("g")
                    .option("One")
                    .select_all("All")
                    .disabled(true)
                    .on_change(move |_, _, _| b.borrow_mut().push(())),
            )
            .child(
                NumberField::new("n")
                    .disabled(true)
                    .on_change(move |_, _, _| c.borrow_mut().push(())),
            )
            .child(
                Select::new("s", ["One", "Two"])
                    .selected(Some(0))
                    .clearable()
                    .disabled(true)
                    .on_clear(move |_, _| d.borrow_mut().push(())),
            )
            .child(
                MultiSelect::new("m", ["One", "Two"])
                    .selected([0])
                    .clearable()
                    .disabled(true)
                    .on_change(move |_, _, _| e.borrow_mut().push(())),
            )
            .child(
                InputGroup::new("i")
                    .default_value("x")
                    .disabled(true)
                    .action("Go", move |_, _, _| f.borrow_mut().push(())),
            )
    });
    click_everywhere(cx);
    for _ in 0..4 {
        tab(cx);
        press(cx, "space");
        press(cx, "down");
    }
    assert!(log.borrow().is_empty());
}

#[gpui::test]
fn the_app_sets_a_field_value(app: &mut TestAppContext) {
    let value = Rc::new(RefCell::new("first"));
    let log = Log::<SharedString>::default();
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || {
        let l = l.clone();
        div().w(px(300.0)).child(
            InputGroup::new("i")
                .value(*v.borrow())
                .action("Go", record(&l)),
        )
    });
    click_until(cx, || !log.borrow().is_empty());
    *value.borrow_mut() = "second";
    redraw(cx);
    let before = log.borrow().len();
    click_until(cx, || log.borrow().len() > before);
    assert_eq!(log.borrow().first().unwrap(), "first");
    assert_eq!(log.borrow().last().unwrap(), "second");
}

#[gpui::test]
fn a_grouped_number_steps_and_reports(app: &mut TestAppContext) {
    let log = Log::<f64>::default();
    let l = log.clone();
    let cx = show(app, move || {
        div().w(px(200.0)).child(
            NumberField::new("n")
                .separator(',')
                .default_value(999.0)
                .on_change(record(&l)),
        )
    });
    // The plus button, at the right end of a 200 wide field.
    let plus = point(px(202.0), px(38.0));
    cx.simulate_click(plus, Modifiers::none());
    // The second step reads the grouped text "1,000" back.
    cx.simulate_click(plus, Modifiers::none());
    assert_eq!(*log.borrow(), [1000.0, 1001.0]);
}

#[gpui::test]
fn a_pin_takes_the_app_value_and_more_keys(app: &mut TestAppContext) {
    let value = Rc::new(RefCell::new("12"));
    let log = Log::<SharedString>::default();
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || {
        PinInput::new("p")
            .length(4)
            .group(2)
            .value(*v.borrow())
            .on_change(record(&l))
    });
    tab(cx);
    cx.simulate_keystrokes("3");
    *value.borrow_mut() = "9";
    redraw(cx);
    cx.simulate_keystrokes("8");
    assert_eq!(*log.borrow(), ["123", "98"]);
}

#[gpui::test]
fn a_select_searches_and_enter_picks(app: &mut TestAppContext) {
    let log = Log::<usize>::default();
    let l = log.clone();
    let cx = show(app, move || {
        Select::new(
            "s",
            [
                SelectOption::new("Apple").group("Fruit"),
                SelectOption::new("Cherry").group("Fruit"),
                SelectOption::new("Carrot").group("Vegetable"),
            ],
        )
        .searchable()
        .on_change(record(&l))
    });
    tab(cx);
    press(cx, "enter");
    cx.simulate_input("car");
    redraw(cx);
    press(cx, "enter");
    assert_eq!(*log.borrow(), [2]);
}

#[gpui::test]
fn combobox_footer_gets_the_typed_text(app: &mut TestAppContext) {
    let log = Log::<SharedString>::default();
    let l = log.clone();
    let cx = show(app, move || {
        Combobox::new("c", ["One"]).footer("Create", record(&l))
    });
    cx.simulate_click(point(px(60.0), px(38.0)), Modifiers::none());
    redraw(cx);
    cx.simulate_input("new");
    redraw(cx);
    // Down the panel only: a click beside it would close it.
    for y in (66..220).step_by(6) {
        if log.borrow().is_empty() {
            cx.simulate_click(point(px(60.0), px(y as f32)), Modifiers::none());
        }
    }
    assert_eq!(*log.borrow(), ["new"]);
}

#[gpui::test]
fn calendar_arrows_and_enter_skip_blocked_days(app: &mut TestAppContext) {
    let log = Log::<Date>::default();
    let l = log.clone();
    let cx = show(app, move || {
        Calendar::new("c")
            .today(Date::new(2026, 3, 10))
            .disabled_date(|d| d.day == 11)
            .on_select(record(&l))
    });
    tab(cx);
    // 11 is blocked, 18 is a week later, then a month on.
    for key in ["right", "enter", "down", "enter", "pagedown", "enter"] {
        press(cx, key);
    }
    assert_eq!(*log.borrow(), [Date::new(2026, 3, 18), Date::new(2026, 4, 18)]);
}

#[gpui::test]
fn a_date_picker_clears(app: &mut TestAppContext) {
    let log = Log::<()>::default();
    let l = log.clone();
    let cx = show(app, move || {
        let l = l.clone();
        DatePicker::new("d")
            .value(Some(Date::new(2026, 3, 10)))
            .on_clear(move |_, _| l.borrow_mut().push(()))
    });
    click_until(cx, || !log.borrow().is_empty());
}

#[gpui::test]
fn a_time_field_types_in_twelve_hours(app: &mut TestAppContext) {
    let value = Rc::new(RefCell::new(Time::new(9, 0)));
    let log = Log::<Time>::default();
    let (v, l) = (value.clone(), log.clone());
    let cx = show(app, move || {
        let (v2, l) = (v.clone(), l.clone());
        TimeField::new("t", *v.borrow())
            .hour12()
            .on_change(move |t, window, _| {
                *v2.borrow_mut() = *t;
                l.borrow_mut().push(*t);
                window.refresh();
            })
    });
    tab(cx);
    for key in ["3", "4", "5", "p"] {
        press(cx, key);
    }
    assert_eq!(*value.borrow(), Time::new(15, 45));
}

#[test]
fn dates_follow_a_pattern() {
    let date = Date::new(2026, 3, 4);
    assert_eq!(date.format_as("dd/MM/yyyy"), "04/03/2026");
    assert_eq!(date.format_as("d MMM yy"), "4 Mar 26");
    assert_eq!(date.format_as("MMMM d, yyyy"), "March 4, 2026");
}

#[gpui::test]
fn the_app_sets_and_reads_the_editor(app: &mut TestAppContext) {
    let state: Rc<RefCell<Option<Entity<EditorState>>>> = Rc::default();
    let value = Rc::new(RefCell::new("one"));
    let log = Log::<SharedString>::default();
    let (s, v, l) = (state.clone(), value.clone(), log.clone());
    app.update(|cx| {
        glint::init(cx);
        cx.set_reduce_motion(true);
    });
    let (_, cx) = app.add_window_view(move |window, cx| {
        let editor = cx.new(|cx| EditorState::new(window, cx));
        *s.borrow_mut() = Some(editor.clone());
        let host = cx.new(|_| {
            Host(Box::new(move || {
                CodeEditor::new("e")
                    .state(&editor)
                    .value(*v.borrow())
                    .line_numbers(false)
                    .soft_wrap(false)
                    .on_change(record(&l))
                    .into_any_element()
            }))
        });
        gpui_kit::base::Root::new(host, window, cx)
    });
    cx.run_until_parked();
    let editor = state.borrow().clone().unwrap();
    assert_eq!(cx.update(|_, cx| editor.read(cx).value()), "one");
    *value.borrow_mut() = "two";
    redraw(cx);
    assert_eq!(cx.update(|_, cx| editor.read(cx).value()), "two");
    // Setting the text from the app is not an edit.
    assert!(log.borrow().is_empty());
    cx.update(|window, cx| editor.update(cx, |s, cx| s.replace_all("three", window, cx)));
    cx.run_until_parked();
    assert_eq!(*log.borrow(), ["three"]);
}

#[gpui::test]
fn settings_rows_reset_and_disable(app: &mut TestAppContext) {
    let (switched, reset, pages) = (Log::<bool>::default(), Log::<()>::default(), Log::<usize>::default());
    let (s, r, p) = (switched.clone(), reset.clone(), pages.clone());
    let cx = show(app, move || {
        let r = r.clone();
        let settings = Settings::new("s")
            .selected(0)
            .on_select(record(&p))
            .page(
                "General",
                "settings",
                [
                    SettingRow::new("Off limits", Switch::new("a").on_change(record(&s))).disabled(true),
                    SettingRow::new("Name", div()).on_reset(true, move |_, _| r.borrow_mut().push(())),
                ],
            )
            .page("Other", "user", []);
        div().w(px(500.0)).child(settings)
    });
    click_until(cx, || !reset.borrow().is_empty());
    click_until(cx, || pages.borrow().contains(&1));
    click_everywhere(cx);
    assert!(switched.borrow().is_empty());
}
