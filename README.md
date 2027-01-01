<p align="center">
  <img src="assets/readme/hero.webp" width="100%" alt="Glint's animated backgrounds, among them aurora, silk, iridescence and vortex">
</p>

<h1 align="center">Glint</h1>

<p align="center">
  <b>Animated components for <a href="https://github.com/zed-industries/gpui">GPUI</a>, the Rust UI framework from Zed.</b><br>
  Buttons, forms, pickers, tables, charts, overlays, motion, shader backgrounds and AI chat pieces,<br>
  with a native gallery to browse them and a website that runs them in your browser.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.100%2B-b7410e" alt="Rust 1.100 or newer">
  <img src="https://img.shields.io/badge/GPUI-0.3.0-4a5568" alt="GPUI 0.3.0">
  <img src="https://img.shields.io/badge/license-MIT-2f855a" alt="MIT licence">
</p>

<p align="center">
  <a href="https://salah-driwa.github.io/glint-site/"><b>Try every component live in your browser</b></a>
</p>

<p align="center">
  <a href="#add-it-to-your-app">Add it</a> ·
  <a href="#what-is-inside">What is inside</a> ·
  <a href="#a-look-around">A look around</a> ·
  <a href="#for-coding-agents">Agents</a> ·
  <a href="#faq">FAQ</a>
</p>

## Add it to your app

Needs Rust 1.100 or newer (edition 2024).

```toml
[dependencies]
glint = { git = "https://github.com/salah-driwa/glint-ui" }
gpui = "=0.3.0"
gpui_platform = "=0.3.0"
gpui-kit = "=1.0.0"
```

Keep these exact versions: GPUI changes its API between releases. The first build compiles GPUI and takes several minutes.

A window needs three things: the icon assets, `glint::init(cx)`, and a root that takes its colours from the theme.

```rust
gpui_platform::application()
    .with_assets(gpui_kit::assets::AllAssets)
    .run(|cx| {
        glint::init(cx);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Dashboard))
            .detach_and_log_err(cx);
        cx.activate(true);
    });
```

The complete app around this, with stat tiles, a line chart and a table, is in [skills/glint/dashboard.rs](skills/glint/dashboard.rs).

## What is inside

The gallery holds **284 live demos** on 15 pages.

| Group | Page | Some of what is there |
|---|---|---|
| Basics | Actions | Button, SplitButton, speed dial, HoldToConfirm, SlideToConfirm, shimmer and glow buttons |
| | Controls | Switch, Checkbox, segmented control, sliders, AngleDial, ratings |
| Forms | Inputs | Text, password and masked fields, PinInput, TagsInput, file drop, SignaturePad, ColorPicker |
| | Pickers | Select, MultiSelect, Combobox, Cascader, TreeSelect, Transfer, emoji and icon pickers |
| | Date and time | Calendar, date and range pickers, time wheel, activity heatmap, countdown |
| Structure | Layout | Cards, Grid, Bento, Masonry, split panes, accordion, device frames |
| | Navigation | Tabs, sidebar, floating dock, menubar, breadcrumbs, steps |
| | Overlays | Dialog, drawer, bottom sheet, popover, menus, command palette, toasts, tour, lightbox |
| Data | Data display | Table, virtualised DataGrid and List, tree, kanban, diff and JSON views |
| | Charts | Line, area, bar, donut, radar, gauge, candlestick, funnel, treemap, Sankey |
| | Feedback | Alerts, progress, spinners, skeletons, empty states, liquid gauge |
| Motion | Text effects | Typewriter, split flap, decrypted, glitch, gradient and wave text |
| | Motion and cards | Entrances, marquee, spotlight and flip cards, confetti, particles, meteors |
| | Backgrounds | Aurora, plasma, silk, iridescence, vortex, starfield, liquid glass and more, drawn on the CPU |
| Apps | AI and chat | Chat bubbles, prompt input, streaming text, tool call cards, plan steps, terminal |

Also: a title bar, a dockable layout, Markdown, undo and redo history, styled scrollbars, and light and dark themes with a custom accent and radius. The full list, and what was left out on purpose, is in [docs/CATALOG.md](docs/CATALOG.md).

## A look around

<p align="center">
  <img src="assets/readme/charts.png" width="49%" alt="The charts page of the gallery">
  <img src="assets/readme/charts-light.png" width="49%" alt="The same page in the light theme">
</p>
<p align="center">
  <img src="assets/readme/inputs.png" width="49%" alt="The inputs page">
  <img src="assets/readme/data.png" width="49%" alt="The data display page">
</p>
<p align="center">
  <img src="assets/readme/actions.png" width="49%" alt="The actions page">
  <img src="assets/readme/ai.png" width="49%" alt="The AI and chat page">
</p>

## Dashboards and app frames
`Shell` gives an app its frame: title bar, side menu, screens with optional page transitions, a
preview control (Normal, Loading, Empty, Error) and an appearance panel. `SideNav` offers six
sidebar designs; themes come as presets (light mono, soft gradient, dark) with radius, density and
shadow settings; `WidgetBoard` lets users reorder and hide tiles. See `docs/CATALOG.md`.

## Theme and motion

Components take colour, radius and shadows from `cx.theme()`, so one change restyles everything:

```rust
glint::theme::customize(|t| { t.accent = rgb(0xff5500).into(); }, cx);
```

- `glint::theme::set_mode` and `set_accent` switch light, dark and accent.
- `.motion(Motion::new(Entrance::SlideLeft).duration(500))` sets how a component arrives.
- `reveal::Appear` animates anything else; `reveal::set_defaults` sets it for the whole app.

## Run the gallery

```powershell
cargo run -p gallery
```

Open it on a given page (here the fourth):

```powershell
$env:GLINT_PAGE=3; cargo run -p gallery
```

A first build compiles GPUI and needs a good deal of disk space, especially if you also build for the web.

## Where it runs

| Target | State |
|---|---|
| Windows | Builds and runs |
| Browser (`wasm32-unknown-unknown`) | Builds and runs; the website is built this way. Add your own fonts and turn off `web-threads`. |
| Linux and macOS | Not tried |

## For coding agents

[skills/glint](skills/glint/SKILL.md) teaches a coding agent to build with Glint: how to add it, which component to pick and each one's builder methods. After changing a component, regenerate the reference:

```powershell
python scripts/skill.py
```

To change the library itself, start with [AGENTS.md](AGENTS.md). The website's source is [glint-site](https://github.com/salah-driwa/glint-site).

## Tests

```powershell
cargo test
```

It runs the unit tests, click and drag tests of the controls ([tests/events.rs](crates/glint/tests/events.rs)), and a sweep that opens every gallery demo in a headless window and pokes it. The sweep takes a few minutes; set `SWEEP_ONLY=Card` to check one demo.

## FAQ

**Is this an official GPUI or Zed library?**
No. It is an independent library built on GPUI.

**How does it relate to `gpui-kit`?**
Glint is built on it. Rich text, Markdown editing and code editing are already good in `gpui-kit`, so use those.

**Is it stable?**
It is at version 0.1.0 and follows pinned GPUI versions. Expect changes.

## Licence

[MIT](LICENSE).
