//! Opens every demo in a headless window and clicks, drags and types all over it.
//! It catches crashes; what each control reports is checked in `glint/tests/events.rs`.

use std::panic::{AssertUnwindSafe, catch_unwind};

use gpui::{Modifiers, MouseButton, ScrollHandle, TestAppContext, VisualTestContext, point, px, size};

use super::*;

fn poke(name: &str) {
    let mut app = TestAppContext::single();
    app.update(|cx| {
        glint::init(cx);
        cx.set_reduce_motion(true);
    });
    let only = name.to_string();
    let (_, cx) = app.add_window_view(move |window, cx| {
        let view = cx.new(|cx| Gallery {
            page: 0,
            search: cx.new(|cx| InputState::new(window, cx)),
            scroll: ScrollHandle::new(),
            only: Some(only),
        });
        gpui_kit::base::Root::new(view, window, cx)
    });
    cx.simulate_resize(size(px(900.0), px(700.0)));
    cx.run_until_parked();

    let none = Modifiers::none();
    let grid = |step_x: usize, step_y: usize| {
        (30..600).step_by(step_y).flat_map(move |y| {
            (30..870)
                .step_by(step_x)
                .map(move |x| point(px(x as f32), px(y as f32)))
        })
    };
    for at in grid(42, 26) {
        cx.simulate_mouse_move(at, None, none);
        cx.simulate_click(at, none);
    }
    keys(cx);
    for from in grid(170, 90) {
        for (dx, dy) in [(140.0, 0.0), (-140.0, 60.0)] {
            let to = from + point(px(dx), px(dy));
            cx.simulate_mouse_down(from, MouseButton::Left, none);
            cx.simulate_mouse_move(
                from + point(px(dx / 2.0), px(dy / 2.0)),
                Some(MouseButton::Left),
                none,
            );
            cx.simulate_mouse_move(to, Some(MouseButton::Left), none);
            cx.simulate_mouse_up(to, MouseButton::Left, none);
        }
        cx.simulate_mouse_down(from, MouseButton::Right, none);
        cx.simulate_mouse_up(from, MouseButton::Right, none);
    }
    // A second pass reaches whatever the first one opened.
    for at in grid(96, 44) {
        cx.simulate_click(at, none);
        keys(cx);
    }
}

fn keys(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("tab enter space down down up right left enter a 1 backspace home end escape");
}

#[test]
fn every_demo_survives_clicks_drags_and_keys() {
    let only = std::env::var("SWEEP_ONLY").ok();
    let mut failed = Vec::new();
    for page in PAGES {
        for demo in (page.demos)() {
            if only.as_deref().is_some_and(|only| only != demo.name) {
                continue;
            }
            // The kit's own editor (gpui-component 1.0.0) never settles in a headless window
            // after enough typing, so it is checked by hand in a real one.
            if demo.name == "CodeEditor" {
                continue;
            }
            eprintln!("sweep {}/{}", page.title, demo.name);
            if catch_unwind(AssertUnwindSafe(|| poke(demo.name))).is_err() {
                failed.push(format!("{}/{}", page.title, demo.name));
            }
        }
    }
    assert!(failed.is_empty(), "crashed: {failed:#?}");
}
