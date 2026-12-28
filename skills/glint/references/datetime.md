# `glint::components::datetime`

## API

### Date

A day in the Gregorian calendar. Ordering is chronological.

```rust
pub fn new(year: i32, month: u32, day: u32) -> Self
pub fn is_leap(year: i32) -> bool
pub fn days_in(year: i32, month: u32) -> u32
pub fn to_days(self) -> i64
pub fn from_days(days: i64) -> Self
pub fn today(utc_offset_minutes: i32) -> Self
pub fn weekday(self) -> usize
pub fn add_days(self, days: i64) -> Self
pub fn add_months(self, months: i32) -> Self
pub fn format(self) -> String
pub fn format_as(self, pattern: &str) -> String
```

### Time

A time of day to the minute.

```rust
pub fn new(hour: u32, minute: u32) -> Self
pub fn format(self) -> String
```

### DateRange

A span picked in two clicks.

```rust
pub fn pick(self, date: Date) -> Self
pub fn format(self) -> String
```

### Calendar

A month of days, for one date or a range.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn first_weekday(mut self, weekday: usize) -> Self
pub fn today(mut self, date: Date) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn disabled_date(mut self, matcher: impl Fn(Date) -> bool + 'static) -> Self
pub fn selected(mut self, date: Option<Date>) -> Self
pub fn range(mut self, range: DateRange) -> Self
pub fn min(mut self, date: Date) -> Self
pub fn max(mut self, date: Date) -> Self
pub fn months(mut self, months: usize) -> Self
pub fn marks(mut self, marks: impl Into<Vec<Date>>) -> Self
pub fn bare(mut self) -> Self
pub fn on_select(mut self, f: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self
pub fn on_range(mut self, f: impl Fn(&DateRange, &mut Window, &mut App) + 'static) -> Self
```

### DatePicker

A field that opens a calendar.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: Option<Date>) -> Self
pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn min(mut self, date: Date) -> Self
pub fn max(mut self, date: Date) -> Self
pub fn first_weekday(mut self, weekday: usize) -> Self
pub fn today(mut self, date: Date) -> Self
pub fn disabled_date(mut self, matcher: impl Fn(Date) -> bool + 'static) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn date_format(mut self, pattern: impl Into<SharedString>) -> Self
pub fn preset(mut self, label: impl Into<SharedString>, date: Date) -> Self
pub fn on_change(mut self, f: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self
pub fn on_clear(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
```

### DateRangePicker

A field that opens a two-month calendar and picks a span.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: DateRange) -> Self
pub fn width(mut self, width: f32) -> Self
pub fn min(mut self, date: Date) -> Self
pub fn max(mut self, date: Date) -> Self
pub fn first_weekday(mut self, weekday: usize) -> Self
pub fn today(mut self, date: Date) -> Self
pub fn disabled_date(mut self, matcher: impl Fn(Date) -> bool + 'static) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn clearable(mut self) -> Self
pub fn date_format(mut self, pattern: impl Into<SharedString>) -> Self
pub fn preset(mut self, label: impl Into<SharedString>, range: DateRange) -> Self
pub fn on_change(mut self, f: impl Fn(&DateRange, &mut Window, &mut App) + 'static) -> Self
```

### MonthPicker

Twelve months under a year switcher. Values are `(year, month)`.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: Option<(i32, u32)>) -> Self
pub fn on_change(mut self, f: impl Fn(&(i32, u32), &mut Window, &mut App) + 'static) -> Self
```

### YearPicker

Twelve years at a time.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: Option<i32>) -> Self
pub fn on_change(mut self, f: impl Fn(&i32, &mut Window, &mut App) + 'static) -> Self
```

### TimePicker

Hour and minute wheels: scroll them or click a number.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn hour12(mut self) -> Self
pub fn seconds(mut self, second: u32) -> Self
pub fn on_second_change(mut self, f: impl Fn(&u32, &mut Window, &mut App) + 'static) -> Self
pub fn value(mut self, value: Time) -> Self
pub fn minute_step(mut self, step: u32) -> Self
pub fn on_change(mut self, f: impl Fn(&Time, &mut Window, &mut App) + 'static) -> Self
```

### TimeField

A time typed part by part: left and right move, up and down step, digits type, and `a` or `p` pick the half of a 12-hour clock.

```rust
pub fn new(id: impl Into<ElementId>, value: Time) -> Self
pub fn hour12(mut self) -> Self
pub fn seconds(mut self, second: u32) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn on_change(mut self, f: impl Fn(&Time, &mut Window, &mut App) + 'static) -> Self
pub fn on_second_change(mut self, f: impl Fn(&u32, &mut Window, &mut App) + 'static) -> Self
```

### DateTimeField

Day, month, year, hour and minute, each edited with the arrows or by typing.

```rust
pub fn new(id: impl Into<ElementId>, date: Date, time: Time) -> Self
pub fn on_change(mut self, f: impl Fn(&(Date, Time), &mut Window, &mut App) + 'static) -> Self
```

### MiniCalendar

One week, with a highlight that glides to the chosen day.

```rust
pub fn new(id: impl Into<ElementId>, selected: Date) -> Self
pub fn marks(mut self, marks: impl Into<Vec<Date>>) -> Self
pub fn on_select(mut self, f: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self
```

### ActivityHeatmap

A year of daily counts as shaded squares, one column a week.

```rust
pub fn new(id: impl Into<ElementId>, end: Date, values: impl Into<Vec<u32>>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
pub fn unit(mut self, unit: impl Into<SharedString>) -> Self
```

### AgendaItem

One thing on the agenda.

```rust
pub fn new(date: Date, time: Time, title: impl Into<SharedString>) -> Self
pub fn detail(mut self, detail: impl Into<SharedString>) -> Self
pub fn tone(mut self, tone: Tone) -> Self
```

### AgendaList

Upcoming items grouped by day, in date order.

```rust
pub fn new(id: impl Into<ElementId>, items: impl Into<Vec<AgendaItem>>) -> Self
pub fn on_click(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### Countdown

Days, hours, minutes and seconds left, each digit dropping in as it changes.

```rust
pub fn new(id: impl Into<ElementId>, target: SystemTime) -> Self
```

### Clock

An analog face, or digits.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn utc_offset(mut self, minutes: i32) -> Self
pub fn diameter(mut self, diameter: f32) -> Self
pub fn digital(mut self, digital: bool) -> Self
pub fn seconds(mut self, seconds: bool) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### Calendar

```rust
fn calendar(window: &mut Window, cx: &mut App) -> AnyElement {
    let today = Date::today(0);
    let picked = keyed("picked", window, cx, || Some(today));
    let value = *picked.read(cx);
    row()
        .items_start()
        .child(
            Calendar::new("dt-calendar")
                .selected(value)
                .marks(vec![today.add_days(2), today.add_days(5), today.add_days(11)])
                .min(today.add_days(-40))
                .on_select(move |d, _, cx| update(&picked, cx, |p| *p = Some(*d))),
        )
        .child(label(value.map(Date::format).unwrap_or_default(), cx))
        .into_any_element()
}
```

### DatePicker

```rust
fn date_picker(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("picked", window, cx, || None::<Date>);
    let value = *picked.read(cx);
    row()
        .child(
            DatePicker::new("dt-date")
                .value(value)
                .on_change(move |d, _, cx| update(&picked, cx, |p| *p = Some(*d))),
        )
        .into_any_element()
}
```

### DateRangePicker

```rust
fn range_picker(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("range", window, cx, DateRange::default);
    let value = *picked.read(cx);
    row()
        .child(
            DateRangePicker::new("dt-range")
                .value(value)
                .on_change(move |r, _, cx| update(&picked, cx, |p| *p = *r)),
        )
        .into_any_element()
}
```

### MonthPicker

```rust
fn month_picker(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("month", window, cx, || None::<(i32, u32)>);
    let value = *picked.read(cx);
    row()
        .child(
            MonthPicker::new("dt-month")
                .value(value)
                .on_change(move |m, _, cx| update(&picked, cx, |p| *p = Some(*m))),
        )
        .into_any_element()
}
```

### YearPicker

```rust
fn year_picker(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("year", window, cx, || None::<i32>);
    let value = *picked.read(cx);
    row()
        .child(
            YearPicker::new("dt-year")
                .value(value)
                .on_change(move |y, _, cx| update(&picked, cx, |p| *p = Some(*y))),
        )
        .into_any_element()
}
```

### TimePicker

```rust
fn time_picker(window: &mut Window, cx: &mut App) -> AnyElement {
    let time = keyed("time", window, cx, || Time::new(9, 30));
    let value = *time.read(cx);
    row()
        .child(
            TimePicker::new("dt-time")
                .value(value)
                .minute_step(5)
                .on_change(move |v, _, cx| update(&time, cx, |t| *t = *v)),
        )
        .child(label(value.format(), cx))
        .into_any_element()
}
```

### DateTimeField

```rust
fn field(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = keyed("field", window, cx, || (Date::today(0), Time::new(14, 0)));
    let (date, time) = *state.read(cx);
    row()
        .child(
            DateTimeField::new("dt-field", date, time)
                .on_change(move |v, _, cx| update(&state, cx, |s| *s = *v)),
        )
        .into_any_element()
}
```

### MiniCalendar

```rust
fn mini(window: &mut Window, cx: &mut App) -> AnyElement {
    let today = Date::today(0);
    let picked = keyed("mini", window, cx, || today);
    let value = *picked.read(cx);
    row()
        .child(
            MiniCalendar::new("dt-mini", value)
                .marks(vec![today, today.add_days(3)])
                .on_select(move |d, _, cx| update(&picked, cx, |p| *p = *d)),
        )
        .into_any_element()
}
```

### ActivityHeatmap

```rust
fn heatmap(_: &mut Window, _: &mut App) -> AnyElement {
    // Made-up but steady counts.
    let values: Vec<u32> = (0..364u32)
        .map(|i| {
            let noise = i.wrapping_mul(2_654_435_761) >> 27;
            if noise < 11 { 0 } else { noise - 10 }
        })
        .collect();
    div()
        .child(ActivityHeatmap::new("dt-heat", Date::today(0), values))
        .into_any_element()
}
```

### AgendaList

```rust
fn agenda(_: &mut Window, _: &mut App) -> AnyElement {
    let today = Date::today(0);
    let items = vec![
        AgendaItem::new(today, Time::new(9, 30), "Stand up").detail("Team room"),
        AgendaItem::new(today, Time::new(14, 0), "Design review").tone(Tone::Info),
        AgendaItem::new(today.add_days(1), Time::new(11, 0), "Release").tone(Tone::Success),
        AgendaItem::new(today.add_days(4), Time::new(16, 30), "Invoices due").tone(Tone::Warning),
    ];
    column()
        .w(px(420.0))
        .child(AgendaList::new("dt-agenda", items))
        .into_any_element()
}
```

### Countdown

```rust
fn countdown(window: &mut Window, cx: &mut App) -> AnyElement {
    let target = keyed("target", window, cx, || {
        SystemTime::now() + Duration::from_secs(2 * 86_400 + 5 * 3600 + 90)
    });
    let target = *target.read(cx);
    row()
        .child(Countdown::new("dt-countdown", target))
        .into_any_element()
}
```

### Clock

```rust
fn clock(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .gap_8()
        .child(Clock::new("dt-analog"))
        .child(Clock::new("dt-digital").digital(true))
        .into_any_element()
}
```

### Picker options

```rust
fn picker_options(window: &mut Window, cx: &mut App) -> AnyElement {
    let today = Date::today(0);
    let date = keyed("opt-picked", window, cx, || None::<Date>);
    let range = keyed("opt-span", window, cx, DateRange::default);
    let (value, span) = (*date.read(cx), *range.read(cx));
    let clear = date.clone();
    let last = |days: i64| DateRange {
        start: Some(today.add_days(1 - days)),
        end: Some(today),
    };
    row()
        .child(
            DatePicker::new("opt-date")
                .value(value)
                .date_format("dd/MM/yyyy")
                .first_weekday(6)
                .disabled_date(|d| d.weekday() >= 5)
                .preset("Today", today)
                .preset("In a week", today.add_days(7))
                .on_change(move |d, _, cx| update(&date, cx, |s| *s = Some(*d)))
                .on_clear(move |_, cx| update(&clear, cx, |s| *s = None)),
        )
        .child(
            DateRangePicker::new("opt-range")
                .value(span)
                .clearable()
                .preset("Last 7 days", last(7))
                .preset("Last 30 days", last(30))
                .on_change(move |r, _, cx| update(&range, cx, |s| *s = *r)),
        )
        .child(DatePicker::new("opt-off").placeholder("Disabled").disabled(true))
        .into_any_element()
}
```

### TimeField

```rust
fn time_field(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = keyed("tf", window, cx, || (Time::new(15, 45), 30_u32));
    let (time, second) = *state.read(cx);
    let (a, b) = (state.clone(), state.clone());
    row()
        .child(
            TimeField::new("tf-12", time)
                .hour12()
                .seconds(second)
                .on_change(move |v, _, cx| update(&a, cx, |s| s.0 = *v))
                .on_second_change(move |v, _, cx| update(&b, cx, |s| s.1 = *v)),
        )
        .child(label(format!("{}:{second:02}", time.format()), cx))
        .child(TimeField::new("tf-off", time).disabled(true))
        .into_any_element()
}
```

### TimePicker 12-hour

```rust
fn time_picker_12(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = keyed("tp", window, cx, || (Time::new(21, 15), 0_u32));
    let (time, second) = *state.read(cx);
    let (a, b) = (state.clone(), state.clone());
    row()
        .child(
            TimePicker::new("tp-12")
                .hour12()
                .value(time)
                .seconds(second)
                .on_change(move |v, _, cx| update(&a, cx, |s| s.0 = *v))
                .on_second_change(move |v, _, cx| update(&b, cx, |s| s.1 = *v)),
        )
        .child(label(format!("{}:{second:02}", time.format()), cx))
        .into_any_element()
}
```
