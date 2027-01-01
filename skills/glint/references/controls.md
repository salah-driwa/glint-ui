# `glint::components::controls`

## API

### Switch

On and off; the knob stretches while it travels.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn checked(mut self, checked: bool) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn label_left(mut self) -> Self
pub fn size(mut self, size: Size) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self
```

### IconSwitch

A switch with an icon in the knob, sun and moon unless told otherwise.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn checked(mut self, checked: bool) -> Self
pub fn icons(mut self, off: impl Into<SharedString>, on: impl Into<SharedString>) -> Self
pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self
```

### Checkbox

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn checked(mut self, checked: bool) -> Self
pub fn label_left(mut self) -> Self
pub fn indeterminate(mut self, indeterminate: bool) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn description(mut self, text: impl Into<SharedString>) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self
```

### CheckboxGroup

A list of checkboxes, with an optional "select all" on top.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn option(mut self, label: impl Into<SharedString>) -> Self
pub fn option_with( mut self, label: impl Into<SharedString>, description: impl Into<SharedString>, ) -> Self
pub fn disabled_option(mut self, label: impl Into<SharedString>) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn label_left(mut self) -> Self
pub fn selected(mut self, selected: impl IntoIterator<Item = usize>) -> Self
pub fn select_all(mut self, label: impl Into<SharedString>) -> Self
pub fn on_change(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self
```

### RadioGroup

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn option(mut self, label: impl Into<SharedString>) -> Self
pub fn option_with( mut self, label: impl Into<SharedString>, description: impl Into<SharedString>, ) -> Self
pub fn disabled_option(mut self, label: impl Into<SharedString>) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn label_left(mut self) -> Self
pub fn selected(mut self, ix: usize) -> Self
pub fn horizontal(mut self) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### RadioCards

Radios as cards with an icon, a title and a line of text.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn card( mut self, icon: impl Into<SharedString>, title: impl Into<SharedString>, description: impl Into<SharedString>, ) -> Self
pub fn selected(mut self, ix: usize) -> Self
pub fn card_width(mut self, width: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### SegmentedControl

Equal tabs in a track, with a highlight that glides to the chosen one.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(mut self, label: impl Into<SharedString>) -> Self
pub fn icon_item(mut self, icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn selected(mut self, ix: usize) -> Self
pub fn item_width(mut self, width: f32) -> Self
pub fn pill(mut self) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### Slider

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn vertical(mut self) -> Self
pub fn logarithmic(mut self) -> Self
pub fn on_release(mut self, f: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self
pub fn value(mut self, value: f32) -> Self
pub fn range(mut self, min: f32, max: f32) -> Self
pub fn step(mut self, step: f32) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn on_change(mut self, f: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self
```

### RangeSlider

Two handles picking a low and a high value.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, low: f32, high: f32) -> Self
pub fn range(mut self, min: f32, max: f32) -> Self
pub fn step(mut self, step: f32) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&(f32, f32), &mut Window, &mut App) + 'static) -> Self
```

### ElasticSlider

A slider that stretches like rubber when dragged past its ends.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: f32) -> Self
pub fn range(mut self, min: f32, max: f32) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn icons(mut self, low: impl Into<SharedString>, high: impl Into<SharedString>) -> Self
pub fn on_change(mut self, f: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self
```

### AngleDial

Turn the knob round to pick an angle.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: f32) -> Self
pub fn size(mut self, size: f32) -> Self
pub fn step(mut self, step: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self
```

### Rating

Stars. Hover to preview, click to set, click the same star to clear.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: f32) -> Self
pub fn max(mut self, max: usize) -> Self
pub fn size(mut self, size: f32) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn on_change(mut self, f: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self
```

### EmojiRating

Five faces from angry to delighted; the value is 1 to 5.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: usize) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### Stepper

A number with minus and plus. Hold a button to keep going.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: i64) -> Self
pub fn range(mut self, min: i64, max: i64) -> Self
pub fn step(mut self, step: i64) -> Self
pub fn on_change(mut self, f: impl Fn(&i64, &mut Window, &mut App) + 'static) -> Self
```

### Chip

A small pill that can be picked, and removed.

```rust
pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn selected(mut self, selected: bool) -> Self
pub fn check(mut self, check: bool) -> Self
pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self
pub fn on_remove(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### Switch

```rust
fn switch(window: &mut Window, cx: &mut App) -> AnyElement {
    let on = keyed("on", window, cx, || true);
    let value = *on.read(cx);
    let flip = |id: &'static str| {
        let on = on.clone();
        Switch::new(id)
            .checked(value)
            .on_change(move |v, _, cx| update(&on, cx, |s| *s = *v))
    };
    column()
        .child(
            row()
                .gap(px(20.0))
                .child(flip("sm").size(Size::Sm))
                .child(flip("md"))
                .child(flip("lg").size(Size::Lg))
                .child(flip("ok").tone(Tone::Success)),
        )
        .child(
            row()
                .gap(px(20.0))
                .child(flip("labelled").label("Notifications"))
                .child(Switch::new("off").label("Disabled").disabled(true))
                .child(Switch::new("on-off").checked(true).disabled(true)),
        )
        .into_any_element()
}
```

### IconSwitch

```rust
fn icon_switch(window: &mut Window, cx: &mut App) -> AnyElement {
    let dark = keyed("dark", window, cx, || false);
    let sound = keyed("sound", window, cx, || true);
    let (a, b) = (*dark.read(cx), *sound.read(cx));
    row()
        .gap(px(20.0))
        .child(
            IconSwitch::new("theme")
                .checked(a)
                .on_change(move |v, _, cx| update(&dark, cx, |s| *s = *v)),
        )
        .child(
            IconSwitch::new("sound")
                .icons("volume-off", "volume-2")
                .checked(b)
                .on_change(move |v, _, cx| update(&sound, cx, |s| *s = *v)),
        )
        .into_any_element()
}
```

### Checkbox

```rust
fn checkbox(window: &mut Window, cx: &mut App) -> AnyElement {
    let on = keyed("on", window, cx, || true);
    let value = *on.read(cx);
    row()
        .items_start()
        .gap(px(24.0))
        .child(
            Checkbox::new("main")
                .label("Send me updates")
                .description("About once a month")
                .checked(value)
                .on_change(move |v, _, cx| update(&on, cx, |s| *s = *v)),
        )
        .child(Checkbox::new("mixed").label("Mixed").indeterminate(true))
        .child(Checkbox::new("off").label("Unchecked"))
        .child(
            Checkbox::new("disabled")
                .label("Disabled")
                .checked(true)
                .disabled(true),
        )
        .into_any_element()
}
```

### CheckboxGroup

```rust
fn checkbox_group(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("picked", window, cx, || vec![0usize]);
    let value = picked.read(cx).clone();
    CheckboxGroup::new("toppings")
        .select_all("All toppings")
        .option("Cheese")
        .option("Mushrooms")
        .option("Olives")
        .selected(value)
        .on_change(move |v, _, cx| update(&picked, cx, |s| *s = v.clone()))
        .into_any_element()
}
```

### RadioGroup

```rust
fn radio_group(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("picked", window, cx, || 0usize);
    let value = *picked.read(cx);
    let other = picked.clone();
    row()
        .items_start()
        .gap(px(48.0))
        .child(
            RadioGroup::new("plan")
                .option("Free")
                .option("Pro")
                .option("Team")
                .selected(value)
                .on_change(move |v, _, cx| update(&picked, cx, |s| *s = *v)),
        )
        .child(
            RadioGroup::new("inline")
                .horizontal()
                .option("Small")
                .option("Medium")
                .option("Large")
                .selected(value)
                .on_change(move |v, _, cx| update(&other, cx, |s| *s = *v)),
        )
        .into_any_element()
}
```

### RadioCards

```rust
fn radio_cards(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("picked", window, cx, || 1usize);
    let value = *picked.read(cx);
    RadioCards::new("deploy")
        .card("zap", "Instant", "Live in seconds")
        .card("cloud", "Managed", "We run it for you")
        .card("lock", "Private", "Inside your network")
        .selected(value)
        .on_change(move |v, _, cx| update(&picked, cx, |s| *s = *v))
        .into_any_element()
}
```

### SegmentedControl

```rust
fn segmented(window: &mut Window, cx: &mut App) -> AnyElement {
    let view = keyed("view", window, cx, || 0usize);
    let range = keyed("range", window, cx, || 2usize);
    let (a, b) = (*view.read(cx), *range.read(cx));
    column()
        .items_start()
        .child(
            SegmentedControl::new("view")
                .icon_item("layout-grid", "Grid")
                .icon_item("list", "List")
                .icon_item("calendar-days", "Calendar")
                .selected(a)
                .on_change(move |v, _, cx| update(&view, cx, |s| *s = *v)),
        )
        .child(
            SegmentedControl::new("range")
                .item("1D")
                .item("1W")
                .item("1M")
                .item("1Y")
                .item_width(56.0)
                .pill()
                .selected(b)
                .on_change(move |v, _, cx| update(&range, cx, |s| *s = *v)),
        )
        .into_any_element()
}
```

### Slider

```rust
fn slider(window: &mut Window, cx: &mut App) -> AnyElement {
    let volume = keyed("volume", window, cx, || 40.0f32);
    let value = *volume.read(cx);
    column()
        .pt(px(20.0))
        .gap(px(24.0))
        .child(
            row()
                .child(
                    Slider::new("volume")
                        .value(value)
                        .on_change(move |v, _, cx| update(&volume, cx, |s| *s = *v)),
                )
                .child(label(format!("{value:.0}"), cx)),
        )
        .child(Slider::new("disabled").value(60.0).disabled(true))
        .into_any_element()
}
```

### RangeSlider

```rust
fn range_slider(window: &mut Window, cx: &mut App) -> AnyElement {
    let price = keyed("price", window, cx, || (20.0f32, 70.0f32));
    let (low, high) = *price.read(cx);
    row()
        .pt(px(20.0))
        .child(
            RangeSlider::new("price")
                .value(low, high)
                .width(300.0)
                .on_change(move |v, _, cx| update(&price, cx, |s| *s = *v)),
        )
        .child(label(format!("{low:.0} to {high:.0}"), cx))
        .into_any_element()
}
```

### ElasticSlider

```rust
fn elastic(window: &mut Window, cx: &mut App) -> AnyElement {
    let volume = keyed("volume", window, cx, || 50.0f32);
    let value = *volume.read(cx);
    row()
        .child(
            ElasticSlider::new("volume")
                .value(value)
                .width(320.0)
                .on_change(move |v, _, cx| update(&volume, cx, |s| *s = *v)),
        )
        .child(label(format!("{value:.0}"), cx))
        .into_any_element()
}
```

### AngleDial

```rust
fn dial(window: &mut Window, cx: &mut App) -> AnyElement {
    let angle = keyed("angle", window, cx, || 45.0f32);
    let value = *angle.read(cx);
    let other = angle.clone();
    row()
        .gap(px(32.0))
        .child(
            AngleDial::new("free")
                .value(value)
                .on_change(move |v, _, cx| update(&angle, cx, |s| *s = *v)),
        )
        .child(
            AngleDial::new("steps")
                .value(value)
                .size(128.0)
                .step(15.0)
                .on_change(move |v, _, cx| update(&other, cx, |s| *s = *v)),
        )
        .into_any_element()
}
```

### Rating

```rust
fn rating(window: &mut Window, cx: &mut App) -> AnyElement {
    let stars = keyed("stars", window, cx, || 3.0f32);
    let value = *stars.read(cx);
    column()
        .child(
            Rating::new("pick")
                .value(value)
                .size(28.0)
                .on_change(move |v, _, cx| update(&stars, cx, |s| *s = *v)),
        )
        .child(
            row()
                .child(Rating::new("read").value(3.6).size(18.0))
                .child(label("3.6, read only", cx)),
        )
        .into_any_element()
}
```

### EmojiRating

```rust
fn emoji(window: &mut Window, cx: &mut App) -> AnyElement {
    let face = keyed("face", window, cx, || 0usize);
    let value = *face.read(cx);
    row()
        .child(
            EmojiRating::new("mood")
                .value(value)
                .on_change(move |v, _, cx| update(&face, cx, |s| *s = *v)),
        )
        .into_any_element()
}
```

### Stepper

```rust
fn stepper(window: &mut Window, cx: &mut App) -> AnyElement {
    let guests = keyed("guests", window, cx, || 2i64);
    let price = keyed("price", window, cx, || 50i64);
    let (a, b) = (*guests.read(cx), *price.read(cx));
    row()
        .gap(px(20.0))
        .child(
            Stepper::new("guests")
                .value(a)
                .range(0, 12)
                .on_change(move |v, _, cx| update(&guests, cx, |s| *s = *v)),
        )
        .child(
            Stepper::new("price")
                .value(b)
                .range(0, 500)
                .step(5)
                .on_change(move |v, _, cx| update(&price, cx, |s| *s = *v)),
        )
        .into_any_element()
}
```

### Chip

```rust
fn chips(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("picked", window, cx, || vec![true, false, false]);
    let tags = keyed("tags", window, cx, || vec!["rust", "gpui", "motion"]);
    let on = picked.read(cx).clone();
    let left = tags.read(cx).clone();
    let filters = ["Open now", "Free parking", "Pet friendly"];
    let icons = ["zap", "map-pin", "heart"];
    let mut pick = row();
    for (ix, name) in filters.into_iter().enumerate() {
        let picked = picked.clone();
        pick = pick.child(
            Chip::new(name, name)
                .icon(icons[ix])
                .selected(on[ix])
                .on_change(move |v, _, cx| update(&picked, cx, |s| s[ix] = *v)),
        );
    }
    let mut removable = row();
    for name in left {
        let tags = tags.clone();
        removable = removable.child(
            Chip::new(name, name).on_remove(move |_, cx| update(&tags, cx, |s| s.retain(|t| *t != name))),
        );
    }
    let reset = tags.clone();
    column()
        .child(pick)
        .child(
            removable.child(
                Chip::new("reset", "Reset tags")
                    .icon("rotate-ccw")
                    .on_change(move |_, _, cx| update(&reset, cx, |s| *s = vec!["rust", "gpui", "motion"])),
            ),
        )
        .into_any_element()
}
```

### Keyboard

```rust
fn keyboard(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = keyed("keys", window, cx, || (false, false, 0_usize, 40.0_f32, 3.0_f32));
    let (check, on, radio, level, stars) = *state.read(cx);
    let (a, b, c, d, e) = (
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
    );
    column()
        .child(
            Checkbox::new("k-check")
                .label("Space or enter ticks me")
                .checked(check)
                .on_change(move |v, _, cx| update(&a, cx, |s| s.0 = *v)),
        )
        .child(
            Switch::new("k-switch")
                .label("And flips me")
                .checked(on)
                .on_change(move |v, _, cx| update(&b, cx, |s| s.1 = *v)),
        )
        .child(
            RadioGroup::new("k-radio")
                .horizontal()
                .option("Arrows")
                .option("move")
                .option("me")
                .selected(radio)
                .on_change(move |v, _, cx| update(&c, cx, |s| s.2 = *v)),
        )
        .child(
            Slider::new("k-slider")
                .value(level)
                .on_change(move |v, _, cx| update(&d, cx, |s| s.3 = *v)),
        )
        .child(
            Rating::new("k-rating")
                .value(stars)
                .on_change(move |v, _, cx| update(&e, cx, |s| s.4 = *v)),
        )
        .into_any_element()
}
```

### Descriptions and sides

```rust
fn described(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(
            Switch::new("d-switch")
                .label("Sync")
                .description("Keeps your devices alike")
                .label_left(),
        )
        .child(Checkbox::new("d-check").label("Label first").label_left())
        .child(
            CheckboxGroup::new("d-group")
                .option_with("Email", "A weekly summary")
                .disabled_option("SMS, not available")
                .selected([0]),
        )
        .child(
            RadioGroup::new("d-radio")
                .option_with("Standard", "Arrives in five days")
                .disabled_option("Express, sold out")
                .selected(0),
        )
        .into_any_element()
}
```

### Slider options

```rust
fn slider_options(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = keyed("sliders", window, cx, || (60.0_f32, 1000.0_f32, 60.0_f32));
    let (volume, pitch, applied) = *state.read(cx);
    let (a, b, c) = (state.clone(), state.clone(), state.clone());
    row()
        .gap_8()
        .child(
            Slider::new("up")
                .vertical()
                .width(160.0)
                .value(volume)
                .on_change(move |v, _, cx| update(&a, cx, |s| s.0 = *v))
                .on_release(move |v, _, cx| update(&c, cx, |s| s.2 = *v)),
        )
        .child(
            column()
                .child(label(format!("Applied on release: {applied:.0}"), cx))
                .child(
                    Slider::new("hz")
                        .range(20.0, 20_000.0)
                        .logarithmic()
                        .value(pitch)
                        .on_change(move |v, _, cx| update(&b, cx, |s| s.1 = *v)),
                )
                .child(label(format!("{pitch:.0} Hz, logarithmic"), cx)),
        )
        .into_any_element()
}
```

### Settings search

```rust
fn settings_search(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = keyed("prefs", window, cx, || (false, 0_usize));
    let (compact, page) = *state.read(cx);
    let (toggle, reset, go) = (state.clone(), state.clone(), state.clone());
    Settings::new("prefs")
        .searchable()
        .selected(page)
        .on_select(move |p, _, cx| {
            let p = *p;
            update(&go, cx, |s| s.1 = p)
        })
        .page(
            "General",
            "settings",
            [
                SettingRow::new(
                    "Compact rows",
                    Switch::new("compact")
                        .checked(compact)
                        .on_change(move |v, _, cx| update(&toggle, cx, |s| s.0 = *v)),
                )
                .description("Fits more on the screen")
                .group("Appearance")
                .on_reset(compact, move |_, cx| update(&reset, cx, |s| s.0 = false)),
                SettingRow::new("Managed by your team", Switch::new("team"))
                    .group("Account")
                    .disabled(true),
            ],
        )
        .page(
            "Privacy",
            "lock",
            [SettingRow::new("Send crash reports", Switch::new("crash"))],
        )
        .into_any_element()
}
```
