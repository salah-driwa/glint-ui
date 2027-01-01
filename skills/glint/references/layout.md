# `glint::components::layout`

## API

### CardVariant

```rust
CardVariant::{Outlined, Elevated, Soft, Ghost, Inverted, Gradient}
```

### CardHover

What a hoverable [`Card`] does under the pointer.

```rust
CardHover::{Lift, Glow, Border}
```

### Card

A surface for one thing. `.hoverable()` lifts it under the pointer.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn variant(mut self, variant: CardVariant) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn padding(mut self, padding: f32) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn index(mut self, index: usize, count: usize) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self
pub fn action(mut self, action: impl IntoElement) -> Self
pub fn footer(mut self, footer: impl IntoElement) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn fill(mut self) -> Self
pub fn hover_effect(mut self, fx: CardHover) -> Self
pub fn hoverable(mut self) -> Self
pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self
```

### Panel

A titled block with a header bar, optionally foldable.

```rust
pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn action(mut self, action: impl IntoElement) -> Self
pub fn collapsible(mut self) -> Self
```

### StackAlign

```rust
StackAlign::{Stretch, Start, Center, End}
```

### Stack

Children in one direction with even gaps.

```rust
pub fn vertical() -> Self
pub fn horizontal() -> Self
pub fn gap(mut self, gap: f32) -> Self
pub fn align(mut self, align: StackAlign) -> Self
pub fn between(mut self) -> Self
pub fn wrap(mut self) -> Self
```

### Grid

Equal columns.

```rust
pub fn new(cols: u16) -> Self
pub fn gap(mut self, gap: f32) -> Self
```

### BentoCell

One tile of a [`BentoGrid`].

```rust
pub fn new(title: impl Into<SharedString>) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn span(mut self, cols: u16, rows: u16) -> Self
pub fn content(mut self, content: impl IntoElement) -> Self
```

### BentoGrid

Feature tiles of mixed sizes that light up under the pointer.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn cols(mut self, cols: u16) -> Self
pub fn row_height(mut self, height: f32) -> Self
pub fn gap(mut self, gap: f32) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn cell(mut self, cell: BentoCell) -> Self
```

### Masonry

Columns of unequal blocks, each new one going to the shortest column.

```rust
pub fn new(cols: usize) -> Self
pub fn gap(mut self, gap: f32) -> Self
pub fn item(mut self, height: f32, element: impl IntoElement) -> Self
```

### Divider

A hairline, optionally with a word in the middle.

```rust
pub fn horizontal() -> Self
pub fn vertical() -> Self
pub fn dashed(mut self) -> Self
pub fn fade(mut self) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn thickness(mut self, thickness: f32) -> Self
```

### AspectRatio

A box whose height follows its width. `ratio` is width over height.

```rust
pub fn new(ratio: f32) -> Self
```

### Collapsible

Content that unfolds smoothly to its own height when `open` turns on.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn open(mut self, open: bool) -> Self
```

### AccordionItem

One row of an [`Accordion`]. Add the body with `.child(..)`.

```rust
pub fn new(title: impl Into<SharedString>) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
```

### Accordion

Stacked rows that open and close. One at a time unless `.multiple()`.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn separated(mut self, separated: bool) -> Self
pub fn compact(mut self, compact: bool) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn item(mut self, item: AccordionItem) -> Self
pub fn multiple(mut self) -> Self
pub fn default_open(mut self, ix: usize) -> Self
pub fn open(mut self, open: impl IntoIterator<Item = usize>) -> Self
pub fn on_toggle(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self
```

### Spoiler

Long content cut off with a fade and a "Show more" button.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn max_height(mut self, height: f32) -> Self
pub fn fade_to(mut self, color: Hsla) -> Self
```

### ScrollArea

Vertical scrolling with a slim thumb that widens under the pointer.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn horizontal(mut self) -> Self
pub fn scrollbar(mut self, style: ScrollbarStyle) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn shadows(mut self) -> Self
pub fn fade_to(mut self, color: Hsla) -> Self
```

### ScrollShadow

A [`ScrollArea`] with edge fades turned on.

```rust
pub fn new(id: impl Into<ElementId>) -> ScrollArea
```

### Splitter

Two panes with a draggable bar between them. Double click the bar to reset.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn first(mut self, pane: impl IntoElement) -> Self
pub fn second(mut self, pane: impl IntoElement) -> Self
pub fn vertical(mut self) -> Self
pub fn initial(mut self, ratio: f32) -> Self
pub fn min(mut self, share: f32) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self
```

### SplitPane

One pane of [`SplitPanes`]: its content, starting share and how small or large it may get.

```rust
pub fn new(content: impl IntoElement) -> Self
pub fn size(mut self, share: f32) -> Self
pub fn range(mut self, min: f32, max: f32) -> Self
```

### SplitPanes

Any number of panes with draggable bars between them. Double click a bar to reset.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn pane(mut self, pane: SplitPane) -> Self
pub fn vertical(mut self) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&Vec<f32>, &mut Window, &mut App) + 'static) -> Self
```

### Resizable

A box resized by pulling its bottom right corner.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn initial(mut self, width: f32, height: f32) -> Self
pub fn min(mut self, width: f32, height: f32) -> Self
pub fn max(mut self, width: f32, height: f32) -> Self
```

### DeviceFrame

A phone or a browser window around some content.

```rust
pub fn phone() -> Self
pub fn browser(url: impl Into<SharedString>) -> Self
pub fn size(mut self, width: f32, height: f32) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### Card

```rust
fn card(window: &mut Window, cx: &mut App) -> AnyElement {
    let (variant, variants) = choice(
        "variant",
        ["Outlined", "Elevated", "Soft", "Ghost"],
        0,
        window,
        cx,
    );
    let variant = [
        CardVariant::Outlined,
        CardVariant::Elevated,
        CardVariant::Soft,
        CardVariant::Ghost,
    ][variant];
    let (tinted, tints) = toggle("tinted", "Tinted", false, window, cx);
    let (tone, tones) = choice("tone", TONE_NAMES, 0, window, cx);
    let (corner, corners) = choice("corner", ["Sharp", "Round", "Rounder"], 1, window, cx);
    let (motion, motions) = arrival(window, cx);
    let styled = move |card: Card, ix: usize| {
        let card = card
            .width(240.0)
            .variant(variant)
            .radius([2.0, 14.0, 24.0][corner])
            .motion(motion)
            .index(ix, 3);
        if tinted { card.tone(TONES[tone]) } else { card }
    };
    column()
        .child(row().child(variants).child(corners))
        .child(row().child(tints).child(tones))
        .child(motions)
        .child(
            row()
                .items_start()
                .child(styled(
                    Card::new("plain")
                        .title("Plain card")
                        .subtitle("Title, body and footer")
                        .child("A quiet surface.")
                        .footer("Updated today"),
                    0,
                ))
                .child(styled(
                    Card::new("hover")
                        .title("Hover me")
                        .subtitle("Lifts and glows")
                        .action(Icon::new("arrow-up-right"))
                        .on_click(|_, _, _| {})
                        .child("The whole card is clickable."),
                    1,
                ))
                .child(styled(
                    Card::new("third").title("Third").child("Cards arrive in turn."),
                    2,
                )),
        )
        .into_any_element()
}
```

### Panel

```rust
fn panel(window: &mut Window, cx: &mut App) -> AnyElement {
    let (motion, motions) = arrival(window, cx);
    column()
        .child(motions)
        .child(
            Panel::new("p1", "Build settings")
                .icon("settings")
                .collapsible()
                .motion(motion)
                .child(LOREM),
        )
        .child(
            Panel::new("p2", "Always open")
                .motion(motion.delay(motion.delay_ms + motion.stagger_ms))
                .child("This one does not fold."),
        )
        .into_any_element()
}
```

### Stack

```rust
fn stack(_window: &mut Window, cx: &mut App) -> AnyElement {
    column()
        .child(label("horizontal, spread", cx))
        .child(
            Stack::horizontal()
                .between()
                .child(block("One", 36.0, cx))
                .child(block("Two", 36.0, cx))
                .child(block("Three", 36.0, cx)),
        )
        .child(label("vertical", cx))
        .child(
            Stack::vertical()
                .gap(6.0)
                .align(StackAlign::Start)
                .child(block("First", 28.0, cx))
                .child(block("Second, a little longer", 28.0, cx)),
        )
        .into_any_element()
}
```

### Grid

```rust
fn grid(_window: &mut Window, cx: &mut App) -> AnyElement {
    let mut grid = Grid::new(4).gap(8.0);
    for n in 1..=8 {
        grid = grid.child(block(n.to_string(), 48.0, cx));
    }
    grid.into_any_element()
}
```

### BentoGrid

```rust
fn bento(window: &mut Window, cx: &mut App) -> AnyElement {
    let (gap, gaps) = choice("gap", ["Tight", "Normal", "Airy"], 1, window, cx);
    let (motion, motions) = arrival(window, cx);
    let grid = BentoGrid::new("bento")
        .gap([6.0, 12.0, 22.0][gap])
        .motion(motion)
        .cell(
            BentoCell::new("Fast by default")
                .icon("zap")
                .description("Drawn on the GPU every frame")
                .span(2, 1),
        )
        .cell(
            BentoCell::new("Themes")
                .icon("palette")
                .description("Six accents")
                .span(1, 2),
        )
        .cell(BentoCell::new("Keyboard").icon("keyboard"))
        .cell(BentoCell::new("Motion").icon("sparkles").description("Springs"));
    column().child(gaps).child(motions).child(grid).into_any_element()
}
```

### Masonry

```rust
fn masonry(_window: &mut Window, cx: &mut App) -> AnyElement {
    let mut masonry = Masonry::new(4).gap(8.0);
    for (ix, height) in [90.0, 50.0, 130.0, 70.0, 60.0, 110.0, 50.0, 80.0]
        .into_iter()
        .enumerate()
    {
        masonry = masonry.item(height, block((ix + 1).to_string(), height, cx));
    }
    masonry.into_any_element()
}
```

### Divider

```rust
fn divider(window: &mut Window, cx: &mut App) -> AnyElement {
    let (weight, weights) = choice("weight", ["1 px", "2 px", "4 px"], 0, window, cx);
    let (tinted, tints) = toggle("tinted", "Accent", false, window, cx);
    let styled = move |line: Divider| {
        let line = line.thickness([1.0, 2.0, 4.0][weight]);
        if tinted { line.tone(Tone::Accent) } else { line }
    };
    column()
        .child(row().child(weights).child(tints))
        .child(styled(Divider::horizontal()))
        .child(styled(Divider::horizontal().dashed()))
        .child(styled(Divider::horizontal().label("OR")))
        .child(styled(Divider::horizontal().fade().label("fading")))
        .child(
            row()
                .h(px(28.0))
                .child("Left")
                .child(styled(Divider::vertical()))
                .child("Right"),
        )
        .into_any_element()
}
```

### AspectRatio

```rust
fn aspect(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .items_start()
        .child(
            div()
                .w(px(240.0))
                .child(AspectRatio::new(16.0 / 9.0).child(block("16:9", 135.0, cx))),
        )
        .child(
            div()
                .w(px(135.0))
                .child(AspectRatio::new(1.0).child(block("1:1", 135.0, cx))),
        )
        .into_any_element()
}
```

### ScrollView

```rust
fn scroll_view(window: &mut Window, cx: &mut App) -> AnyElement {
    const COLOURS: [&str; 5] = ["Theme", "Accent", "Success", "Warning", "Danger"];
    const TONE_OF: [Tone; 4] = [Tone::Accent, Tone::Success, Tone::Warning, Tone::Danger];
    let (width, widths) = slider("width", "Width", (3.0, 20.0), 8.0, window, cx);
    let (hover, hovers) = slider("hover", "Hover width", (3.0, 24.0), 12.0, window, cx);
    let (radius, radii) = slider("radius", "Radius", (0.0, 12.0), 12.0, window, cx);
    let (inset, insets) = slider("inset", "Inset", (0.0, 10.0), 2.0, window, cx);
    let (thumb, thumbs) = choice("thumb", COLOURS, 0, window, cx);
    let (lit, lits) = choice("lit", COLOURS, 1, window, cx);
    let (track, tracks) = toggle("track", "Track", true, window, cx);
    let (on_hover, visibility) = toggle("on-hover", "Show on hover only", false, window, cx);
    let (own, owns) = toggle("own-track", "Own track radius", false, window, cx);
    let (track_radius, track_radii) =
        slider("track-radius", "Track radius", (0.0, 12.0), 2.0, window, cx);
    let (box_radius, box_radii) =
        slider("box-radius", "Box radius", (0.0, 24.0), 10.0, window, cx);

    let t = cx.theme().clone();
    let mut style = ScrollbarStyle::default()
        .width(width)
        .hover_width(hover)
        .radius(radius)
        .inset(inset)
        .corner_radius(box_radius)
        .visibility(if on_hover {
            ScrollbarVisibility::Hover
        } else {
            ScrollbarVisibility::Always
        });
    if thumb > 0 {
        style = style.thumb(t.tone(TONE_OF[thumb - 1]).opacity(0.7));
    }
    if lit > 0 {
        style = style.thumb_hover(t.tone(TONE_OF[lit - 1]));
    }
    if track {
        style = style.track(t.surface_raised);
    }
    if own {
        style = style.track_radius(track_radius);
    }

    column()
        .child(row().child(widths).child(hovers).child(radii).child(insets))
        .child(row().child(label("Thumb", cx)).child(thumbs))
        .child(row().child(label("Thumb hover", cx)).child(lits))
        .child(row().child(tracks).child(visibility).child(owns))
        // The track's own radius only shows once it is switched on.
        .child(
            row()
                .child(box_radii)
                .when(own, |d| d.child(track_radii)),
        )
        .child(
            div()
                .w(px(320.0))
                .overflow_hidden()
                .rounded(px(box_radius))
                .border_1()
                .border_color(t.border)
                .child(
                    ScrollView::new("view")
                        .height(220.0)
                        .style(style)
                        .children(rows(cx)),
                ),
        )
        .into_any_element()
}
```

### ScrollArea

```rust
fn scroll_area(_window: &mut Window, cx: &mut App) -> AnyElement {
    div()
        .w(px(280.0))
        .child(ScrollArea::new("area").height(180.0).children(rows(cx)))
        .into_any_element()
}
```

### ScrollShadow

```rust
fn scroll_shadow(_window: &mut Window, cx: &mut App) -> AnyElement {
    div()
        .w(px(280.0))
        .child(ScrollShadow::new("shadowed").height(180.0).children(rows(cx)))
        .into_any_element()
}
```

### Splitter

```rust
fn splitter(_window: &mut Window, cx: &mut App) -> AnyElement {
    column()
        .child(
            Splitter::new("across")
                .height(160.0)
                .initial(0.35)
                .first(div().p_3().child("Sidebar"))
                .second(div().p_3().child("Content")),
        )
        .child(label("vertical", cx))
        .child(
            Splitter::new("down")
                .vertical()
                .height(180.0)
                .first(div().p_3().child("Editor"))
                .second(div().p_3().child("Terminal")),
        )
        .into_any_element()
}
```

### Resizable

```rust
fn resizable(_window: &mut Window, _cx: &mut App) -> AnyElement {
    Resizable::new("box")
        .initial(300.0, 160.0)
        .max(700.0, 360.0)
        .child(div().p_3().child(LOREM))
        .into_any_element()
}
```

### Accordion

```rust
fn accordion(window: &mut Window, cx: &mut App) -> AnyElement {
    let (separated, separates) = toggle("separated", "Separated", false, window, cx);
    let (compact, compacts) = toggle("compact", "Compact", false, window, cx);
    let (motion, motions) = arrival(window, cx);
    let list = Accordion::new("faq")
        .separated(separated)
        .compact(compact)
        .motion(motion)
        .default_open(0)
        .item(
            AccordionItem::new("What is Glint?")
                .icon("sparkles")
                .child("Animated components for GPUI."),
        )
        .item(
            AccordionItem::new("How does it open so smoothly?")
                .icon("waves-horizontal")
                .description("Height is measured, then sprung")
                .child(LOREM),
        )
        .item(
            AccordionItem::new("Can it nest?").icon("layers").child(
                Accordion::new("inner")
                    .multiple()
                    .item(AccordionItem::new("First inside").child("Yes."))
                    .item(AccordionItem::new("Second inside").child(LOREM)),
            ),
        );
    column()
        .child(row().child(separates).child(compacts))
        .child(motions)
        .child(list)
        .into_any_element()
}
```

### Collapsible

```rust
fn collapsible(window: &mut Window, cx: &mut App) -> AnyElement {
    let open = keyed("open", window, cx, || false);
    let value = *open.read(cx);
    column()
        .items_start()
        .child(
            Button::new("toggle")
                .label(if value { "Hide details" } else { "Show details" })
                .variant(ButtonVariant::Outline)
                .on_click(move |_, _, cx| update(&open, cx, |o| *o = !*o)),
        )
        .child(
            Collapsible::new("details")
                .open(value)
                .child(block("Details", 60.0, cx))
                .child(div().pt_2().child(LOREM)),
        )
        .into_any_element()
}
```

### Spoiler

```rust
fn spoiler(_window: &mut Window, _cx: &mut App) -> AnyElement {
    Spoiler::new("more")
        .max_height(56.0)
        .child(LOREM)
        .child(LOREM)
        .child(LOREM)
        .into_any_element()
}
```

### DeviceFrame

```rust
fn device(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .items_start()
        .gap_6()
        .child(
            DeviceFrame::phone().size(220.0, 420.0).child(
                column()
                    .p_3()
                    .child(block("Header", 40.0, cx))
                    .child(block("Card", 110.0, cx))
                    .child(block("Card", 110.0, cx)),
            ),
        )
        .child(
            DeviceFrame::browser("glint.local/preview")
                .size(420.0, 260.0)
                .child(column().p_3().child(block("Page", 180.0, cx))),
        )
        .into_any_element()
}
```

### Settings

```rust
fn settings(window: &mut Window, cx: &mut App) -> AnyElement {
    let flags = keyed("flags", window, cx, || [true, false, true, false]);
    let now = *flags.read(cx);
    let switch = |ix: usize| {
        let flags = flags.clone();
        Switch::new(("flag", ix))
            .checked(now[ix])
            .on_change(move |on, _, cx| {
                let on = *on;
                update(&flags, cx, |f| f[ix] = on)
            })
    };
    Settings::new("settings")
        .page("Appearance", "palette", [
            SettingRow::new("Dark mode", switch(0)).description("Easier on the eyes at night"),
            SettingRow::new("Compact rows", switch(1)).description("Fit more on the screen"),
        ])
        .page("Notifications", "bell", [
            SettingRow::new("Desktop alerts", switch(2)),
            SettingRow::new("Sounds", switch(3)).description("Play a sound for new messages"),
        ])
        .into_any_element()
}
```

### DockLayout

```rust
fn dock_layout(_: &mut Window, _: &mut App) -> AnyElement {
    let lines = |items: &'static [&'static str]| {
        move |_: &mut Window, _: &mut App| column().gap(px(4.0)).children(items.iter().map(|i| div().child(*i)))
    };
    DockLayout::new("dock")
        .panel(DockSide::Left, "Files", lines(&["src", "  main.rs", "  lib.rs", "Cargo.toml"]))
        .panel(DockSide::Center, "Editor", lines(&["fn main() {", "    run();", "}"]))
        .panel(DockSide::Right, "Outline", lines(&["main", "run"]))
        .panel(DockSide::Bottom, "Terminal", lines(&["$ cargo run", "Finished in 2.1s"]))
        .panel(DockSide::Bottom, "Problems", lines(&["No problems"]))
        .into_any_element()
}
```

### ScrollArea, sideways

```rust
fn scroll_sideways(_: &mut Window, cx: &mut App) -> AnyElement {
    let mut strip = ScrollArea::new("strip").horizontal().shadows();
    for i in 1..=12 {
        strip = strip.child(div().w(px(110.0)).p_1().child(block(format!("Tile {i}"), 70.0, cx)));
    }
    div().w(px(420.0)).child(strip).into_any_element()
}
```

### SplitPanes

```rust
fn split_panes(_: &mut Window, _: &mut App) -> AnyElement {
    SplitPanes::new("three")
        .height(180.0)
        .pane(SplitPane::new(div().p_3().child("Files")).size(0.22).range(0.15, 0.4))
        .pane(SplitPane::new(div().p_3().child("Editor")).range(0.3, 1.0))
        .pane(SplitPane::new(div().p_3().child("Preview")).size(0.28).range(0.1, 0.5))
        .into_any_element()
}
```

### Accordion, controlled

```rust
fn accordion_controlled(window: &mut Window, cx: &mut App) -> AnyElement {
    let open = keyed("open", window, cx, || vec![0usize]);
    let now = open.read(cx).clone();
    div()
        .w(px(380.0))
        .child(
            Accordion::new("controlled")
                .multiple()
                .open(now)
                .on_toggle(move |next, _, cx| {
                    let next = next.clone();
                    update(&open, cx, |o| *o = next);
                })
                .item(AccordionItem::new("Shipping").child("Two to four days."))
                .item(AccordionItem::new("Returns").child("Thirty days."))
                .item(AccordionItem::new("Wholesale").disabled(true)),
        )
        .into_any_element()
}
```

### DashboardGrid

```rust
fn dashboard(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window
        .use_keyed_state("dashboard-state", cx, |_, cx| {
            cx.new(|cx| {
                GridLayoutState::new(cx).cols(6).default_areas([
                    GridArea::new("sales").col_span(3).row_span(2),
                    GridArea::new("orders").col(3).col_span(3).row_span(1),
                    GridArea::new("visits").col(3).row(1).col_span(3).row_span(1),
                ])
            })
        })
        .read(cx)
        .clone();
    let mut grid = dashboard_grid("tiles", &state, cx);
    for (id, name) in [("sales", "Sales"), ("orders", "Orders"), ("visits", "Visits")] {
        let t = cx.theme();
        grid = grid.item(
            GridItem::new(id).child(
                div()
                    .size_full()
                    .p_3()
                    .rounded(px(t.radius))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.surface_raised)
                    .child(name),
            ),
        );
    }
    div().w(px(560.0)).child(grid).into_any_element()
}
```
