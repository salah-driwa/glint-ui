//! The preview app: grouped sidebar, search, light/dark and accent switch.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod demo;
mod pages;
#[cfg(target_family = "wasm")]
mod web;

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
    /// Show only the demo of this name: the website puts one in each preview.
    only: Option<String>,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search components"));
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        // `GLINT_PAGE=3` (`?page=3` in a browser) opens on the fourth page.
        let page = setting("page")
            .and_then(|v| v.parse().ok())
            .filter(|ix| *ix < PAGES.len())
            .unwrap_or(0);
        Gallery {
            page,
            search,
            scroll: ScrollHandle::new(),
            only: setting("demo"),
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
            if self.only.is_none() && query.is_empty() && ix != self.page {
                continue;
            }
            for demo in (page.demos)() {
                if self.only.as_deref().is_some_and(|only| only != demo.name) {
                    continue;
                }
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
        let single = self.only.is_some();
        let mut body = div().flex().flex_col().gap_4().p_6();
        if !single {
            body = body.child(
                div()
                    .text_size(px(24.0))
                    .font_weight(FontWeight::BOLD)
                    .child(heading),
            );
        }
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
            .when(!single, |d| d.child(toolbar(cx)))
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
            .when(self.only.is_none(), |d| d.child(self.sidebar(cx)))
            .child(self.content(window, cx))
    }
}

/// A start-up choice: `GLINT_<NAME>` for the app, `?name=` in a browser.
fn setting(name: &str) -> Option<String> {
    #[cfg(target_family = "wasm")]
    return web::query(name);
    #[cfg(not(target_family = "wasm"))]
    std::env::var(format!("GLINT_{}", name.to_uppercase())).ok()
}

/// `GLINT_MANIFEST=list.json` writes the list of demos and quits; the website is built from it.
#[cfg(not(target_family = "wasm"))]
fn write_manifest(path: &str) -> std::io::Result<()> {
    let quote = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
    let mut entries = Vec::new();
    for page in PAGES {
        for demo in (page.demos)() {
            entries.push(format!(
                "{{\"group\":{},\"page\":{},\"name\":{},\"summary\":{}}}",
                quote(page.group),
                quote(page.title),
                quote(demo.name),
                quote(demo.summary)
            ));
        }
    }
    std::fs::write(path, format!("[\n{}\n]\n", entries.join(",\n")))
}

fn main() {
    #[cfg(not(target_family = "wasm"))]
    if let Some(path) = setting("manifest") {
        if let Err(error) = write_manifest(&path) {
            eprintln!("could not write {path}: {error}");
            std::process::exit(1);
        }
        return;
    }

    #[cfg(target_family = "wasm")]
    let (app, assets) = {
        gpui_platform::web_init();
        (
            gpui_platform::single_threaded_web(),
            gpui_kit::assets::Assets::new(web::base_url()),
        )
    };
    #[cfg(not(target_family = "wasm"))]
    let (app, assets) = (gpui_platform::application(), gpui_kit::assets::AllAssets);

    app.with_assets(assets).run(|cx| {
        // Web pictures and generated art, for the picture demos. A browser build has no such client.
        #[cfg(not(target_family = "wasm"))]
        cx.set_http_client(std::sync::Arc::new(glint::desktop::PictureCache::new(
            glint::desktop::data_dir("gallery").join("images"),
            glint::desktop::CACHE_LIMIT,
        )));
        #[cfg(target_family = "wasm")]
        if let Err(error) = cx.text_system().add_fonts(vec![
            std::borrow::Cow::Borrowed(include_bytes!("../fonts/InterVariable.ttf")),
            std::borrow::Cow::Borrowed(include_bytes!("../fonts/InterVariable-Italic.ttf")),
            std::borrow::Cow::Borrowed(include_bytes!("../fonts/FiraMono-Medium.ttf")),
            // GPUI falls back to this one for any font that is missing.
            std::borrow::Cow::Borrowed(include_bytes!("../fonts/NotoSans-Regular.ttf")),
        ]) {
            eprintln!("could not add fonts: {error}");
        }
        glint::init(cx);
        if setting("theme").as_deref() == Some("light") {
            theme::set_mode(Mode::Light, cx);
        }
        // `accent=ff5500` and `radius=4` restyle every component.
        let accent = setting("accent").and_then(|hex| u32::from_str_radix(&hex, 16).ok());
        let radius = setting("radius").and_then(|r| r.parse::<f32>().ok());
        if accent.is_some() || radius.is_some() {
            theme::customize(
                move |t| {
                    if let Some(hex) = accent {
                        t.accent = gpui::rgb(hex).into();
                        // Dark text on a pale accent, white on the rest.
                        let [r, g, b] = [hex >> 16 & 255, hex >> 8 & 255, hex & 255];
                        let light = 299 * r + 587 * g + 114 * b > 160_000;
                        t.accent_fg = gpui::rgb(if light { 0x15171c } else { 0xffffff }).into();
                    }
                    if let Some(radius) = radius {
                        t.radius = radius.clamp(0.0, 24.0);
                    }
                },
                cx,
            );
        }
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

#[cfg(test)]
mod sweep;
