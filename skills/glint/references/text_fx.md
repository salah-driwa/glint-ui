# `glint::components::text_fx`

## API

### Typewriter

Types one phrase, or types and deletes several in turn.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn text(mut self, text: impl Into<SharedString>) -> Self
pub fn speed(mut self, speed: f32) -> Self
pub fn pause(mut self, seconds: f32) -> Self
pub fn looping(mut self) -> Self
pub fn size(mut self, size: f32) -> Self
```

### TextGenerate

Words fade and rise into place one after another.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn word_delay(mut self, ms: u64) -> Self
pub fn size(mut self, size: f32) -> Self
```

### FlipWords

Cycles through words; the new one rises in letter by letter while the old one leaves upward.

```rust
pub fn new(id: impl Into<ElementId>, words: impl IntoIterator<Item = impl Into<SharedString>>) -> Self
pub fn interval(mut self, seconds: f32) -> Self
pub fn size(mut self, size: f32) -> Self
```

### NumberTicker

A number that counts to its value, and on to each new one.

```rust
pub fn new(id: impl Into<ElementId>, value: f32) -> Self
pub fn decimals(mut self, decimals: usize) -> Self
pub fn prefix(mut self, prefix: impl Into<SharedString>) -> Self
pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self
pub fn size(mut self, size: f32) -> Self
```

### RollingDigits

An odometer: each digit rolls to its new place.

```rust
pub fn new(id: impl Into<ElementId>, value: u64) -> Self
pub fn min_digits(mut self, digits: usize) -> Self
pub fn size(mut self, size: f32) -> Self
```

### SplitText

Letters rise into place one after another, with a small overshoot.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn step(mut self, ms: u64) -> Self
pub fn size(mut self, size: f32) -> Self
```

### GradientText

A gradient over the theme colours, optionally drifting.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn animated(mut self) -> Self
pub fn size(mut self, size: f32) -> Self
```

### ShinyText

Muted text with a band of light passing over it.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn period(mut self, seconds: f32) -> Self
pub fn size(mut self, size: f32) -> Self
```

### GlitchText

Short bursts of colour split and sliced, shifted lines.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn size(mut self, size: f32) -> Self
pub fn background(mut self, color: Hsla) -> Self
```

### DecryptedText

Scrambled characters settle into the text from left to right.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn duration(mut self, seconds: f32) -> Self
pub fn size(mut self, size: f32) -> Self
```

### WaveText

Letters bob in a travelling wave.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn amplitude(mut self, pixels: f32) -> Self
pub fn size(mut self, size: f32) -> Self
```

### MarkerHighlight

A marker stroke, or an underline, drawn across a short phrase.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn underline(mut self) -> Self
pub fn delay(mut self, ms: u64) -> Self
pub fn size(mut self, size: f32) -> Self
```

### SparklesText

Text with small sparkles twinkling around it.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn count(mut self, count: usize) -> Self
pub fn size(mut self, size: f32) -> Self
```

### SplitFlap

A departure board: each cell flips through the alphabet to its letter.

```rust
pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn cells(mut self, cells: usize) -> Self
pub fn size(mut self, size: f32) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### Typewriter

```rust
fn typewriter(window: &mut Window, cx: &mut App) -> AnyElement {
    replayable("typewriter", window, cx, |run| {
        column()
            .child(Typewriter::new(("tfx-type", run)).text("Native text, typed one letter at a time."))
            .child(
                Typewriter::new(("tfx-type-loop", run))
                    .text("Build dashboards.")
                    .text("Ship desktop apps.")
                    .text("Skip the webview.")
                    .looping(),
            )
            .into_any_element()
    })
}
```

### TextGenerate

```rust
fn generate(window: &mut Window, cx: &mut App) -> AnyElement {
    replayable("generate", window, cx, |run| {
        TextGenerate::new(
            ("tfx-generate", run),
            "Every word fades in and settles a few pixels upward, so a paragraph reads as if it were being written for you.",
        )
        .into_any_element()
    })
}
```

### FlipWords

```rust
fn flip_words(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .child(div().text_size(px(24.0)).child("Make it"))
        .child(FlipWords::new(
            "tfx-flip",
            ["faster", "smoother", "native", "yours"],
        ))
        .into_any_element()
}
```

### NumberTicker

```rust
fn ticker(window: &mut Window, cx: &mut App) -> AnyElement {
    let target = keyed("target", window, cx, || 12480.0f32);
    let value = *target.read(cx);
    column()
        .child(
            row()
                .gap_8()
                .child(NumberTicker::new("tfx-ticker-users", value))
                .child(
                    NumberTicker::new("tfx-ticker-money", value / 7.0)
                        .decimals(2)
                        .prefix("$"),
                )
                .child(NumberTicker::new("tfx-ticker-rate", value / 250.0).suffix("%")),
        )
        .child(
            row().child(
                Button::new("tfx-ticker-more")
                    .label("New value")
                    .size(Size::Sm)
                    .on_click(move |_, _, cx| update(&target, cx, |v| *v = (*v * 1.37) % 24000.0 + 500.0)),
            ),
        )
        .into_any_element()
}
```

### RollingDigits

```rust
fn rolling(window: &mut Window, cx: &mut App) -> AnyElement {
    let number = keyed("number", window, cx, || 4096u64);
    let value = *number.read(cx);
    column()
        .child(row().child(RollingDigits::new("tfx-rolling", value).min_digits(5).size(34.0)))
        .child(
            row()
                .child({
                    let number = number.clone();
                    Button::new("tfx-rolling-one")
                        .label("+1")
                        .size(Size::Sm)
                        .on_click(move |_, _, cx| update(&number, cx, |v| *v += 1))
                })
                .child(
                    Button::new("tfx-rolling-jump")
                        .label("+1,234")
                        .variant(ButtonVariant::Secondary)
                        .size(Size::Sm)
                        .on_click(move |_, _, cx| update(&number, cx, |v| *v += 1234)),
                ),
        )
        .into_any_element()
}
```

### SplitText

```rust
fn split(window: &mut Window, cx: &mut App) -> AnyElement {
    replayable("split", window, cx, |run| {
        SplitText::new(("tfx-split", run), "Hello, one letter after another").into_any_element()
    })
}
```

### GradientText

```rust
fn gradient(_window: &mut Window, _cx: &mut App) -> AnyElement {
    column()
        .child(GradientText::new("tfx-gradient", "A still gradient headline"))
        .child(GradientText::new("tfx-gradient-moving", "And one that drifts").animated())
        .into_any_element()
}
```

### ShinyText

```rust
fn shiny(_window: &mut Window, _cx: &mut App) -> AnyElement {
    ShinyText::new("tfx-shiny", "Thinking about your question...").into_any_element()
}
```

### GlitchText

```rust
fn glitch(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .child(GlitchText::new("tfx-glitch", "SYSTEM FAULT"))
        .into_any_element()
}
```

### DecryptedText

```rust
fn decrypted(window: &mut Window, cx: &mut App) -> AnyElement {
    replayable("decrypted", window, cx, |run| {
        DecryptedText::new(("tfx-decrypted", run), "Access granted. Welcome back, operator.")
            .into_any_element()
    })
}
```

### WaveText

```rust
fn wave(_window: &mut Window, _cx: &mut App) -> AnyElement {
    WaveText::new("tfx-wave", "Riding the wave").into_any_element()
}
```

### MarkerHighlight

```rust
fn marker(window: &mut Window, cx: &mut App) -> AnyElement {
    replayable("marker", window, cx, |run| {
        row()
            .text_size(px(18.0))
            .child("Ship the")
            .child(MarkerHighlight::new(("tfx-marker", run), "important part"))
            .child("first, then")
            .child(
                MarkerHighlight::new(("tfx-underline", run), "polish it")
                    .underline()
                    .tone(Tone::Success)
                    .delay(600),
            )
            .into_any_element()
    })
}
```

### SparklesText

```rust
fn sparkles(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .child(SparklesText::new("tfx-sparkles", "Brand new"))
        .into_any_element()
}
```

### SplitFlap

```rust
fn split_flap(window: &mut Window, cx: &mut App) -> AnyElement {
    const CITIES: [&str; 4] = ["TUNIS 09:40", "OSLO 11:05", "KYOTO 13:30", "LIMA 18:55"];
    let city = keyed("city", window, cx, || 0usize);
    let index = *city.read(cx);
    column()
        .child(SplitFlap::new("tfx-flap", CITIES[index % CITIES.len()]).cells(11))
        .child(
            row().child(
                Button::new("tfx-flap-next")
                    .label("Next departure")
                    .size(Size::Sm)
                    .on_click(move |_, _, cx| update(&city, cx, |c| *c += 1)),
            ),
        )
        .into_any_element()
}
```
