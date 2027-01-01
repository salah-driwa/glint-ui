# `glint::components::feedback`

## API

### AlertVariant

```rust
AlertVariant::{Soft, Solid, Outline, Accent}
```

### Alert

A boxed message with an icon, optionally dismissible.

```rust
pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn variant(mut self, variant: AlertVariant) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn compact(mut self, compact: bool) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn action(mut self, action: impl IntoElement) -> Self
pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### Callout

A quieter note set into running text, with a coloured spine.

```rust
pub fn new(tone: Tone) -> Self
pub fn animated(mut self, id: impl Into<ElementId>) -> Self
pub fn motion(mut self, id: impl Into<ElementId>, motion: Motion) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
```

### Progress

A bar from 0 to 1 that springs to its value. Can be striped or indeterminate.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: f32) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn show_value(mut self, show: bool) -> Self
pub fn striped(mut self, striped: bool) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn thickness(mut self, thickness: f32) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn indeterminate(mut self, indeterminate: bool) -> Self
```

### RingProgress

A circular progress ring.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn indeterminate(mut self) -> Self
pub fn value(mut self, value: f32) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn diameter(mut self, diameter: f32) -> Self
pub fn thickness(mut self, thickness: f32) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn track(mut self, track: bool) -> Self
pub fn motion(mut self, motion: Motion) -> Self
```

### SemiCircleProgress

Half a ring, for dashboards.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: f32) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn thickness(mut self, thickness: f32) -> Self
pub fn motion(mut self, motion: Motion) -> Self
```

### Meter

A row of segments that light up; the colour changes past the thresholds.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: f32) -> Self
pub fn segments(mut self, segments: usize) -> Self
pub fn thresholds(mut self, warn: f32, danger: f32) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn gap(mut self, gap: f32) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn motion(mut self, motion: Motion) -> Self
```

### SpinnerKind

```rust
SpinnerKind::{Ring, Dots, Bars, Pulse, Orbit}
```

### Spinner

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn kind(mut self, kind: SpinnerKind) -> Self
pub fn diameter(mut self, diameter: f32) -> Self
pub fn color(mut self, color: Hsla) -> Self
```

### Skeleton

A placeholder shape with a light sweeping over it.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn radius(mut self, radius: f32) -> Self
pub fn circle(mut self, diameter: f32) -> Self
```

### LoadingOverlay

Dims its children and blocks them while `loading`.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn loading(mut self, loading: bool) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
```

### EmptyState

Nothing here yet, and what to do about it.

```rust
pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self
pub fn bordered(mut self, bordered: bool) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn action(mut self, action: impl IntoElement) -> Self
```

### ResultView

The outcome of an action, with a mark that draws itself. Change the id to replay.

```rust
pub fn new(id: impl Into<ElementId>, tone: Tone, title: impl Into<SharedString>) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn action(mut self, action: impl IntoElement) -> Self
pub fn diameter(mut self, diameter: f32) -> Self
pub fn motion(mut self, motion: Motion) -> Self
```

### MultiStepLoader

A list of stages that scrolls as they complete. Set `current` to the one in progress; a value equal to the number of steps means all are done.

```rust
pub fn new<T: Into<SharedString>>(id: impl Into<ElementId>, steps: impl IntoIterator<Item = T>) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn current(mut self, current: usize) -> Self
```

### StatusDot

A small dot, with a ripple while something is live.

```rust
pub fn new(id: impl Into<ElementId>, tone: Tone) -> Self
pub fn pulse(mut self, pulse: bool) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
```

### LiquidGauge

A round vessel filled to `value` with a moving wave.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: f32) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn diameter(mut self, diameter: f32) -> Self
pub fn motion(mut self, motion: Motion) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### Alert

```rust
fn alert(window: &mut Window, cx: &mut App) -> AnyElement {
    let (variant, variants) = choice("variant", ["Soft", "Solid", "Outline", "Accent"], 0, window, cx);
    let variant = [
        AlertVariant::Soft,
        AlertVariant::Solid,
        AlertVariant::Outline,
        AlertVariant::Accent,
    ][variant];
    let (compact, compacts) = toggle("compact", "Compact", false, window, cx);
    let (motion, motions) = arrival(window, cx);
    let shown = keyed("shown", window, cx, || true);
    let visible = *shown.read(cx);
    let (hide, show) = (shown.clone(), shown);
    let styled = move |alert: Alert| alert.variant(variant).compact(compact).motion(motion);
    column()
        .child(row().child(variants).child(compacts))
        .child(motions)
        .child(styled(
            Alert::new("fb-info", "A new version is ready").description("Restart to update."),
        ))
        .child(styled(
            Alert::new("fb-ok", "Payment received").tone(Tone::Success),
        ))
        .child(styled(
            Alert::new("fb-warn", "Storage almost full").tone(Tone::Warning),
        ))
        .map(|d| {
            if visible {
                d.child(styled(
                    Alert::new("fb-bad", "Upload failed")
                        .tone(Tone::Danger)
                        .description("The connection dropped.")
                        .on_close(move |_, cx| update(&hide, cx, |s| *s = false)),
                ))
            } else {
                d.child(
                    Button::new("fb-again")
                        .label("Show again")
                        .variant(ButtonVariant::Soft)
                        .on_click(move |_, _, cx| update(&show, cx, |s| *s = true)),
                )
            }
        })
        .into_any_element()
}
```

### Callout

```rust
fn callout(window: &mut Window, cx: &mut App) -> AnyElement {
    let (motion, motions) = arrival(window, cx);
    column()
        .child(motions)
        .child(
            Callout::new(Tone::Info)
                .motion("fb-note", motion)
                .title("Good to know")
                .child("Callouts sit inside long text without shouting."),
        )
        .child(
            Callout::new(Tone::Warning)
                .motion("fb-care", motion)
                .title("Careful")
                .child("This setting applies to every project."),
        )
        .into_any_element()
}
```

### Progress

```rust
fn progress(window: &mut Window, cx: &mut App) -> AnyElement {
    let (tone, tones) = choice("tone", TONE_NAMES, 0, window, cx);
    let (size, sizes) = choice("size", SIZE_NAMES, 1, window, cx);
    let (striped, stripes) = toggle("striped", "Striped", false, window, cx);
    let (square, squares) = toggle("square", "Square ends", false, window, cx);
    let (motion, motions) = arrival(window, cx);
    let (value, buttons) = stepper(window, cx);
    let styled = move |bar: Progress| {
        let bar = bar
            .tone(TONES[tone])
            .size(SIZES[size])
            .striped(striped)
            .motion(motion);
        if square { bar.radius(2.0) } else { bar }
    };
    column()
        .child(row().child(tones).child(sizes))
        .child(row().child(stripes).child(squares))
        .child(motions)
        .child(styled(
            Progress::new("fb-p1")
                .value(value)
                .label("Uploading")
                .show_value(true),
        ))
        .child(styled(Progress::new("fb-p3").indeterminate(true)))
        .child(buttons)
        .into_any_element()
}
```

### RingProgress

```rust
fn ring(window: &mut Window, cx: &mut App) -> AnyElement {
    let (tone, tones) = choice("tone", TONE_NAMES, 0, window, cx);
    let (weight, weights) = choice("weight", ["Thin", "Medium", "Thick"], 1, window, cx);
    let (track, tracks) = toggle("track", "Track", true, window, cx);
    let (motion, motions) = arrival(window, cx);
    let (value, buttons) = stepper(window, cx);
    let thickness = [5.0, 9.0, 16.0][weight];
    let styled = move |ring: RingProgress| {
        ring.tone(TONES[tone])
            .thickness(thickness)
            .track(track)
            .motion(motion)
    };
    column()
        .child(row().child(tones).child(weights).child(tracks))
        .child(motions)
        .child(
            row()
                .child(styled(RingProgress::new("fb-r1").value(value).label("done")))
                .child(styled(RingProgress::new("fb-r2").value(value).diameter(130.0)))
                .child(styled(RingProgress::new("fb-r3").indeterminate().label("busy"))),
        )
        .child(buttons)
        .into_any_element()
}
```

### SemiCircleProgress

```rust
fn semi(window: &mut Window, cx: &mut App) -> AnyElement {
    let (tone, tones) = choice("tone", TONE_NAMES, 0, window, cx);
    let (weight, weights) = choice("weight", ["Thin", "Medium", "Thick"], 1, window, cx);
    let (motion, motions) = arrival(window, cx);
    let (value, buttons) = stepper(window, cx);
    column()
        .child(row().child(tones).child(weights))
        .child(motions)
        .child(
            SemiCircleProgress::new("fb-semi")
                .value(value)
                .tone(TONES[tone])
                .thickness([8.0, 14.0, 24.0][weight])
                .motion(motion)
                .label("of quota"),
        )
        .child(buttons)
        .into_any_element()
}
```

### Meter

```rust
fn meter(window: &mut Window, cx: &mut App) -> AnyElement {
    let (count, counts) = choice("count", ["12", "24", "48"], 1, window, cx);
    let (gap, gaps) = choice("gap", ["No gap", "Tight", "Airy"], 1, window, cx);
    let (single, singles) = toggle("single", "One colour", false, window, cx);
    let (motion, motions) = arrival(window, cx);
    let (value, buttons) = stepper(window, cx);
    let meter = Meter::new("fb-meter")
        .value(value)
        .segments([12, 24, 48][count])
        .gap([0.0, 3.0, 6.0][gap])
        .motion(motion)
        .label("Disk usage");
    column()
        .child(row().child(counts).child(gaps).child(singles))
        .child(motions)
        .child(if single { meter.tone(Tone::Accent) } else { meter })
        .child(buttons)
        .into_any_element()
}
```

### Spinner

```rust
fn spinners(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .gap_8()
        .child(Spinner::new("fb-s1").diameter(32.0))
        .child(Spinner::new("fb-s2").kind(SpinnerKind::Dots).diameter(32.0))
        .child(Spinner::new("fb-s3").kind(SpinnerKind::Bars).diameter(28.0))
        .child(Spinner::new("fb-s4").kind(SpinnerKind::Pulse).diameter(36.0))
        .child(Spinner::new("fb-s5").kind(SpinnerKind::Orbit).diameter(36.0))
        .into_any_element()
}
```

### Skeleton

```rust
fn skeleton(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(Skeleton::new("fb-k1").circle(44.0))
        .child(
            column()
                .w(px(320.0))
                .child(Skeleton::new("fb-k2").width(180.0))
                .child(Skeleton::new("fb-k3"))
                .child(Skeleton::new("fb-k4").width(250.0)),
        )
        .into_any_element()
}
```

### LoadingOverlay

```rust
fn overlay(window: &mut Window, cx: &mut App) -> AnyElement {
    let loading = keyed("loading", window, cx, || true);
    let on = *loading.read(cx);
    column()
        .child(
            LoadingOverlay::new("fb-overlay")
                .loading(on)
                .label("Fetching")
                .child(
                    column()
                        .p_6()
                        .h(px(140.0))
                        .child("Monthly report")
                        .child("Revenue is up twelve percent."),
                ),
        )
        .child(
            row().child(
                Button::new("fb-toggle")
                    .label(if on { "Stop loading" } else { "Load" })
                    .on_click(move |_, _, cx| update(&loading, cx, |l| *l = !*l)),
            ),
        )
        .into_any_element()
}
```

### EmptyState

```rust
fn empty(window: &mut Window, cx: &mut App) -> AnyElement {
    let (tone, tones) = choice("tone", TONE_NAMES, 0, window, cx);
    let (size, sizes) = choice("size", SIZE_NAMES, 1, window, cx);
    let (bordered, borders) = toggle("bordered", "Bordered", true, window, cx);
    let (motion, motions) = arrival(window, cx);
    column()
        .child(row().child(tones).child(sizes).child(borders))
        .child(motions)
        .child(
            EmptyState::new("fb-empty", "No projects yet")
                .icon("folder-plus")
                .tone(TONES[tone])
                .size(SIZES[size])
                .bordered(bordered)
                .motion(motion)
                .description("Create one to get started.")
                .action(Button::new("fb-create").label("New project").icon("plus")),
        )
        .into_any_element()
}
```

### Result

```rust
fn result(window: &mut Window, cx: &mut App) -> AnyElement {
    let (motion, motions) = arrival(window, cx);
    let marks = [
        (Tone::Success, "Done"),
        (Tone::Danger, "Failed"),
        (Tone::Warning, "Check this"),
        (Tone::Info, "For your information"),
    ];
    let mut line = row().justify_around();
    for (i, (tone, title)) in marks.into_iter().enumerate() {
        let id = SharedString::from(format!("fb-result-{i}"));
        line = line.child(ResultView::new(id, tone, title).motion(motion));
    }
    column().child(motions).child(line).into_any_element()
}
```

### MultiStepLoader

```rust
fn steps(window: &mut Window, cx: &mut App) -> AnyElement {
    let (motion, motions) = arrival(window, cx);
    let step = keyed("step", window, cx, || 1usize);
    let current = *step.read(cx);
    let names = [
        "Reading files",
        "Installing packages",
        "Compiling",
        "Running tests",
        "Packaging",
        "Publishing",
    ];
    column()
        .child(motions)
        .child(
            MultiStepLoader::new("fb-steps", names)
                .current(current)
                .motion(motion),
        )
        .child(
            row().child(
                Button::new("fb-next")
                    .label(if current >= names.len() {
                        "Restart"
                    } else {
                        "Next step"
                    })
                    .on_click(move |_, _, cx| {
                        update(&step, cx, |s| *s = if *s >= names.len() { 0 } else { *s + 1 })
                    }),
            ),
        )
        .into_any_element()
}
```

### StatusDot

```rust
fn status(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .gap_6()
        .child(StatusDot::new("fb-d1", Tone::Success).pulse(true).label("Online"))
        .child(StatusDot::new("fb-d2", Tone::Warning).label("Away"))
        .child(StatusDot::new("fb-d3", Tone::Danger).pulse(true).label("Down"))
        .child(StatusDot::new("fb-d4", Tone::Neutral).label("Offline"))
        .into_any_element()
}
```

### LiquidGauge

```rust
fn liquid(window: &mut Window, cx: &mut App) -> AnyElement {
    let (tone, tones) = choice("tone", TONE_NAMES, 4, window, cx);
    let (motion, motions) = arrival(window, cx);
    let (value, buttons) = stepper(window, cx);
    column()
        .child(tones)
        .child(motions)
        .child(
            row()
                .child(
                    LiquidGauge::new("fb-l1")
                        .value(value)
                        .tone(TONES[tone])
                        .motion(motion),
                )
                .child(
                    LiquidGauge::new("fb-l2")
                        .value(value)
                        .tone(TONES[tone])
                        .diameter(160.0)
                        .motion(motion),
                ),
        )
        .child(buttons)
        .into_any_element()
}
```

### Screen skeletons

```rust
fn screen_skeletons(window: &mut Window, cx: &mut App) -> AnyElement {
    let (kind, kinds) = choice("screen", ["Cards", "Rows", "Posts", "Profile", "Stats", "Table"], 0, window, cx);
    let screen = match kind {
        0 => skeletons::cards(2, 240.0),
        1 => skeletons::rows(3),
        2 => skeletons::posts(1, 360.0),
        3 => skeletons::profile(2),
        4 => skeletons::stats(3),
        _ => skeletons::table(5),
    };
    column().w_full().child(row().child(kinds)).child(screen).into_any_element()
}
```

### Load

```rust
fn load_states(window: &mut Window, cx: &mut App) -> AnyElement {
    let (state, states) = choice("load", ["Loading", "Ready", "Failed", "Empty"], 0, window, cx);
    let load: Load<&str> = match state {
        0 => Load::Loading,
        2 => Load::Failed("The server did not answer.".into()),
        _ => Load::Ready(if state == 1 { "Three new messages." } else { "" }),
    };
    let view = load.view(
        || skeletons::rows(2),
        |text| match *text {
            "" => nothing("No messages", "New ones appear here."),
            text => div().child(text).into_any_element(),
        },
    );
    column().w_full().child(row().child(states)).child(view).into_any_element()
}
```

### Web pictures

```rust
fn web_pictures(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(web_picture(&art_url(7, 320, 180), 240.0, 135.0, 12.0))
        .child(web_picture("https://example.invalid/missing.png", 135.0, 135.0, 12.0))
        .into_any_element()
}
```
