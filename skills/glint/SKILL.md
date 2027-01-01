---
name: glint
description: Build desktop UIs in Rust with GPUI using the Glint component library (buttons, forms, pickers, tables, charts, overlays, animations, themes, scrollbars). Use when making or changing a GPUI app, dashboard, tool window or any Rust GUI in a project that has, or should have, Glint.
---

# Glint

Components for Rust GPUI. Use a Glint component before drawing your own with `div()`.

## Add it to a project

Needs Rust 1.100 or newer (edition 2024). `Cargo.toml`:

```toml
[dependencies]
glint = { git = "https://github.com/salah-driwa/glint-ui" }
gpui = "=0.3.0"
gpui_platform = "=0.3.0"
gpui-kit = "=1.0.0"
```

Keep these exact versions: GPUI changes its API between releases.

The first build compiles GPUI and takes several minutes. Ask the user before building if they have not
asked you to run it.

## Start from the example

[dashboard.rs](dashboard.rs) is a complete app (stat tiles, a line chart, a table, a scrolling page)
that compiles. Copy it to `src/main.rs` and change it.

The parts every app needs: `gpui_platform::application()`, `.with_assets(gpui_kit::assets::AllAssets)`
for icons, `glint::init(cx)` before opening a window, and the window root setting `bg`, `text_color`
and `font_family` from `cx.theme()`.

## Find a component

[references/index.md](references/index.md) lists every type and which file has it. Read only the file
you need; each has the builder methods and working examples. Do not guess method names.

## Rules

- Each component takes an id, unique among its siblings. Two with the same id share state.
- Values are controlled: hold them in your view or with `glint::state::keyed`, and set them back in
  `on_change`.
- `use glint::prelude::*;` and `use gpui::prelude::*;` for the common traits.
- Colours, radius and shadows come from `cx.theme()`. Switch with `glint::theme::set_mode` and
  `set_accent`; do not hard-code colours.
  For brand colours or another radius, use `glint::theme::customize(|t| { t.accent = rgb(0xff5500).into(); }, cx)`.
- Animation: `.motion(Motion::new(Entrance::SlideLeft).duration(500))` on components that offer it,
  `reveal::Appear` around anything else, `reveal::set_defaults` for the whole app.
- Scrolling areas: `glint::scroll::ScrollView`, styled with `ScrollbarStyle`.

## Pick the right piece

- App window: `TitleBar` (open with `TitleBar::window_options()`, and `window_border` on Linux),
  `Sidebar`, `Toolbar`, `StatusBar`, `DockLayout`, `Settings`.
- A dashboard: `Shell` (follows the app-wide sidebar mode and side), `Tabs` with
  `TabsVariant::Solid` as the top bar, `Stat` with `.fill()` `.chart(..)` `.caption(..)` in
  `CardVariant::Inverted` or `Gradient`, `BarChart` with `.fill(BarFill::HatchedFocus)`
  `.average_line(..)` `.replay_on(..)`, `TickGauge`, and `WidgetBoard` for reorderable tiles.
  A settings panel is one line: `AppearancePanel::new(id)` or `Shell::settings()`; it drives the
  preset (`theme::set_preset`), radius, density, shadows, sidebar and layout live.
- Side menus: `Shell::design(SideNavStyle::..)` or a `SideNav` with `.hover(..)` and
  `.indicator(..)`; any menu of your own goes in with `Shell::nav(..)`. Screens that wait on data
  call `loading::screen(cx, normal, skeleton)` so `Shell::preview()` can force every state;
  `Shell::transition(PageTransition::Rise, 280)` eases each new screen in;
  `scroll::set_default_style` restyles all scrollbars; `Card::hover_effect` picks the hover.
- A whole app: `desktop::run` (feature `desktop`: window, theme, picture cache) around a `Shell`.
- Screens that wait on data: `loading::Load` with a `skeletons` screen; remote images `web_picture`.
- Large or remote data: `DataGrid` and `List`, which only draw what is on screen. `Table` is for small sets.
- Markdown or HTML, including streamed answers: `Markdown`.
- Dates use UTC for "today" unless the app calls `datetime::set_utc_offset(cx, minutes)`.

## In a browser

The library also compiles to `wasm32-unknown-unknown`. A web app must add its own fonts
("Inter Variable", "Fira Mono" and "Noto Sans") with `cx.text_system().add_fonts`, and turn off
`web-threads` (default features of `gpui_platform` and `gpui-kit`) unless it builds with nightly.
