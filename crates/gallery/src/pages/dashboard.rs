use glint::{
    components::{
        appearance::{AppearancePanel, LayoutMode, Widget, WidgetBoard, set_layout},
        button::{Button, ButtonVariant, Size},
        charts::*,
        controls::{Chip, SegmentedControl, Switch},
        data::Stat,
        feedback::RingProgress,
        inputs::SearchField,
        layout::{Card, CardHover, CardVariant},
        list::{List, ListRow},
        navigation::{NavItem, Side, Sidebar, SidebarMode, Tabs, TabsVariant},
        shell::{PageTransition, Shell, page},
        sidenav::{NavHover, NavIndicator, SideNav, SideNavStyle},
    },
    prelude::*,
    state::{keyed, update},
};

use gpui::Div;

use crate::demo::{Demo, column, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("StatCards", "Flexible width, mini chart, caption, dark and gradient", stat_cards),
        demo("TickGauge", "A dial of tick marks with a knob", tick_gauge),
        demo("BarFills", "Hatched, gradient and focus bars; average line; tooltip", bar_fills),
        demo("PillNav", "A rounded top bar with a gliding dark pill", pill_nav),
        demo("SidebarModes", "Expanded, rail, floating or hidden; either side", sidebar_modes),
        demo("SideNav", "Six sidebar designs, with their own hover and marker", side_nav),
        demo("ShellFit", "A Shell with a Dock and long text, at a narrow and a wide window", shell_fit),
        demo("ShellModes", "A Shell with every classic sidebar mode, on each side", |w, c| shell_modes(w, c, false)),
        demo("ShellDesigns", "A Shell with every side menu design, beside the appearance panel", |w, c| shell_modes(w, c, true)),
        demo("SideNavs", "Every design side by side, open and narrow, with groups and avatars", side_navs),
        demo("ShellFeatures", "Preview control, page transitions, plug-in menus", shell_features),
        demo("CardHover", "Lift, glow or border under the pointer", card_hover),
        demo("ThemePresets", "Light mono, soft gradient, dark; radius, density, shadows", presets),
        demo("WidgetBoard", "Rearrange, hide and switch the layout", widget_board),
        demo("ChipsPlain", "Chips that only change colour", chips),
        demo("SearchControl", "Clear and focus the box from outside", search_control),
        demo("UnevenList", "Rows of their own height", uneven_list),
    ]
}

fn counter(key: &'static str, window: &mut Window, cx: &mut App) -> (u64, impl Fn(&mut App) + 'static + use<>) {
    let state = keyed(key, window, cx, || 0u64);
    let value = *state.read(cx);
    (value, move |cx: &mut App| update(&state, cx, |s| *s += 1))
}

fn stat_cards(_: &mut Window, _: &mut App) -> AnyElement {
    let week = vec![4.0, 7.0, 5.0, 9.0, 8.0, 12.0, 11.0];
    let bars = |id: &'static str| {
        BarChart::new(id)
            .height(44.0)
            .axis(false)
            .grid(false)
            .legend(false)
            .tooltip(false)
            .fill(BarFill::Hatched)
            .series(Series::new("Units", vec![3.0, 5.0, 4.0, 7.0, 6.0, 9.0, 8.0]))
    };
    div()
        .flex()
        .w_full()
        .gap_3()
        .child(
            Stat::new("sc-1", "Active sales")
                .fill()
                .variant(CardVariant::Inverted)
                .number(48320.0, |v| format!("${:.0}", v))
                .delta(14.2)
                .caption("vs last month")
                .index(0, 4)
                .chart(div().w(px(70.0)).child(bars("sc-b1"))),
        )
        .child(
            Stat::new("sc-2", "Revenue")
                .fill()
                .number(39500.0, |v| format!("${:.0}", v))
                .delta(7.6)
                .caption("vs last month")
                .index(1, 4)
                .chart(Sparkline::new("sc-s", week).size(84.0, 36.0).area(true).curve(Curve::Smooth)),
        )
        .child(
            Stat::new("sc-3", "Units sold")
                .fill()
                .variant(CardVariant::Soft)
                .number(3842.0, |v| format!("{:.0}", v))
                .delta(6.4)
                .index(2, 4)
                .chart(RingProgress::new("sc-r").value(0.77).diameter(48.0)),
        )
        .child(
            Stat::new("sc-4", "Conversion")
                .fill()
                .variant(CardVariant::Gradient)
                .number(4.8, |v| format!("{v:.1}%"))
                .delta(-0.2)
                .index(3, 4)
                .footer("See orders"),
        )
        .into_any_element()
}

fn tick_gauge(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(
            Card::new("tg-card")
                .variant(CardVariant::Inverted)
                .padding(20.0)
                .child(
                    TickGauge::new("tg-1")
                        .value(86.0)
                        .inverted(true)
                        .label("of 100 points")
                        .diameter(220.0),
                ),
        )
        .child(
            Card::new("tg-card-2").padding(20.0).child(
                TickGauge::new("tg-2")
                    .value(42.0)
                    .ticks(40)
                    .label("of 100")
                    .diameter(170.0),
            ),
        )
        .into_any_element()
}

fn bar_fills(window: &mut Window, cx: &mut App) -> AnyElement {
    let fill = keyed("bf-fill", window, cx, || 3usize);
    let tab = keyed("bf-tab", window, cx, || 0usize);
    let (fill_at, tab_at) = (*fill.read(cx), *tab.read(cx));
    let fills = [BarFill::Solid, BarFill::Gradient, BarFill::Hatched, BarFill::HatchedFocus];
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let sets = [
        vec![9.0, 12.0, 15.0, 13.0, 20.0, 24.0, 22.0, 19.0, 21.0, 39.0, 33.0, 30.0],
        vec![5.0, 7.0, 6.0, 9.0, 11.0, 10.0, 14.0, 13.0, 12.0, 18.0, 16.0, 17.0],
    ];
    let data = sets[tab_at].clone();
    let shown = data.clone();
    column()
        .child(
            row()
                .child(
                    SegmentedControl::new("bf-fills")
                        .item("Solid")
                        .item("Gradient")
                        .item("Hatched")
                        .item("Focus")
                        .item_width(80.0)
                        .selected(fill_at)
                        .on_change(move |v, _, cx| {
                            let v = *v;
                            update(&fill, cx, |s| *s = v)
                        }),
                )
                .child(
                    Tabs::new("bf-tabs")
                        .variant(TabsVariant::Solid)
                        .tab("Revenue")
                        .tab("Orders")
                        .selected(tab_at)
                        .on_change(move |v, _, cx| {
                            let v = *v;
                            update(&tab, cx, |s| *s = v)
                        }),
                ),
        )
        .child(
            BarChart::new("bf-chart")
                .height(240.0)
                .labels(months)
                .series(Series::new("Revenue", data).color(cx.theme().fg))
                .fill(fills[fill_at])
                .radius(6.0)
                .group_width(0.6)
                .legend(false)
                .fade_in()
                .replay_on(format!("tab-{tab_at}"))
                .average_line("avg")
                .format(|v| format!("${v:.0}k"))
                .tooltip_content(move |i, _, cx| {
                    let t = cx.theme().clone();
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().font_weight(FontWeight::BOLD).child(format!("Oct {}", 2026 + i / 12)))
                        .child(
                            div()
                                .text_color(t.fg_muted)
                                .child(format!("Revenue ${:.0}k", shown[i])),
                        )
                }),
        )
        .into_any_element()
}

fn pill_nav(window: &mut Window, cx: &mut App) -> AnyElement {
    let at = keyed("pn-at", window, cx, || 0usize);
    let value = *at.read(cx);
    row()
        .child(
            Tabs::new("pn")
                .variant(TabsVariant::Solid)
                .tab("Dashboard")
                .tab(glint::components::navigation::Tab::new("Orders").badge("7"))
                .tab("Products")
                .tab("Customers")
                .selected(value)
                .on_change(move |v, _, cx| {
                    let v = *v;
                    update(&at, cx, |s| *s = v)
                }),
        )
        .into_any_element()
}

fn sidebar_modes(window: &mut Window, cx: &mut App) -> AnyElement {
    let mode = keyed("sm-mode", window, cx, || 0usize);
    let side = keyed("sm-side", window, cx, || 0usize);
    let at = keyed("sm-at", window, cx, || 0usize);
    let (m, s, a) = (*mode.read(cx), *side.read(cx), *at.read(cx));
    let t = cx.theme().clone();
    let bar = Sidebar::new("sm")
        .title("Deck")
        .item(NavItem::new("layout-dashboard", "Analytics"))
        .item(NavItem::new("shopping-cart", "Orders").badge("3"))
        .item(NavItem::new("cpu", "System"))
        .item(NavItem::new("kanban", "Board"))
        .selected(a)
        .mode(SidebarMode::ALL[m])
        .side(if s == 0 { Side::Left } else { Side::Right })
        .on_select(move |v, _, cx| {
            let v = *v;
            update(&at, cx, |s| *s = v)
        });
    let page = div()
        .flex_1()
        .p_4()
        .text_color(t.fg_muted)
        .child(format!("{} sidebar, {}", SidebarMode::ALL[m].name(), if s == 0 { "left" } else { "right" }));
    column()
        .child(
            row()
                .child(
                    SegmentedControl::new("sm-modes")
                        .item("Expanded")
                        .item("Rail")
                        .item("Floating")
                        .item("Hidden")
                        .item_width(86.0)
                        .selected(m)
                        .on_change(move |v, _, cx| {
                            let v = *v;
                            update(&mode, cx, |s| *s = v)
                        }),
                )
                .child(
                    SegmentedControl::new("sm-sides")
                        .item("Left")
                        .item("Right")
                        .item_width(70.0)
                        .selected(s)
                        .on_change(move |v, _, cx| {
                            let v = *v;
                            update(&side, cx, |s| *s = v)
                        }),
                ),
        )
        .child(
            div()
                .h(px(340.0))
                .flex()
                .when(s == 1, |d| d.flex_row_reverse())
                .rounded(px(t.radius))
                .border_1()
                .border_color(t.border)
                .bg(t.bg)
                .overflow_hidden()
                .child(bar)
                .child(page),
        )
        .into_any_element()
}

fn sample_cards() -> impl IntoElement {
    div()
        .flex()
        .gap_3()
        .child(
            Stat::new("tp-1", "Revenue")
                .fill()
                .number(39500.0, |v| format!("${v:.0}"))
                .delta(7.6)
                .caption("vs last month"),
        )
        .child(
            Stat::new("tp-2", "Orders")
                .fill()
                .variant(CardVariant::Inverted)
                .number(1284.0, |v| format!("{v:.0}"))
                .delta(3.1),
        )
        .child(
            Stat::new("tp-3", "Conversion")
                .fill()
                .variant(CardVariant::Gradient)
                .number(4.8, |v| format!("{v:.1}%"))
                .delta(-0.2),
        )
}

fn presets(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .items_start()
        .child(AppearancePanel::new("tp-panel").sidebar(false).layout(false))
        .child(div().flex_1().min_w(px(360.0)).child(sample_cards()))
        .into_any_element()
}

fn widget_board(window: &mut Window, cx: &mut App) -> AnyElement {
    let editing = keyed("wb-edit", window, cx, || false);
    let on = *editing.read(cx);
    let layout = keyed("wb-layout", window, cx, || 0usize);
    let at = *layout.read(cx);
    let tile = |title: &'static str, body: &'static str| {
        move |_: &mut Window, cx: &mut App| {
            let t = cx.theme().clone();
            Card::new(title)
                .title(title)
                .child(div().text_color(t.fg_muted).child(body))
                .into_any_element()
        }
    };
    column()
        .child(
            row()
                .child(
                    SegmentedControl::new("wb-modes")
                        .item("Grid")
                        .item("Columns")
                        .item("Stack")
                        .item_width(80.0)
                        .selected(at)
                        .on_change(move |v, _, cx| {
                            let v = *v;
                            update(&layout, cx, |s| *s = v);
                            set_layout(LayoutMode::ALL[v], cx);
                        }),
                )
                .child(label("Edit", cx))
                .child(Switch::new("wb-switch").checked(on).on_change(move |v, _, cx| {
                    let v = *v;
                    update(&editing, cx, |s| *s = v)
                })),
        )
        .child(
            WidgetBoard::new("wb")
                .editing(on)
                .widget(Widget::new("sales", "Sales", tile("Sales", "Bar chart here")).span(2))
                .widget(Widget::new("goal", "Goal", tile("Goal", "A gauge")))
                .widget(Widget::new("feed", "Activity", tile("Activity", "Recent events")))
                .widget(Widget::new("top", "Top items", tile("Top items", "A ranking")))
                .widget(Widget::new("map", "Regions", tile("Regions", "Where visitors live"))),
        )
        .into_any_element()
}

fn chips(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("cp-picked", window, cx, || 1usize);
    let at = *picked.read(cx);
    row()
        .children(["Day", "Week", "Month", "Year"].into_iter().enumerate().map(|(i, name)| {
            let picked = picked.clone();
            Chip::new(("cp", i), name)
                .check(false)
                .selected(i == at)
                .on_change(move |_, _, cx| update(&picked, cx, |s| *s = i))
        }))
        .into_any_element()
}

fn search_control(window: &mut Window, cx: &mut App) -> AnyElement {
    let (cleared, clear) = counter("sc-clear", window, cx);
    let (focused, focus) = counter("sc-focus", window, cx);
    column()
        .child(
            div().w(px(320.0)).child(
                SearchField::new("sc-field")
                    .placeholder("Search orders")
                    .clear_when(cleared)
                    .focus_when(focused),
            ),
        )
        .child(
            row()
                .child(
                    Button::new("sc-b1")
                        .label("Clear")
                        .size(Size::Sm)
                        .variant(ButtonVariant::Outline)
                        .on_click(move |_, _, cx| clear(cx)),
                )
                .child(
                    Button::new("sc-b2")
                        .label("Focus")
                        .size(Size::Sm)
                        .variant(ButtonVariant::Outline)
                        .on_click(move |_, _, cx| focus(cx)),
                ),
        )
        .into_any_element()
}

fn uneven_list(_: &mut Window, _: &mut App) -> AnyElement {
    let rows = (0..40).map(|i| {
        let row = ListRow::new(format!("r{i}"), format!("Entry {i}"));
        if i % 3 == 0 {
            row.detail("two lines tall").height(56.0)
        } else {
            row
        }
    });
    List::new("ul")
        .height(300.0)
        .section("Entries", rows.collect::<Vec<_>>())
        .into_any_element()
}

fn pick<T: Copy + 'static>(
    key: &'static str,
    names: &[&'static str],
    start: usize,
    width: f32,
    window: &mut Window,
    cx: &mut App,
) -> (usize, SegmentedControl) {
    let state = keyed(key, window, cx, move || start);
    let at = *state.read(cx);
    let mut c = SegmentedControl::new(key).selected(at).item_width(width);
    for n in names {
        c = c.item(*n);
    }
    (
        at,
        c.on_change(move |v, _, cx| {
            let v = *v;
            update(&state, cx, |s| *s = v)
        }),
    )
}

fn side_nav(window: &mut Window, cx: &mut App) -> AnyElement {
    let (style, styles) = pick::<SideNavStyle>("sn-style", &SideNavStyle::ALL.map(|s| s.name()), 0, 70.0, window, cx);
    let (hover, hovers) = pick::<NavHover>("sn-hover", &["Fill", "Slide", "Scale", "Glow"], 0, 70.0, window, cx);
    let (mark, marks) = pick::<NavIndicator>("sn-mark", &["Pill", "Solid", "Bar", "Dot"], 0, 70.0, window, cx);
    let at = keyed("sn-at", window, cx, || 0usize);
    let open = keyed("sn-open", window, cx, || false);
    let fold = keyed("sn-fold", window, cx, || false);
    let (a, o, f) = (*at.read(cx), *open.read(cx), *fold.read(cx));
    let t = cx.theme().clone();
    let style = SideNavStyle::ALL[style];
    let (pick_at, close, close2) = (at.clone(), open.clone(), open.clone());
    let nav = SideNav::new("sn", style)
        .title("Studio")
        .item(NavItem::new("layout-dashboard", "Overview").child(NavItem::new("activity", "Live")).child(NavItem::new("chart-line", "Trends")))
        .item(NavItem::new("inbox", "Inbox").badge("4").child(NavItem::new("mail", "Unread")).child(NavItem::new("send", "Sent")))
        .item(NavItem::new("users", "Team"))
        .item(NavItem::new("settings", "Settings and a very long label that cannot possibly fit"))
        .selected(a)
        .hover([NavHover::Fill, NavHover::Slide, NavHover::Scale, NavHover::Glow][hover])
        .indicator([NavIndicator::Pill, NavIndicator::Solid, NavIndicator::Bar, NavIndicator::Dot][mark])
        .collapsed(f)
        .open(o)
        .on_select(move |v, _, cx| {
            let v = *v;
            update(&pick_at, cx, |s| *s = v);
        })
        .on_dismiss(move |_, cx| update(&close, cx, |s| *s = false));
    column()
        .child(row().child(styles))
        .child(row().child(hovers).child(marks))
        .child(
            row()
                .child(Button::new("sn-fold-b").label("Collapse").size(Size::Sm).variant(ButtonVariant::Outline).on_click(move |_, _, cx| update(&fold, cx, |s| *s = !*s)))
                .child(Button::new("sn-open-b").label("Drawer").size(Size::Sm).variant(ButtonVariant::Outline).on_click(move |_, _, cx| update(&close2, cx, |s| *s = !*s))),
        )
        .child(
            div()
                .relative()
                .h(px(360.0))
                .flex()
                .rounded(px(t.radius))
                .border_1()
                .border_color(t.border)
                .bg(t.bg)
                .overflow_hidden()
                .child(nav)
                .child(div().flex_1().p_4().text_color(t.fg_muted).child(format!("Item {a}"))),
        )
        .into_any_element()
}

fn shell_features(window: &mut Window, cx: &mut App) -> AnyElement {
    let (tr, trs) = pick::<PageTransition>("sf-tr", &PageTransition::ALL.map(|s| s.name()), 2, 64.0, window, cx);
    let at = keyed("sf-at", window, cx, || 0usize);
    let value = *at.read(cx);
    let set = at.clone();
    let screen = glint::components::loading::screen(
        cx,
        || {
            div()
                .p_4()
                .child(format!("Screen {value}: the real content"))
                .into_any_element()
        },
        || glint::components::skeletons::rows(6),
    );
    column()
        .child(trs)
        .child(
            div().h(px(380.0)).rounded(px(12.0)).overflow_hidden().child(
                Shell::new("Deck", "layout-dashboard")
                    .status("preview control, transitions")
                    .item("layout-dashboard", "Analytics")
                    .item("shopping-cart", "Orders")
                    .item("cpu", "System")
                    .selected(value)
                    .on_select(move |ix, _, cx| update(&set, cx, |s| *s = ix))
                    .preview()
                    .settings()
                    .transition(PageTransition::ALL[tr], 300)
                    .child(page("sf-page", [screen])),
            ),
        )
        .into_any_element()
}

fn card_hover(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .children([("Lift", CardHover::Lift), ("Glow", CardHover::Glow), ("Border", CardHover::Border)].into_iter().map(
            |(name, fx)| {
                Card::new(name)
                    .title(name)
                    .width(200.0)
                    .hoverable()
                    .hover_effect(fx)
                    .child("Point at me")
            },
        ))
        .into_any_element()
}

fn side_navs(_: &mut Window, cx: &mut App) -> AnyElement {
    let t = cx.theme().clone();
    let frame = |id: &'static str, label: &'static str, style: SideNavStyle, collapsed: bool| {
        let nav = SideNav::new(id, style)
            .collapsed(collapsed)
            .open(true)
            .on_toggle(|_, _, _| {})
            .show_first(5)
            .title("Studio")
            .item(NavItem::new("house", "Home"))
            .item(NavItem::new("zap", "Shorts"))
            .item(
                NavItem::new("circle-user", "You")
                    .child(NavItem::new("rotate-ccw", "History"))
                    .child(NavItem::new("list-video", "Playlists"))
                    .child(NavItem::new("clock", "Watch later")),
            )
            .item(
                NavItem::new("tv", "Subscriptions")
                    .show_first(3)
                    .child(NavItem::new("user", "The Blenderen\u{2026}").avatar("art:a").unread(true))
                    .child(NavItem::new("user", "A channel with an extremely long name indeed").avatar("art:b"))
                    .child(NavItem::new("user", "Misaha").avatar("art:c"))
                    .child(NavItem::new("user", "PewDiePie").avatar("art:d").unread(true))
                    .child(NavItem::new("user", "RATIRL").avatar("art:e")),
            )
            .item(NavItem::new("settings", "Settings"))
            .item(NavItem::new("bell", "Alerts"))
            .item(NavItem::new("ellipsis", "More"))
            .selected(if style == SideNavStyle::Split { 3 } else { 0 });
        column()
            .child(label_text(label, &t))
            .child(
                div()
                    .relative()
                    .w(px(match (style, collapsed) {
                        (SideNavStyle::Split, _) => 300.0,
                        (SideNavStyle::Expanded, true) => 70.0,
                        (SideNavStyle::Rail, _) => 92.0,
                        (SideNavStyle::Dock, _) => 120.0,
                        (SideNavStyle::Expanded, _) => 234.0,
                        _ => 260.0,
                    }))
                    .h(px(330.0))
                    .flex()
                    .rounded(px(t.radius))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.bg)
                    .overflow_hidden()
                    .child(nav),
            )
    };
    row()
        .items_start()
        .child(frame("sv-1", "Expanded", SideNavStyle::Expanded, false))
        .child(frame("sv-2", "Expanded, collapsed", SideNavStyle::Expanded, true))
        .child(frame("sv-3", "Rail", SideNavStyle::Rail, false))
        .child(frame("sv-4", "Dock", SideNavStyle::Dock, false))
        .child(frame("sv-5", "Split", SideNavStyle::Split, false))
        .child(frame("sv-6", "Inset", SideNavStyle::Inset, false))
        .child(frame("sv-7", "Drawer (open)", SideNavStyle::Drawer, false))
        .into_any_element()
}

fn label_text(text: &'static str, t: &Theme) -> Div {
    div().text_size(px(11.0)).text_color(t.fg_subtle).child(text)
}

fn shell_fit(_: &mut Window, _: &mut App) -> AnyElement {
    let one = |id: &'static str, width: f32| {
        let stats = row()
            .items_stretch()
            .child(
                Stat::new(format!("{id}-a"), "Revenue that has a very long name")
                    .value("$47,079")
                    .delta(6.0)
                    .chart(Sparkline::new(format!("{id}-sa"), vec![3.0, 5.0, 4.0, 7.0, 6.0, 9.0]).size(90.0, 36.0).end_dot(true)),
            )
            .child(
                Stat::new(format!("{id}-b"), "Conversion")
                    .value("5.0%")
                    .delta(2.7)
                    .caption("78% of the yearly goal, which is far too long to fit"),
            );
        div().w(px(width)).h(px(330.0)).rounded(px(12.0)).overflow_hidden().child(
            Shell::new("Deck", "layout-dashboard")
                .status("Sample data, made up for the demo")
                .design(SideNavStyle::Dock)
                .item("layout-dashboard", "Analytics")
                .item("shopping-cart", "Orders")
                .item("cpu", "System")
                .id(id)
                .preview()
                .settings()
                .child(page(id, [stats.into_any_element()])),
        )
    };
    column().child(one("fit-narrow", 560.0)).child(one("fit-wide", 1080.0)).into_any_element()
}

fn shell_modes(_: &mut Window, _: &mut App, designs: bool) -> AnyElement {
    use glint::components::navigation::{Side, SidebarMode};
    let shell = |id: &'static str, label: &'static str, build: &dyn Fn(Shell) -> Shell| {
        let base = Shell::new("Deck", "layout-dashboard")
            .id(id)
            .status("Sample data")
            .item("layout-dashboard", "Analytics")
            .item("shopping-cart", "Orders")
            .item("cpu", "System")
            .item("settings", "A settings page with a long name");
        column()
            .child(div().text_size(px(11.0)).child(label))
            .child(
                div().w(px(360.0)).h(px(230.0)).rounded(px(10.0)).overflow_hidden().child(
                    build(base).child(page(id, [div().child("Content").into_any_element()])),
                ),
            )
    };
    let mut cells = Vec::new();
    for (side, name) in [(Side::Left, "left"), (Side::Right, "right")].into_iter().filter(|_| !designs) {
        for (mode, m) in [
            (SidebarMode::Expanded, "expanded"),
            (SidebarMode::Rail, "rail"),
            (SidebarMode::Floating, "floating"),
        ] {
            let id: &'static str = Box::leak(format!("sm-{name}-{m}").into_boxed_str());
            let label: &'static str = Box::leak(format!("Classic, {m}, {name}").into_boxed_str());
            cells.push(shell(id, label, &move |s| s.sidebar_mode(mode).sidebar_side(side)));
        }
    }
    for (style, n) in [
        (SideNavStyle::Expanded, "expanded"),
        (SideNavStyle::Rail, "rail"),
        (SideNavStyle::Dock, "dock"),
        (SideNavStyle::Split, "split"),
        (SideNavStyle::Inset, "inset"),
    ]
    .into_iter()
    .filter(|_| designs)
    {
        let id: &'static str = Box::leak(format!("sd-{n}").into_boxed_str());
        let label: &'static str = Box::leak(format!("Design: {n}").into_boxed_str());
        cells.push(shell(id, label, &move |s| s.design(style)));
    }
    let panel = glint::components::appearance::AppearancePanel::new("sm-panel");
    div()
        .flex()
        .flex_wrap()
        .gap_4()
        .children(cells)
        .children(designs.then(|| div().w(px(330.0)).child(panel)))
        .into_any_element()
}
