//! The preview app: grouped sidebar, search, light/dark and accent switch.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod demo;
mod pages;

use glint::{
    components::{
        button::{Button, ButtonVariant, Size},
        controls::Switch,
        pickers::Select,
    },
    input::{Input, InputState},
    prelude::*,
    reveal::{self, Appear, Easing, Entrance},
    scroll::{ScrollView, Scrollbar},
    theme,
};
use gpui::{ScrollHandle, TitlebarOptions, WindowBounds, WindowOptions};
use pages::PAGES;

struct Gallery {
    page: usize,
    search: Entity<InputState>,
    scroll: ScrollHandle,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search components"));
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        // `GLINT_PAGE=3` opens on the fourth page.
        let page = std::env::var("GLINT_PAGE")
            .ok()
            .and_then(|v| v.parse().ok())
            .filter(|ix| *ix < PAGES.len())
            .unwrap_or(0);
        Gallery {
            page,
            search,
            scroll: ScrollHandle::new(),
        }
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme().clone();
        let mut list = div().flex().flex_col().gap_1();
        let mut group = "";
        for (ix, page) in PAGES.iter().enumerate() {
            if page.group != group {
                group = page.group;
                list = list.child(
                    div()
                        .pt_3()
                        .px_2()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(t.fg_subtle)
                        .child(group.to_uppercase()),
                );
            }
            let on = ix == self.page;
            list = list.child(
                div()
                    .id(("page", ix))
                    .px_2()
                    .py_1()
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .text_color(if on { t.fg } else { t.fg_muted })
                    .when(on, |d| d.bg(t.surface_raised))
                    .hover(|s| s.bg(t.surface_raised))
                    .child(page.title)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.page = ix;
                        this.scroll.set_offset(point(px(0.0), px(0.0)));
                        this.search.update(cx, |s, cx| s.set_value("", window, cx));
                        cx.notify();
                    })),
            );
        }

        let dark = t.is_dark();
        let mode = div()
            .id("mode")
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .child(Icon::new(if dark { "moon" } else { "sun" }))
            .child(if dark { "Dark" } else { "Light" })
            .on_click(move |_, _, cx| theme::set_mode(if dark { Mode::Light } else { Mode::Dark }, cx));
        let mut accents = div().flex().gap_2();
        for (ix, accent) in Accent::ALL.into_iter().enumerate() {
            let swatch = Theme::new(t.mode, accent).accent;
            accents = accents.child(
                div()
                    .id(("accent", ix))
                    .size(px(18.0))
                    .rounded_full()
                    .bg(swatch)
                    .cursor_pointer()
                    .border_2()
                    .border_color(if accent == t.accent_name { t.fg } else { swatch })
                    .on_click(move |_, _, cx| theme::set_accent(accent, cx)),
            );
        }

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(220.0))
            .h_full()
            .p_3()
            .gap_2()
            .border_r_1()
            .border_color(t.border)
            .bg(t.surface)
            .child(
                div()
                    .text_size(px(18.0))
                    .font_weight(FontWeight::BOLD)
                    .child("Glint"),
            )
            .child(
                div()
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(t.border)
                    .child(Input::new(&self.search).appearance(false).bordered(false)),
            )
            .child(ScrollView::new("pages").child(list))
            .child(mode)
            .child(accents)
    }

    /// The demos of the current page, or every demo matching the search.
    fn content(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme().clone();
        let query = self.search.read(cx).value().to_lowercase();
        let mut found = Vec::new();
        for (ix, page) in PAGES.iter().enumerate() {
            if query.is_empty() && ix != self.page {
                continue;
            }
            for demo in (page.demos)() {
                if query.is_empty()
                    || demo.name.to_lowercase().contains(&query)
                    || demo.summary.to_lowercase().contains(&query)
                {
                    found.push((page.title, demo));
                }
            }
        }

        let heading = if query.is_empty() {
            PAGES[self.page].title.to_string()
        } else {
            format!("{} results", found.len())
        };
        let mut body = div().flex().flex_col().gap_4().p_6().child(
            div()
                .text_size(px(24.0))
                .font_weight(FontWeight::BOLD)
                .child(heading),
        );
        for (title, demo) in found {
            let id = SharedString::from(format!("{title}/{}", demo.name));
            let stage = window.with_id(ElementId::Name(id.clone()), |window| (demo.render)(window, cx));
            // The card carries the same id, because components render later, inside it.
            // Without it, two demos using one component id would share its state.
            body = body.child(
                Appear::new(ElementId::Name(format!("card-{id}").into())).child(
                    div()
                        .id(ElementId::Name(id))
                        .flex()
                        .flex_col()
                        .flex_none()
                        .gap_3()
                        .p_4()
                        .rounded(px(14.0))
                        .border_1()
                        .border_color(t.border)
                        .bg(t.surface)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(div().font_weight(FontWeight::SEMIBOLD).child(demo.name))
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(t.fg_muted)
                                        .child(demo.summary),
                                ),
                        )
                        .child(stage),
                ),
            );
        }
        let page = div()
            .id("content")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(body);
        div()
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .min_w_0()
            .child(toolbar(cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(page)
                    .child(Scrollbar::new("content-bar", &self.scroll)),
            )
    }
}

/// How things arrive, for every component that has an entrance.
fn toolbar(cx: &App) -> impl IntoElement {
    let t = cx.theme().clone();
    let motion = reveal::defaults(cx);
    let speeds: [(&str, u64); 3] = [("Fast", 300), ("Normal", 600), ("Slow", 1400)];
    let caption = |text: &'static str| div().text_size(px(11.0)).text_color(t.fg_subtle).child(text);
    let entrance = Entrance::ALL.iter().position(|e| *e == motion.entrance);
    let easing = Easing::ALL.iter().position(|e| *e == motion.easing);
    let speed = speeds.iter().position(|(_, ms)| *ms == motion.duration_ms);

    div()
        .flex()
        .flex_wrap()
        .flex_none()
        .items_center()
        .gap_2()
        .px_6()
        .py_2()
        .border_b_1()
        .border_color(t.border)
        .child(caption("Entrance"))
        .child(
            Select::new("motion-entrance", Entrance::ALL.map(Entrance::name))
                .selected(entrance)
                .width(130.0)
                .on_change(move |ix, _, cx| reveal::set_defaults(motion.entrance(Entrance::ALL[*ix]), cx)),
        )
        .child(caption("Curve"))
        .child(
            Select::new("motion-easing", Easing::ALL.map(Easing::name))
                .selected(easing)
                .width(110.0)
                .on_change(move |ix, _, cx| reveal::set_defaults(motion.easing(Easing::ALL[*ix]), cx)),
        )
        .child(caption("Speed"))
        .child(
            Select::new("motion-speed", speeds.map(|(name, _)| name))
                .selected(speed)
                .width(100.0)
                .on_change(move |ix, _, cx| reveal::set_defaults(motion.duration(speeds[*ix].1), cx)),
        )
        .child(
            Button::new("motion-replay")
                .label("Replay")
                .icon("rotate-ccw")
                .variant(ButtonVariant::Outline)
                .size(Size::Sm)
                .on_click(|_, _, cx| reveal::replay(cx)),
        )
        .child(
            Switch::new("motion-repeat")
                .checked(reveal::repeats(cx))
                .on_change(|on, _, cx| reveal::set_repeats(*on, cx)),
        )
        .child(caption("Again on scroll"))
}

impl gpui::Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme().clone();
        div()
            .flex()
            .size_full()
            .bg(t.bg)
            .text_color(t.fg)
            .text_size(px(13.0))
            .font_family(t.font_family.clone())
            .child(self.sidebar(cx))
            .child(self.content(window, cx))
    }
}

fn main() {
    gpui_platform::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            glint::init(cx);
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1200.0), px(820.0)),
                    cx,
                ))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Glint gallery".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| Gallery::new(window, cx)))
                .detach_and_log_err(cx);
            cx.activate(true);
        });
}
