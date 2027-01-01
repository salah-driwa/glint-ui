//! Theme presets, sidebar modes, the widget board and the small gap fixes.

use std::{cell::Cell, cell::RefCell, rc::Rc};

use glint::{
    components::{
        appearance::{self, AppearancePanel, LayoutMode, Widget, WidgetBoard},
        charts::{BarChart, BarFill, Series, TickGauge},
        controls::Chip,
        data::Stat,
        inputs::SearchField,
        layout::CardVariant,
        navigation::{NavItem, Side, Sidebar, SidebarMode, Tabs, TabsVariant},
    },
    prelude::*,
    theme::{self, Accent, Density, Preset, Shadows},
};
use gpui::{TestAppContext, VisualTestContext, px, size};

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
    cx.simulate_resize(size(px(900.0), px(600.0)));
    draw(cx);
    cx
}

fn draw(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
    }
    cx.run_until_parked();
}

#[gpui::test]
fn presets_change_colours_radius_and_mode(app: &mut TestAppContext) {
    app.update(|cx| {
        glint::init(cx);
        let classic_bg = cx.theme().bg;
        theme::set_preset(Preset::LightMono, cx);
        assert!(!cx.theme().is_dark());
        assert_ne!(cx.theme().bg, classic_bg);
        let mono_radius = cx.theme().radius;
        theme::set_preset(Preset::SoftGradient, cx);
        assert_ne!(cx.theme().accent, cx.theme().accent_to, "the gradient has two ends");
        assert_ne!(cx.theme().radius, mono_radius);
        theme::set_preset(Preset::Dark, cx);
        assert!(cx.theme().is_dark());

        theme::set_radius(4.0, cx);
        assert_eq!(cx.theme().radius, 4.0);
        theme::set_density(Density::Compact, cx);
        assert!(cx.theme().space(16.0) < 16.0);
        theme::set_shadows(Shadows::None, cx);
        assert!(cx.theme().shadow_md().is_empty());
        // The look survives an accent change; a mode change leaves the preset.
        theme::set_accent(Accent::Rose, cx);
        assert_eq!(cx.theme().radius, 4.0);
        theme::set_mode(Mode::Light, cx);
        assert!(!cx.theme().is_dark());
        assert!(theme::look(cx).preset.is_none());
    });
}

#[gpui::test]
fn series_colours_are_not_close_to_the_accent(app: &mut TestAppContext) {
    app.update(|cx| {
        glint::init(cx);
        theme::set_accent(Accent::Emerald, cx);
        let t = cx.theme().clone();
        assert_eq!(t.series(0), t.accent);
        for i in 1..11 {
            let d = (t.series(i).h - t.accent.h).abs();
            assert!(d.min(1.0 - d) >= 0.05 || t.series(i).s < 0.2, "series {i} is green like the accent");
        }
        let all: Vec<_> = (0..11).map(|i| t.series(i)).collect();
        for a in 0..all.len() {
            for b in a + 1..all.len() {
                assert_ne!(all[a], all[b], "{a} and {b} repeat");
            }
        }
    });
}

#[gpui::test]
fn every_sidebar_mode_and_side_draws(app: &mut TestAppContext) {
    let mode = Rc::new(Cell::new(SidebarMode::Expanded));
    let m = mode.clone();
    let cx = show(app, move || {
        div().h(px(400.0)).child(
            Sidebar::new("s")
                .item(NavItem::new("house", "Home"))
                .item(NavItem::new("inbox", "Inbox"))
                .mode(m.get())
                .side(Side::Right),
        )
    });
    for next in SidebarMode::ALL {
        mode.set(next);
        draw(cx);
    }
}

#[gpui::test]
fn the_board_draws_every_widget_in_each_layout(app: &mut TestAppContext) {
    let built = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let editing = Rc::new(Cell::new(false));
    let (b, e) = (built.clone(), editing.clone());
    let cx = show(app, move || {
        let mut board = WidgetBoard::new("board").editing(e.get());
        for (key, span) in [("a", 2), ("b", 1), ("c", 1), ("d", 3)] {
            let b = b.clone();
            board = board.widget(
                Widget::new(key, key, move |_, _| {
                    b.borrow_mut().push(key);
                    div().child(key).into_any_element()
                })
                .span(span),
            );
        }
        board
    });
    for layout in LayoutMode::ALL {
        built.borrow_mut().clear();
        cx.update(|_, cx| appearance::set_layout(layout, cx));
        draw(cx);
        for key in ["a", "b", "c", "d"] {
            assert!(built.borrow().contains(&key), "{key} missing in {layout:?}");
        }
    }
    editing.set(true);
    draw(cx);
    assert_eq!(cx.update(|_, cx| appearance::arrangement(cx).layout), LayoutMode::Stack);
}

#[gpui::test]
fn the_search_box_clears_when_its_token_changes(app: &mut TestAppContext) {
    let token = Rc::new(Cell::new(0_u64));
    let heard = Rc::new(RefCell::new(Vec::<String>::new()));
    let (t, h) = (token.clone(), heard.clone());
    let cx = show(app, move || {
        let h = h.clone();
        SearchField::new("q")
            .clear_when(t.get())
            .on_change(move |text, _, _| h.borrow_mut().push(text.to_string()))
    });
    assert!(heard.borrow().is_empty(), "nothing happens on the first draw");
    token.set(1);
    draw(cx);
    assert_eq!(*heard.borrow(), [""], "cleared once");
    draw(cx);
    assert_eq!(heard.borrow().len(), 1, "and not again");
}

#[gpui::test]
fn new_pieces_draw(app: &mut TestAppContext) {
    let cx = show(app, || {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(AppearancePanel::new("panel"))
            .child(
                Stat::new("stat", "Sales")
                    .fill()
                    .variant(CardVariant::Gradient)
                    .number(10.0, |v| v.to_string())
                    .caption("vs last month")
                    .chart(div().size(px(20.0))),
            )
            .child(TickGauge::new("tick").value(70.0).label("of 100"))
            .child(
                BarChart::new("bars")
                    .labels(["a", "b", "c"])
                    .series(Series::new("s", vec![1.0, 2.0, 3.0]))
                    .fill(BarFill::HatchedFocus)
                    .average_line("avg")
                    .replay_on("x")
                    .fade_in(),
            )
            .child(Tabs::new("nav").variant(TabsVariant::Solid).tab("One").tab("Two"))
            .child(Chip::new("chip", "Week").check(false).selected(true))
    });
    draw(cx);
}

#[gpui::test]
fn every_side_nav_design_draws_with_each_effect(app: &mut TestAppContext) {
    use glint::components::sidenav::{NavHover, NavIndicator, SideNav, SideNavStyle};
    let at = Rc::new(Cell::new((0usize, 0usize, 0usize)));
    let a = at.clone();
    let cx = show(app, move || {
        let (s, h, i) = a.get();
        let hovers = [NavHover::Fill, NavHover::Slide, NavHover::Scale, NavHover::Glow];
        let marks = [NavIndicator::Pill, NavIndicator::Solid, NavIndicator::Bar, NavIndicator::Dot];
        div().relative().h(px(400.0)).child(
            SideNav::new("nav", SideNavStyle::ALL[s])
                .item(NavItem::new("house", "Home").child(NavItem::new("inbox", "Sub")))
                .item(NavItem::new("inbox", "Inbox").badge("2"))
                .selected(1)
                .open(true)
                .hover(hovers[h % 4])
                .indicator(marks[i % 4]),
        )
    });
    for s in 0..SideNavStyle::ALL.len() {
        for k in 0..4 {
            at.set((s, k, k));
            draw(cx);
        }
    }
}

#[gpui::test]
fn the_preview_state_changes_what_a_screen_shows(app: &mut TestAppContext) {
    use glint::components::loading::{Preview, preview, screen, set_preview};
    app.update(|cx| {
        glint::init(cx);
        assert_eq!(preview(cx), Preview::Normal);
        let shown = |cx: &App| {
            let mut which = "";
            let _ = screen(cx, || { which = "normal"; div().into_any_element() }, || div().into_any_element());
            which
        };
        assert_eq!(shown(cx), "normal");
        set_preview(Preview::Loading, cx);
        assert_eq!(shown(cx), "");
        set_preview(Preview::Normal, cx);
    });
}
