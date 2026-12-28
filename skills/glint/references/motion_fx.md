# `glint::components::motion_fx`

## API

### Enter

Where an entrance comes from.

```rust
Enter::{Below, Above, Left, Right, Nowhere}
```

### FadeIn

Fades and slides its content in. A new id plays it again.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn from(mut self, from: Enter) -> Self
pub fn delay(mut self, ms: u64) -> Self
pub fn duration(mut self, ms: u64) -> Self
```

### Stagger

Brings its children in one after another.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn from(mut self, from: Enter) -> Self
pub fn step(mut self, ms: u64) -> Self
pub fn row(mut self) -> Self
```

### Presence

Shows its content while `open`, and animates it both in and out.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn open(mut self, open: bool) -> Self
pub fn from(mut self, from: Enter) -> Self
```

### Marquee

Content that scrolls round for ever and stops under the pointer.

```rust
pub fn new( id: impl Into<ElementId>, items: impl Fn(&mut Window, &mut App) -> Vec<AnyElement> + 'static, ) -> Self
pub fn speed(mut self, speed: f32) -> Self
pub fn gap(mut self, gap: f32) -> Self
pub fn reverse(mut self) -> Self
pub fn vertical(mut self) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn fade(mut self, color: Hsla) -> Self
```

### AnimatedList

A feed: new rows appear at the top and push the others down.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(mut self, key: impl Into<SharedString>, content: impl IntoElement) -> Self
pub fn row_height(mut self, height: f32) -> Self
pub fn visible(mut self, rows: usize) -> Self
```

### BorderBeam

A card with a comet of light running round its border.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn period(mut self, seconds: f32) -> Self
pub fn width(mut self, width: f32) -> Self
```

### ShineBorder

A card whose whole border shimmers through two colours.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn width(mut self, width: f32) -> Self
```

### SpotlightCard

A card with a soft light that follows the pointer.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn width(mut self, width: f32) -> Self
```

### GlowCard

A card whose border lights up near the pointer.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn width(mut self, width: f32) -> Self
```

### LiftCard

A card that rises and casts a deeper shadow under the pointer.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn width(mut self, width: f32) -> Self
```

### FlipCard

Two faces; a click turns the card over.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn front(mut self, content: impl IntoElement) -> Self
pub fn back(mut self, content: impl IntoElement) -> Self
pub fn size(mut self, width: f32, height: f32) -> Self
```

### CardStack

A pile of cards; a click sends the top one to the bottom.

```rust
pub fn new( id: impl Into<ElementId>, count: usize, card: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static, ) -> Self
pub fn size(mut self, width: f32, height: f32) -> Self
```

### ExpandableCard

A card with a header that opens to show the rest.

```rust
pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self
pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self
pub fn width(mut self, width: f32) -> Self
```

### Carousel

Slides with arrows, dots, dragging and optional autoplay.

```rust
pub fn new( id: impl Into<ElementId>, count: usize, slide: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static, ) -> Self
pub fn per_view(mut self, slides: usize) -> Self
pub fn index(mut self, index: usize) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn autoplay(mut self, seconds: f32) -> Self
```

### CompareSlider

Two views of one thing with a divider to drag between them.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn before(mut self, content: impl IntoElement) -> Self
pub fn after(mut self, content: impl IntoElement) -> Self
pub fn size(mut self, width: f32, height: f32) -> Self
```

### Confetti

Throws paper from the middle of its content each time `fire` changes.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn fire(mut self, count: usize) -> Self
pub fn pieces(mut self, pieces: u32) -> Self
```

### Particles

Drifting dots joined by faint lines, which move away from the pointer.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn count(mut self, count: u32) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn links(mut self, links: bool) -> Self
```

### Meteors

Streaks falling across a dark field.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn count(mut self, count: u32) -> Self
pub fn height(mut self, height: f32) -> Self
```

### OrbitingIcons

Icons circling a centre on one or more rings.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn center(mut self, icon: impl Into<SharedString>) -> Self
pub fn ring(mut self, radius: f32, period: f32, icons: &[&'static str]) -> Self
```

### AnimatedBeam

Nodes joined by curves with light running along them.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn size(mut self, width: f32, height: f32) -> Self
pub fn node(mut self, x: f32, y: f32, icon: impl Into<SharedString>) -> Self
pub fn link(mut self, from: usize, to: usize, bend: f32) -> Self
```

### Magnetic

Pulls its content toward a pointer that comes near.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn reach(mut self, pixels: f32) -> Self
pub fn strength(mut self, strength: f32) -> Self
```

### Lens

A magnifying glass over content that can draw itself at any scale.

```rust
pub fn new( id: impl Into<ElementId>, width: f32, height: f32, content: impl Fn(f32, &mut Window, &mut App) -> AnyElement + 'static, ) -> Self
pub fn zoom(mut self, zoom: f32) -> Self
pub fn glass(mut self, side: f32) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### FadeIn

```rust
fn fade_in(window: &mut Window, cx: &mut App) -> AnyElement {
    replayable("fade", window, cx, |run, cx| {
        row()
            .child(FadeIn::new(("mfx-fade-up", run)).child(tile("From below", cx)))
            .child(
                FadeIn::new(("mfx-fade-left", run))
                    .from(Enter::Left)
                    .delay(150)
                    .child(tile("From the left", cx)),
            )
            .child(
                FadeIn::new(("mfx-fade-down", run))
                    .from(Enter::Above)
                    .delay(300)
                    .child(tile("From above", cx)),
            )
            .into_any_element()
    })
}
```

### Stagger

```rust
fn stagger(window: &mut Window, cx: &mut App) -> AnyElement {
    replayable("stagger", window, cx, |run, cx| {
        Stagger::new(("mfx-stagger", run))
            .row()
            .children(
                ["Plan", "Design", "Build", "Test", "Ship"].map(|step| tile(step, cx).into_any_element()),
            )
            .into_any_element()
    })
}
```

### Presence

```rust
fn presence(window: &mut Window, cx: &mut App) -> AnyElement {
    let open = keyed("open", window, cx, || true);
    let shown = *open.read(cx);
    column()
        .child(
            row().child(
                Button::new("mfx-presence-toggle")
                    .label(if shown { "Hide" } else { "Show" })
                    .size(Size::Sm)
                    .on_click(move |_, _, cx| update(&open, cx, |o| *o = !*o)),
            ),
        )
        .child(
            div().h(px(52.0)).child(
                Presence::new("mfx-presence")
                    .open(shown)
                    .child(row().child(tile("Saved to your library", cx))),
            ),
        )
        .into_any_element()
}
```

### Marquee

```rust
fn marquee(_window: &mut Window, _cx: &mut App) -> AnyElement {
    fn tags(names: &'static [&'static str]) -> impl Fn(&mut Window, &mut App) -> Vec<AnyElement> {
        move |_, cx| {
            names
                .iter()
                .map(|name| tile(*name, cx).into_any_element())
                .collect()
        }
    }
    column()
        .child(Marquee::new(
            "mfx-marquee",
            tags(&["Fast", "Native", "Typed", "Themed", "Animated"]),
        ))
        .child(
            Marquee::new(
                "mfx-marquee-back",
                tags(&["Windows", "macOS", "Linux", "No webview"]),
            )
            .reverse()
            .speed(28.0),
        )
        .into_any_element()
}
```

### AnimatedList

```rust
fn animated_list(window: &mut Window, cx: &mut App) -> AnyElement {
    const NEWS: [(&str, &str); 4] = [
        ("credit-card", "Payment received"),
        ("user", "New teammate joined"),
        ("message-square", "Someone replied to you"),
        ("cloud", "Backup finished"),
    ];
    let feed = keyed("feed", window, cx, || vec![2usize, 1, 0]);
    let items = feed.read(cx).clone();
    let t = cx.theme().clone();
    let mut list = AnimatedList::new("mfx-list");
    for n in items {
        let (icon, text) = NEWS[n % NEWS.len()];
        list = list.item(
            n.to_string(),
            tile(text, cx)
                .justify_start()
                .gap_3()
                .h_full()
                .w_full()
                .child(Icon::new(icon).color(t.accent)),
        );
    }
    column()
        .child(
            row().child(
                Button::new("mfx-list-add")
                    .label("Add notification")
                    .icon("plus")
                    .size(Size::Sm)
                    .on_click(move |_, _, cx| {
                        update(&feed, cx, |f| {
                            let next = f.first().map_or(0, |n| n + 1);
                            f.insert(0, next);
                            f.truncate(8);
                        })
                    }),
            ),
        )
        .child(div().w(px(340.0)).child(list))
        .into_any_element()
}
```

### BorderBeam

```rust
fn border_beam(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .child(BorderBeam::new("mfx-beam-border").width(280.0).child(words(
            "Pro plan",
            "Everything in Free, and unlimited projects.",
            cx,
        )))
        .into_any_element()
}
```

### ShineBorder

```rust
fn shine_border(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .child(ShineBorder::new("mfx-shine").width(280.0).child(words(
            "Early access",
            "The border keeps catching the light.",
            cx,
        )))
        .into_any_element()
}
```

### SpotlightCard

```rust
fn spotlight(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .child(SpotlightCard::new("mfx-spot-a").width(240.0).child(words(
            "Analytics",
            "Move the pointer over this card.",
            cx,
        )))
        .child(SpotlightCard::new("mfx-spot-b").width(240.0).child(words(
            "Automation",
            "A soft light goes where you go.",
            cx,
        )))
        .into_any_element()
}
```

### GlowCard

```rust
fn glow(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .child(GlowCard::new("mfx-glow-a").width(240.0).child(words(
            "Secure",
            "The nearest edge lights up.",
            cx,
        )))
        .child(GlowCard::new("mfx-glow-b").width(240.0).child(words(
            "Reliable",
            "Try moving along the border.",
            cx,
        )))
        .into_any_element()
}
```

### LiftCard

```rust
fn lift(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .child(
            LiftCard::new("mfx-lift-a")
                .width(220.0)
                .child(words("Starter", "Hover to lift.", cx)),
        )
        .child(
            LiftCard::new("mfx-lift-b")
                .width(220.0)
                .child(words("Studio", "The shadow deepens too.", cx)),
        )
        .into_any_element()
}
```

### FlipCard

```rust
fn flip(_window: &mut Window, cx: &mut App) -> AnyElement {
    let face = |title, body, cx: &App| words(title, body, cx).size_full().items_center().justify_center();
    row()
        .child(
            FlipCard::new("mfx-flip")
                .front(face("Question", "Click to see the answer", cx))
                .back(face("Answer", "Forty two", cx)),
        )
        .into_any_element()
}
```

### CardStack

```rust
fn stack(_window: &mut Window, _cx: &mut App) -> AnyElement {
    CardStack::new("mfx-stack", 4, |ix, _, cx| {
        let (title, body) = [
            ("Monday", "Review the roadmap"),
            ("Tuesday", "Pair on the renderer"),
            ("Wednesday", "Write the docs"),
            ("Thursday", "Release day"),
        ][ix % 4];
        words(title, body, cx).p_4().into_any_element()
    })
    .into_any_element()
}
```

### ExpandableCard

```rust
fn expandable(_window: &mut Window, cx: &mut App) -> AnyElement {
    ExpandableCard::new("mfx-expand", "Order 1042")
        .subtitle("3 items, shipping tomorrow")
        .child(tile("Aluminium bracket x 12", cx))
        .child(tile("Spacer ring x 40", cx))
        .child(tile("Cover plate x 4", cx))
        .into_any_element()
}
```

### Carousel

```rust
fn carousel(_window: &mut Window, _cx: &mut App) -> AnyElement {
    div()
        .w(px(440.0))
        .child(
            Carousel::new("mfx-carousel", 4, |ix, _, cx| {
                let t = cx.theme();
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(t.series(ix).opacity(0.18))
                    .text_size(px(28.0))
                    .font_weight(FontWeight::BOLD)
                    .child(format!("Slide {}", ix + 1))
                    .into_any_element()
            })
            .autoplay(4.0),
        )
        .into_any_element()
}
```

### Carousel, several

```rust
fn carousel_many(window: &mut Window, cx: &mut App) -> AnyElement {
    let at = keyed("at", window, cx, || 0usize);
    let now = *at.read(cx);
    column()
        .w(px(480.0))
        .child(
            Carousel::new("mfx-many", 8, |ix, _, cx| {
                div()
                    .size_full()
                    .p_1()
                    .child(tile(format!("{}", ix + 1), cx).size_full())
                    .into_any_element()
            })
            .height(110.0)
            .per_view(3)
            .index(now)
            .on_change(move |to, _, cx| {
                let to = *to;
                update(&at, cx, |s| *s = to);
            }),
        )
        .child(label(format!("First shown: {}", now + 1), cx))
        .into_any_element()
}
```

### CompareSlider

```rust
fn compare(_window: &mut Window, cx: &mut App) -> AnyElement {
    let t = cx.theme().clone();
    let side = |name: &'static str, fill: Hsla| {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(fill)
            .text_size(px(22.0))
            .font_weight(FontWeight::BOLD)
            .child(name)
    };
    CompareSlider::new("mfx-compare")
        .before(side("Before the polish", t.surface_sunken))
        .after(side("After the polish", motion::mix(t.surface, t.accent, 0.3)))
        .into_any_element()
}
```

### Confetti

```rust
fn confetti(window: &mut Window, cx: &mut App) -> AnyElement {
    let fired = keyed("fired", window, cx, || 0usize);
    let count = *fired.read(cx);
    div()
        .flex()
        .justify_center()
        .py(px(60.0))
        .child(
            Confetti::new("mfx-confetti").fire(count).child(
                Button::new("mfx-confetti-fire")
                    .label("Celebrate")
                    .icon("party-popper")
                    .on_click(move |_, _, cx| update(&fired, cx, |n| *n += 1)),
            ),
        )
        .into_any_element()
}
```

### Particles

```rust
fn particles(_window: &mut Window, _cx: &mut App) -> AnyElement {
    Particles::new("mfx-particles")
        .child(
            div()
                .text_size(px(22.0))
                .font_weight(FontWeight::BOLD)
                .child("Move your pointer"),
        )
        .into_any_element()
}
```

### Meteors

```rust
fn meteors(_window: &mut Window, _cx: &mut App) -> AnyElement {
    Meteors::new("mfx-meteors")
        .child(
            div()
                .text_size(px(22.0))
                .font_weight(FontWeight::BOLD)
                .child("Meteor shower"),
        )
        .into_any_element()
}
```

### OrbitingIcons

```rust
fn orbit(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .justify_center()
        .child(
            OrbitingIcons::new("mfx-orbit")
                .ring(60.0, 12.0, &["mail", "bell", "star"])
                .ring(108.0, -20.0, &["cloud", "database", "cpu", "globe"]),
        )
        .into_any_element()
}
```

### AnimatedBeam

```rust
fn beam(_window: &mut Window, cx: &mut App) -> AnyElement {
    column()
        .child(
            AnimatedBeam::new("mfx-nodes")
                .node(0.08, 0.15, "github")
                .node(0.08, 0.5, "mail")
                .node(0.08, 0.85, "database")
                .node(0.5, 0.5, "sparkles")
                .node(0.92, 0.5, "user")
                .link(0, 3, -30.0)
                .link(1, 3, 0.0)
                .link(2, 3, 30.0)
                .link(3, 4, 0.0),
        )
        .child(label("Sources flow into the model, then on to you.", cx))
        .into_any_element()
}
```

### Magnetic

```rust
fn magnetic(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .child(Magnetic::new("mfx-magnet-a").child(Button::new("mfx-magnet-button").label("Come closer")))
        .child(
            Magnetic::new("mfx-magnet-b").strength(0.6).child(
                Button::new("mfx-magnet-icon")
                    .icon("heart")
                    .variant(ButtonVariant::Soft)
                    .size(Size::Lg)
                    .pill(),
            ),
        )
        .into_any_element()
}
```

### Lens

```rust
fn lens(_window: &mut Window, _cx: &mut App) -> AnyElement {
    Lens::new("mfx-lens", 360.0, 180.0, |scale, _, cx| {
        let t = cx.theme();
        let mut page = div().relative().size_full();
        for y in 0..6 {
            for x in 0..12 {
                page = page.child(
                    div()
                        .absolute()
                        .left(px((14.0 + x as f32 * 30.0) * scale))
                        .top(px((12.0 + y as f32 * 30.0) * scale))
                        .size(px(6.0 * scale))
                        .rounded_full()
                        .bg(t.series(x + y).opacity(0.6)),
                );
            }
        }
        page.child(
            div()
                .absolute()
                .left(px(70.0 * scale))
                .top(px(74.0 * scale))
                .whitespace_nowrap()
                .text_size(px(15.0 * scale))
                .font_weight(FontWeight::BOLD)
                .child("The details are in here"),
        )
        .into_any_element()
    })
    .into_any_element()
}
```
