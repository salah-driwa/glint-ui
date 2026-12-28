use std::time::Duration;
use web_time::SystemTime;

use glint::{
    components::datetime::*,
    prelude::*,
    state::{keyed, update},
};

use crate::demo::{Demo, column, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("Calendar", "A month with marks and limits", calendar),
        demo("DatePicker", "A field that opens a calendar", date_picker),
        demo("DateRangePicker", "Two months, two clicks", range_picker),
        demo("MonthPicker", "Twelve months", month_picker),
        demo("YearPicker", "Twelve years at a time", year_picker),
        demo("TimePicker", "Scrolling wheels", time_picker),
        demo("DateTimeField", "Click a part, type or use arrows", field),
        demo("MiniCalendar", "A week strip", mini),
        demo("ActivityHeatmap", "A year of activity", heatmap),
        demo("AgendaList", "Upcoming items by day", agenda),
        demo("Countdown", "Time left", countdown),
        demo("Clock", "Analog and digital, in UTC", clock),
        demo("Picker options", "Presets, format, weekends off, Sunday first", picker_options),
        demo("TimeField", "12-hour with seconds, typed part by part", time_field),
        demo("TimePicker 12-hour", "AM and PM, and a seconds wheel", time_picker_12),
    ]
}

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

fn countdown(window: &mut Window, cx: &mut App) -> AnyElement {
    let target = keyed("target", window, cx, || {
        SystemTime::now() + Duration::from_secs(2 * 86_400 + 5 * 3600 + 90)
    });
    let target = *target.read(cx);
    row()
        .child(Countdown::new("dt-countdown", target))
        .into_any_element()
}

fn clock(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .gap_8()
        .child(Clock::new("dt-analog"))
        .child(Clock::new("dt-digital").digital(true))
        .into_any_element()
}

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
