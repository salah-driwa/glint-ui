//! Calendars, date and time pickers, and things that tick.
//!
//! Glint has no date crate, so [`Date`] and [`Time`] are its own small types. The clock
//! is UTC; pass `utc_offset` (in minutes) where local time matters.

use std::rc::Rc;
use std::time::Duration;
use web_time::{SystemTime, UNIX_EPOCH};

use gpui::{AnimationExt as _, Div, KeyDownEvent, MouseDownEvent, ScrollDelta, ScrollEvent, Stateful};

use crate::components::charts::draw::{self, canvas_of};
use crate::overlay::{TriggerBounds, floating, probe, trigger_bounds};
use crate::prelude::*;
use crate::presence::{Phase, presence};
use crate::state::{keyed, sub_id, update};

// ---------------------------------------------------------------------------
// Date maths
// ---------------------------------------------------------------------------

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

fn short_month(month: u32) -> &'static str {
    &MONTHS[(month.clamp(1, 12) - 1) as usize][..3]
}

/// A day in the Gregorian calendar. Ordering is chronological.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    /// Month and day are clamped to what exists.
    pub fn new(year: i32, month: u32, day: u32) -> Self {
        let month = month.clamp(1, 12);
        let day = day.clamp(1, Date::days_in(year, month));
        Date { year, month, day }
    }

    pub fn is_leap(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    pub fn days_in(year: i32, month: u32) -> u32 {
        match month {
            4 | 6 | 9 | 11 => 30,
            2 if Date::is_leap(year) => 29,
            2 => 28,
            _ => 31,
        }
    }

    /// Days since 1 January 1970.
    pub fn to_days(self) -> i64 {
        // Count years from March so the leap day comes last.
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn from_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Date { year, month, day }
    }

    pub fn today(utc_offset_minutes: i32) -> Self {
        Date::from_days(now_secs(utc_offset_minutes).div_euclid(86_400))
    }

    /// Monday is 0.
    pub fn weekday(self) -> usize {
        (self.to_days() + 3).rem_euclid(7) as usize
    }

    pub fn add_days(self, days: i64) -> Self {
        Date::from_days(self.to_days() + days)
    }

    /// The day of the month is kept where the new month has it.
    pub fn add_months(self, months: i32) -> Self {
        let total = self.year * 12 + self.month as i32 - 1 + months;
        Date::new(total.div_euclid(12), total.rem_euclid(12) as u32 + 1, self.day)
    }

    /// `14 Mar 2026`.
    pub fn format(self) -> String {
        format!("{} {} {}", self.day, short_month(self.month), self.year)
    }
}

fn now_secs(utc_offset_minutes: i32) -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    since.as_secs() as i64 + i64::from(utc_offset_minutes) * 60
}

/// A time of day to the minute.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Time {
    pub hour: u32,
    pub minute: u32,
}

impl Time {
    pub fn new(hour: u32, minute: u32) -> Self {
        Time {
            hour: hour.min(23),
            minute: minute.min(59),
        }
    }

    pub fn format(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
}

/// A span picked in two clicks.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DateRange {
    pub start: Option<Date>,
    pub end: Option<Date>,
}

impl DateRange {
    /// The range after clicking `date`: the first click starts, the second closes.
    pub fn pick(self, date: Date) -> Self {
        match (self.start, self.end) {
            (Some(start), None) => DateRange {
                start: Some(start.min(date)),
                end: Some(start.max(date)),
            },
            _ => DateRange {
                start: Some(date),
                end: None,
            },
        }
    }

    pub fn format(self) -> String {
        match (self.start, self.end) {
            (Some(a), Some(b)) => format!("{} - {}", a.format(), b.format()),
            (Some(a), None) => format!("{} - ...", a.format()),
            _ => String::new(),
        }
    }
}

/// Repaint the view after `every`, rounded to a whole number of seconds since the epoch.
/// Call it each render while something should keep ticking.
fn tick(id: ElementId, window: &mut Window, cx: &mut App) {
    let armed = keyed(id, window, cx, || false);
    if *armed.read(cx) {
        return;
    }
    armed.update(cx, |a, _| *a = true);
    let weak = armed.downgrade();
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let wait = Duration::from_millis(u64::from(1005 - since.subsec_millis().min(999)));
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(wait).await;
            cx.update(|_, cx| {
                weak.update(cx, |a, cx| {
                    *a = false;
                    cx.notify();
                })
                .ok();
            })
            .ok();
        })
        .detach();
}

// ---------------------------------------------------------------------------
// Shared parts
// ---------------------------------------------------------------------------

fn icon_button(id: ElementId, icon: &'static str, t: &Theme) -> Stateful<Div> {
    let hover = t.surface_raised;
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(28.0))
        .rounded(px(7.0))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(Icon::new(icon).size(15.0).color(t.fg_muted))
}

fn panel(t: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .p(px(10.0))
        .rounded(px(t.radius))
        .border_1()
        .border_color(t.border)
        .bg(t.surface)
}

/// The field that opens a picker.
fn trigger(
    id: ElementId,
    icon: &'static str,
    text: String,
    placeholder: SharedString,
    active: bool,
    bounds: &Entity<TriggerBounds>,
    t: &Theme,
) -> Stateful<Div> {
    let empty = text.is_empty();
    let border = if active { t.accent } else { t.border_strong };
    let over = t.fg_subtle;
    div()
        .id(id)
        .relative()
        .flex()
        .items_center()
        .gap(px(8.0))
        .h(px(34.0))
        .px(px(10.0))
        .rounded(px(t.radius - 2.0))
        .border_1()
        .border_color(border)
        .bg(t.surface)
        .cursor_pointer()
        .when(!active, move |d| d.hover(move |s| s.border_color(over)))
        .child(Icon::new(icon).size(15.0).color(t.fg_muted))
        .child(
            div()
                .flex_1()
                .whitespace_nowrap()
                .when(empty, |d| d.text_color(t.fg_subtle))
                .child(if empty { placeholder } else { text.into() }),
        )
        .child(
            Icon::new("chevron-down")
                .size(14.0)
                .color(t.fg_subtle)
                .rotate(if active { 0.5 } else { 0.0 }),
        )
        .child(probe(bounds))
}

/// The floating panel under a trigger, animated in and out. Clicking elsewhere closes it.
fn popup(
    id: &ElementId,
    open: &Entity<bool>,
    bounds: &Entity<TriggerBounds>,
    content: Div,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let exit = Duration::from_millis(motion::FAST);
    let phase: Phase = presence(sub_id(id, "presence"), *open.read(cx), exit, window, cx)?;
    let anchor = bounds.read(cx).0;
    let close = open.clone();
    let shadow = cx.theme().shadow_lg();
    let radius = cx.theme().radius;
    let body = div()
        .relative()
        .child(content.rounded(px(radius)).shadow(shadow).on_mouse_down_out(
            move |event: &MouseDownEvent, _, cx| {
                // A click on the trigger toggles by itself.
                if !anchor.contains(&event.position) {
                    update(&close, cx, |o| *o = false);
                }
            },
        ))
        .with_animation(
            sub_id(id, phase.key()),
            motion::once(motion::FAST),
            move |d, p| {
                let v = phase.visibility(p);
                d.opacity(v).top(px(-6.0 * (1.0 - v)))
            },
        );
    Some(floating(anchor, Anchor::TopLeft, Anchor::BottomLeft, 6.0, body))
}

// ---------------------------------------------------------------------------
// Calendar
// ---------------------------------------------------------------------------

const CELL: f32 = 34.0;

struct CalendarState {
    /// First day of the month on show.
    view: Date,
    /// Which way the last month change went, for the slide.
    slide: f32,
    hover: Option<Date>,
    followed: Option<Date>,
}

/// A month of days, for one date or a range.
#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    selected: Option<Date>,
    range: Option<DateRange>,
    min: Option<Date>,
    max: Option<Date>,
    months: usize,
    marks: Vec<Date>,
    bare: bool,
    on_select: Option<ValueHandler<Date>>,
    on_range: Option<ValueHandler<DateRange>>,
}

impl Calendar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Calendar {
            id: id.into(),
            selected: None,
            range: None,
            min: None,
            max: None,
            months: 1,
            marks: Vec::new(),
            bare: false,
            on_select: None,
            on_range: None,
        }
    }

    pub fn selected(mut self, date: Option<Date>) -> Self {
        self.selected = date;
        self
    }

    /// Switches to picking a range.
    pub fn range(mut self, range: DateRange) -> Self {
        self.range = Some(range);
        self
    }

    pub fn min(mut self, date: Date) -> Self {
        self.min = Some(date);
        self
    }

    pub fn max(mut self, date: Date) -> Self {
        self.max = Some(date);
        self
    }

    /// Months side by side.
    pub fn months(mut self, months: usize) -> Self {
        self.months = months.clamp(1, 3);
        self
    }

    /// Days that get a dot.
    pub fn marks(mut self, marks: impl Into<Vec<Date>>) -> Self {
        self.marks = marks.into();
        self
    }

    /// No border, for use inside a popup.
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    pub fn on_select(mut self, f: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    pub fn on_range(mut self, f: impl Fn(&DateRange, &mut Window, &mut App) + 'static) -> Self {
        self.on_range = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let today = Date::today(0);
        let anchor = self.selected.or(self.range.and_then(|r| r.start));
        let state = keyed(sub_id(&self.id, "state"), window, cx, || {
            let shown = anchor.unwrap_or(today);
            CalendarState {
                view: Date::new(shown.year, shown.month, 1),
                slide: 0.0,
                hover: None,
                followed: anchor,
            }
        });
        // Jump to a date chosen from outside, unless it is already on show.
        if state.read(cx).followed != anchor {
            let months = self.months as i32;
            state.update(cx, |s, _| {
                s.followed = anchor;
                if let Some(date) = anchor {
                    let first = Date::new(date.year, date.month, 1);
                    let shown = (0..months).any(|m| s.view.add_months(m) == first);
                    if !shown {
                        s.slide = if first > s.view { 1.0 } else { -1.0 };
                        s.view = first;
                    }
                }
            });
        }
        let (view, slide, hover) = {
            let s = state.read(cx);
            (s.view, s.slide, s.hover)
        };

        let mut months = div().flex().gap(px(16.0));
        for k in 0..self.months {
            let first = view.add_months(k as i32);
            let start = first.add_days(-(first.weekday() as i64));
            let step = |dir: i32, state: &Entity<CalendarState>| {
                let state = state.clone();
                move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                    update(&state, cx, |s| {
                        s.view = s.view.add_months(dir);
                        s.slide = dir as f32;
                    })
                }
            };
            let header = div()
                .flex()
                .items_center()
                .justify_between()
                .child(if k == 0 {
                    icon_button(sub_id(&self.id, "prev"), "chevron-left", &t)
                        .on_click(step(-1, &state))
                        .into_any_element()
                } else {
                    div().size(px(28.0)).into_any_element()
                })
                .child(div().font_weight(FontWeight::SEMIBOLD).child(format!(
                    "{} {}",
                    MONTHS[(first.month - 1) as usize],
                    first.year
                )))
                .child(if k + 1 == self.months {
                    icon_button(sub_id(&self.id, "next"), "chevron-right", &t)
                        .on_click(step(1, &state))
                        .into_any_element()
                } else {
                    div().size(px(28.0)).into_any_element()
                });

            let weekdays = div().flex().children(WEEKDAYS.iter().map(|d| {
                div()
                    .w(px(CELL))
                    .flex()
                    .justify_center()
                    .text_size(px(11.0))
                    .text_color(t.fg_subtle)
                    .child(*d)
            }));

            let mut grid = div().id(("grid", k)).flex().flex_col().gap(px(2.0));
            for week in 0..6usize {
                let mut row = div().flex();
                for col in 0..7usize {
                    let ix = week * 7 + col;
                    let date = start.add_days(ix as i64);
                    let inside = date.month == first.month;
                    // With several months, spill-over days would appear twice.
                    if !inside && self.months > 1 {
                        row = row.child(div().size(px(CELL)));
                        continue;
                    }
                    let disabled = self.min.is_some_and(|m| date < m) || self.max.is_some_and(|m| date > m);
                    let (mut chosen, mut in_band, mut band_start, mut band_end) =
                        (self.selected == Some(date), false, false, false);
                    if let Some(range) = self.range
                        && let Some(a) = range.start
                    {
                        // Until the second click, preview up to the pointer.
                        let b = range.end.or(hover).unwrap_or(a);
                        let (lo, hi) = (a.min(b), a.max(b));
                        chosen = date == a || range.end == Some(date);
                        in_band = lo != hi && date >= lo && date <= hi;
                        band_start = date == lo;
                        band_end = date == hi;
                    }
                    let on_select = self.on_select.clone();
                    let on_range = self.on_range.clone();
                    let range = self.range;
                    let over = state.clone();
                    let hover_bg = t.surface_raised;
                    let mut face = div()
                        .id(("day", ix))
                        .relative()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(CELL - 2.0))
                        .rounded_full()
                        .child(date.day.to_string())
                        .when(!inside, |d| d.text_color(t.fg_subtle))
                        .when(date == today && !chosen, |d| d.border_1().border_color(t.accent))
                        .when(chosen, |d| d.bg(t.accent).text_color(t.accent_fg))
                        .when(self.marks.contains(&date), |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .bottom(px(3.0))
                                    .left(px((CELL - 2.0) / 2.0 - 2.0))
                                    .size(px(4.0))
                                    .rounded_full()
                                    .bg(if chosen { t.accent_fg } else { t.accent }),
                            )
                        });
                    face = if disabled {
                        face.opacity(0.3)
                    } else {
                        face.cursor_pointer()
                            .when(!chosen, |d| d.hover(move |s| s.bg(hover_bg)))
                            .on_click(move |_, window, cx| {
                                if let Some(f) = &on_select {
                                    f(&date, window, cx);
                                }
                                if let (Some(f), Some(range)) = (&on_range, range) {
                                    f(&range.pick(date), window, cx);
                                }
                            })
                    };
                    if range.is_some_and(|r| r.start.is_some() && r.end.is_none()) && !disabled {
                        face = face.on_hover(move |inside, _, cx| {
                            if *inside {
                                update(&over, cx, |s| s.hover = Some(date));
                            }
                        });
                    }
                    row = row.child(
                        div()
                            .flex()
                            .justify_center()
                            .w(px(CELL))
                            .py(px(1.0))
                            .when(in_band, |d| {
                                d.bg(t.soft(Tone::Accent))
                                    .when(band_start, |d| d.rounded_l(px(CELL / 2.0)))
                                    .when(band_end, |d| d.rounded_r(px(CELL / 2.0)))
                            })
                            .child(face),
                    );
                }
                grid = grid.child(row);
            }

            months = months.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .w(px(CELL * 7.0))
                    .child(header)
                    .child(weekdays)
                    .child(motion::enter(
                        sub_id(&self.id, format!("m-{k}-{}-{}", first.year, first.month)),
                        (slide * 22.0, 0.0),
                        motion::BASE,
                        grid,
                    )),
            );
        }

        let frame = if self.bare { div().p(px(10.0)) } else { panel(&t) };
        div().id(self.id).flex().flex_none().child(frame.child(months))
    }
}

// ---------------------------------------------------------------------------
// Date and range pickers
// ---------------------------------------------------------------------------

/// A field that opens a calendar.
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    value: Option<Date>,
    placeholder: SharedString,
    width: f32,
    min: Option<Date>,
    max: Option<Date>,
    on_change: Option<ValueHandler<Date>>,
}

impl DatePicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        DatePicker {
            id: id.into(),
            value: None,
            placeholder: "Pick a date".into(),
            width: 220.0,
            min: None,
            max: None,
            on_change: None,
        }
    }

    pub fn value(mut self, value: Option<Date>) -> Self {
        self.value = value;
        self
    }

    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn min(mut self, date: Date) -> Self {
        self.min = Some(date);
        self
    }

    pub fn max(mut self, date: Date) -> Self {
        self.max = Some(date);
        self
    }

    pub fn on_change(mut self, f: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let open = keyed(sub_id(&self.id, "open"), window, cx, || false);
        let bounds = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let toggle = open.clone();
        let field = trigger(
            sub_id(&self.id, "trigger"),
            "calendar",
            self.value.map(Date::format).unwrap_or_default(),
            self.placeholder,
            *open.read(cx),
            &bounds,
            &t,
        )
        .on_click(move |_, _, cx| update(&toggle, cx, |o| *o = !*o));

        let close = open.clone();
        let on_change = self.on_change;
        let mut calendar = Calendar::new(sub_id(&self.id, "calendar"))
            .bare()
            .selected(self.value)
            .on_select(move |date, window, cx| {
                update(&close, cx, |o| *o = false);
                if let Some(f) = &on_change {
                    f(date, window, cx);
                }
            });
        if let Some(min) = self.min {
            calendar = calendar.min(min);
        }
        if let Some(max) = self.max {
            calendar = calendar.max(max);
        }
        let content = panel(&t).p_0().child(calendar);
        let floating = popup(&self.id, &open, &bounds, content, window, cx);
        div()
            .flex_none()
            .w(px(self.width))
            .child(field)
            .children(floating)
    }
}

/// A field that opens a two-month calendar and picks a span.
#[derive(IntoElement)]
pub struct DateRangePicker {
    id: ElementId,
    value: DateRange,
    width: f32,
    on_change: Option<ValueHandler<DateRange>>,
}

impl DateRangePicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        DateRangePicker {
            id: id.into(),
            value: DateRange::default(),
            width: 280.0,
            on_change: None,
        }
    }

    pub fn value(mut self, value: DateRange) -> Self {
        self.value = value;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&DateRange, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for DateRangePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let open = keyed(sub_id(&self.id, "open"), window, cx, || false);
        let bounds = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let toggle = open.clone();
        let field = trigger(
            sub_id(&self.id, "trigger"),
            "calendar-range",
            self.value.format(),
            "Pick a range".into(),
            *open.read(cx),
            &bounds,
            &t,
        )
        .on_click(move |_, _, cx| update(&toggle, cx, |o| *o = !*o));

        let close = open.clone();
        let on_change = self.on_change;
        let calendar = Calendar::new(sub_id(&self.id, "calendar"))
            .bare()
            .months(2)
            .range(self.value)
            .on_range(move |range, window, cx| {
                if range.end.is_some() {
                    update(&close, cx, |o| *o = false);
                }
                if let Some(f) = &on_change {
                    f(range, window, cx);
                }
            });
        let content = panel(&t).p_0().child(calendar);
        let floating = popup(&self.id, &open, &bounds, content, window, cx);
        div()
            .flex_none()
            .w(px(self.width))
            .child(field)
            .children(floating)
    }
}

// ---------------------------------------------------------------------------
// Month and year
// ---------------------------------------------------------------------------

fn choice(ix: usize, text: String, chosen: bool, t: &Theme) -> Stateful<Div> {
    let hover = t.surface_raised;
    div()
        .id(("choice", ix))
        .flex()
        .justify_center()
        .items_center()
        .w(px(68.0))
        .h(px(36.0))
        .rounded(px(8.0))
        .cursor_pointer()
        .when(chosen, |d| d.bg(t.accent).text_color(t.accent_fg))
        .when(!chosen, |d| d.hover(move |s| s.bg(hover)))
        .child(text)
}

fn choice_header(id: &ElementId, title: String, step: impl Fn(i32, &mut App) + 'static, t: &Theme) -> Div {
    let back = Rc::new(step);
    let forward = back.clone();
    div()
        .flex()
        .items_center()
        .justify_between()
        .child(icon_button(sub_id(id, "prev"), "chevron-left", t).on_click(move |_, _, cx| back(-1, cx)))
        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
        .child(icon_button(sub_id(id, "next"), "chevron-right", t).on_click(move |_, _, cx| forward(1, cx)))
}

fn choice_grid(cells: Vec<Stateful<Div>>) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(px(4.0))
        .w(px(68.0 * 3.0 + 8.0))
        .children(cells)
}

/// Twelve months under a year switcher. Values are `(year, month)`.
#[derive(IntoElement)]
pub struct MonthPicker {
    id: ElementId,
    value: Option<(i32, u32)>,
    on_change: Option<ValueHandler<(i32, u32)>>,
}

impl MonthPicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        MonthPicker {
            id: id.into(),
            value: None,
            on_change: None,
        }
    }

    pub fn value(mut self, value: Option<(i32, u32)>) -> Self {
        self.value = value;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&(i32, u32), &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for MonthPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let start = self.value.map_or(Date::today(0).year, |v| v.0);
        // `(year on show, direction of the last change)`.
        let state = keyed(sub_id(&self.id, "year"), window, cx, || (start, 0.0f32));
        let (year, slide) = *state.read(cx);
        let cells = (1..=12u32)
            .map(|m| {
                let on_change = self.on_change.clone();
                choice(
                    m as usize,
                    short_month(m).to_string(),
                    self.value == Some((year, m)),
                    &t,
                )
                .on_click(move |_, window, cx| {
                    if let Some(f) = &on_change {
                        f(&(year, m), window, cx);
                    }
                })
            })
            .collect();
        let header = choice_header(
            &self.id,
            year.to_string(),
            move |dir, cx| {
                update(&state, cx, |s| {
                    s.0 += dir;
                    s.1 = dir as f32;
                })
            },
            &t,
        );
        let grid = motion::enter(
            sub_id(&self.id, format!("y-{year}")),
            (slide * 22.0, 0.0),
            motion::BASE,
            choice_grid(cells),
        );
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .child(panel(&t).child(header).child(grid))
    }
}

/// Twelve years at a time.
#[derive(IntoElement)]
pub struct YearPicker {
    id: ElementId,
    value: Option<i32>,
    on_change: Option<ValueHandler<i32>>,
}

impl YearPicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        YearPicker {
            id: id.into(),
            value: None,
            on_change: None,
        }
    }

    pub fn value(mut self, value: Option<i32>) -> Self {
        self.value = value;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&i32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for YearPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let start = self.value.unwrap_or_else(|| Date::today(0).year).div_euclid(12) * 12;
        let state = keyed(sub_id(&self.id, "page"), window, cx, || (start, 0.0f32));
        let (first, slide) = *state.read(cx);
        let cells = (0..12)
            .map(|i| {
                let year = first + i;
                let on_change = self.on_change.clone();
                choice(i as usize, year.to_string(), self.value == Some(year), &t).on_click(
                    move |_, window, cx| {
                        if let Some(f) = &on_change {
                            f(&year, window, cx);
                        }
                    },
                )
            })
            .collect();
        let header = choice_header(
            &self.id,
            format!("{first} - {}", first + 11),
            move |dir, cx| {
                update(&state, cx, |s| {
                    s.0 += dir * 12;
                    s.1 = dir as f32;
                })
            },
            &t,
        );
        let grid = motion::enter(
            sub_id(&self.id, format!("p-{first}")),
            (slide * 22.0, 0.0),
            motion::BASE,
            choice_grid(cells),
        );
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .child(panel(&t).child(header).child(grid))
    }
}

// ---------------------------------------------------------------------------
// Time wheel
// ---------------------------------------------------------------------------

const ROW: f32 = 32.0;

struct WheelState {
    /// Unwrapped position, so turning past the end keeps going the same way.
    position: i64,
    /// Scroll distance not yet turned into a step.
    carry: f32,
}

/// One endless column of `count` numbers, `unit` apart.
fn wheel(
    id: ElementId,
    value: u32,
    count: i64,
    unit: u32,
    on_pick: Rc<dyn Fn(u32, &mut Window, &mut App)>,
    t: &Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let index = i64::from(value / unit);
    let state = keyed(sub_id(&id, "state"), window, cx, || WheelState {
        position: index,
        carry: 0.0,
    });
    let mut position = state.read(cx).position;
    if position.rem_euclid(count) != index {
        let mut delta = (index - position).rem_euclid(count);
        if delta > count / 2 {
            delta -= count;
        }
        position += delta;
        state.update(cx, |s, _| s.position = position);
    }

    let go: Rc<dyn Fn(i64, &mut Window, &mut App)> = {
        let state = state.clone();
        Rc::new(move |steps: i64, window: &mut Window, cx: &mut App| {
            let next = state.update(cx, |s, cx| {
                s.position += steps;
                cx.notify();
                s.position
            });
            on_pick(next.rem_euclid(count) as u32 * unit, window, cx);
        })
    };

    let (strong, faint, hover) = (t.fg, t.fg_subtle, t.surface_raised);
    let scroll = go.clone();
    div()
        .id(id.clone())
        .relative()
        .w(px(52.0))
        .h(px(ROW * 5.0))
        .overflow_hidden()
        .on_scroll(move |event: &ScrollEvent, window, cx| {
            cx.stop_propagation();
            let steps = match event.delta {
                // One notch of a mouse wheel is one step.
                ScrollDelta::Lines(delta) if delta.y != 0.0 => -delta.y.signum() as i64,
                ScrollDelta::Lines(_) => 0,
                ScrollDelta::Pixels(delta) => state.update(cx, |s, _| {
                    s.carry -= f32::from(delta.y);
                    let steps = (s.carry / ROW).trunc();
                    s.carry -= steps * ROW;
                    steps as i64
                }),
            };
            if steps != 0 {
                scroll(steps, window, cx);
            }
        })
        .child(div().absolute().top_0().left_0().size_full().with_spring(
            sub_id(&id, "turn"),
            motion::spring(motion::SMOOTH, position as f32),
            move |d, at| {
                let middle = at.round() as i64;
                d.children((middle - 3..=middle + 3).map(|i| {
                    let go = go.clone();
                    let distance = (i as f32 - at).abs();
                    let number = i.rem_euclid(count) as u32 * unit;
                    div()
                        .id(("row", i.rem_euclid(1 << 30) as usize))
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px((i as f32 - at + 2.0) * ROW))
                        .h(px(ROW))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(7.0))
                        .cursor_pointer()
                        .opacity((1.0 - distance * 0.32).clamp(0.15, 1.0))
                        .text_color(if distance < 0.5 { strong } else { faint })
                        .when(distance < 0.5, |d| {
                            d.font_weight(FontWeight::BOLD).text_size(px(17.0))
                        })
                        .when(distance >= 0.5, |d| d.hover(move |s| s.bg(hover)))
                        .child(format!("{number:02}"))
                        .on_click(move |_, window, cx| go(i - position, window, cx))
                }))
            },
        ))
}

/// Hour and minute wheels: scroll them or click a number.
#[derive(IntoElement)]
pub struct TimePicker {
    id: ElementId,
    value: Time,
    minute_step: u32,
    on_change: Option<ValueHandler<Time>>,
}

impl TimePicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        TimePicker {
            id: id.into(),
            value: Time::default(),
            minute_step: 1,
            on_change: None,
        }
    }

    pub fn value(mut self, value: Time) -> Self {
        self.value = value;
        self
    }

    /// Best as a divisor of 60; other values are moved down to one.
    pub fn minute_step(mut self, step: u32) -> Self {
        let mut step = step.clamp(1, 30);
        while 60 % step != 0 {
            step -= 1;
        }
        self.minute_step = step;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&Time, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for TimePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let value = self.value;
        let hour_change = self.on_change.clone();
        let minute_change = self.on_change;
        let hours = wheel(
            sub_id(&self.id, "hour"),
            value.hour,
            24,
            1,
            Rc::new(move |hour: u32, window: &mut Window, cx: &mut App| {
                if let Some(f) = &hour_change {
                    f(&Time::new(hour, value.minute), window, cx);
                }
            }),
            &t,
            window,
            cx,
        );
        let minutes = wheel(
            sub_id(&self.id, "minute"),
            value.minute,
            i64::from(60 / self.minute_step),
            self.minute_step,
            Rc::new(move |minute: u32, window: &mut Window, cx: &mut App| {
                if let Some(f) = &minute_change {
                    f(&Time::new(value.hour, minute), window, cx);
                }
            }),
            &t,
            window,
            cx,
        );
        div().id(self.id).flex().flex_none().child(
            panel(&t).child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .top(px(ROW * 2.0))
                            .h(px(ROW))
                            .rounded(px(8.0))
                            .bg(t.soft(Tone::Accent)),
                    )
                    .child(hours)
                    .child(div().font_weight(FontWeight::BOLD).child(":"))
                    .child(minutes),
            ),
        )
    }
}

// ---------------------------------------------------------------------------
// Segmented date-time field
// ---------------------------------------------------------------------------

#[derive(Default)]
struct FieldState {
    segment: usize,
    typed: String,
}

/// Day, month, year, hour and minute, each edited with the arrows or by typing.
#[derive(IntoElement)]
pub struct DateTimeField {
    id: ElementId,
    date: Date,
    time: Time,
    on_change: Option<ValueHandler<(Date, Time)>>,
}

impl DateTimeField {
    pub fn new(id: impl Into<ElementId>, date: Date, time: Time) -> Self {
        DateTimeField {
            id: id.into(),
            date,
            time,
            on_change: None,
        }
    }

    pub fn on_change(mut self, f: impl Fn(&(Date, Time), &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

/// Segment `ix` moved by `by`, wrapping within its own limits.
fn nudge(date: Date, time: Time, ix: usize, by: i64) -> (Date, Time) {
    let wrap = |v: u32, min: i64, count: i64| ((i64::from(v) - min + by).rem_euclid(count) + min) as u32;
    let (mut d, mut t) = (date, time);
    match ix {
        0 => d.day = wrap(d.day, 1, i64::from(Date::days_in(d.year, d.month))),
        1 => d = Date::new(d.year, wrap(d.month, 1, 12), d.day),
        2 => d = Date::new(d.year + by as i32, d.month, d.day),
        3 => t.hour = wrap(t.hour, 0, 24),
        _ => t.minute = wrap(t.minute, 0, 60),
    }
    (d, t)
}

/// Segment `ix` set to a typed number.
fn assign(date: Date, time: Time, ix: usize, v: u32) -> (Date, Time) {
    let (mut d, mut t) = (date, time);
    match ix {
        0 => d = Date::new(d.year, d.month, v),
        1 => d = Date::new(d.year, v, d.day),
        2 => d = Date::new(v as i32, d.month, d.day),
        3 => t = Time::new(v, t.minute),
        _ => t = Time::new(t.hour, v),
    }
    (d, t)
}

impl RenderOnce for DateTimeField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let focus = window
            .use_keyed_state(sub_id(&self.id, "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let state = keyed(sub_id(&self.id, "state"), window, cx, FieldState::default);
        let focused = focus.is_focused(window);
        let segment = state.read(cx).segment;
        let typed = state.read(cx).typed.clone();
        let (date, time) = (self.date, self.time);

        let texts = [
            format!("{:02}", date.day),
            format!("{:02}", date.month),
            format!("{:04}", date.year),
            format!("{:02}", time.hour),
            format!("{:02}", time.minute),
        ];
        let separators = ["", "/", "/", " ", ":"];
        let mut field = div()
            .id(self.id.clone())
            .track_focus(&focus)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.0))
            .h(px(34.0))
            .px(px(10.0))
            .rounded(px(t.radius - 2.0))
            .border_1()
            .border_color(if focused { t.accent } else { t.border_strong })
            .bg(t.surface)
            .when(focused, |d| d.shadow(t.focus_ring()))
            .child(Icon::new("calendar-clock").size(15.0).color(t.fg_muted))
            .child(div().w(px(6.0)));

        for (i, (value, separator)) in texts.into_iter().zip(separators).enumerate() {
            let on = focused && segment == i;
            let shown = if on && !typed.is_empty() {
                typed.clone()
            } else {
                value
            };
            let (state, focus) = (state.clone(), focus.clone());
            field = field.child(div().text_color(t.fg_subtle).child(separator)).child(
                div()
                    .id(("segment", i))
                    .px(px(3.0))
                    .rounded(px(4.0))
                    .cursor_pointer()
                    .when(on, |d| d.bg(t.accent).text_color(t.accent_fg))
                    .child(shown)
                    .on_click(move |_, window, cx| {
                        window.focus(&focus, cx);
                        update(&state, cx, |s| {
                            s.segment = i;
                            s.typed.clear();
                        });
                    }),
            );
        }

        let on_change = self.on_change;
        field.on_key_down(move |event: &KeyDownEvent, window, cx| {
            let key = event.keystroke.key.as_str();
            let ix = state.read(cx).segment;
            let next = match key {
                "left" => {
                    update(&state, cx, |s| {
                        s.segment = ix.saturating_sub(1);
                        s.typed.clear();
                    });
                    None
                }
                "right" => {
                    update(&state, cx, |s| {
                        s.segment = (ix + 1).min(4);
                        s.typed.clear();
                    });
                    None
                }
                "up" | "down" => {
                    update(&state, cx, |s| s.typed.clear());
                    Some(nudge(date, time, ix, if key == "up" { 1 } else { -1 }))
                }
                digit if digit.len() == 1 && digit.as_bytes()[0].is_ascii_digit() => {
                    let width = if ix == 2 { 4 } else { 2 };
                    let mut typed = state.read(cx).typed.clone();
                    typed.push_str(digit);
                    let done = typed.len() >= width;
                    let number = typed.parse::<u32>().unwrap_or(0);
                    update(&state, cx, |s| {
                        if done {
                            s.typed.clear();
                            s.segment = (ix + 1).min(4);
                        } else {
                            s.typed = typed;
                        }
                    });
                    done.then(|| assign(date, time, ix, number))
                }
                _ => return,
            };
            cx.stop_propagation();
            if let (Some(next), Some(f)) = (next, &on_change) {
                f(&next, window, cx);
            }
        })
    }
}

// ---------------------------------------------------------------------------
// Week strip
// ---------------------------------------------------------------------------

const DAY: f32 = 48.0;

/// One week, with a highlight that glides to the chosen day.
#[derive(IntoElement)]
pub struct MiniCalendar {
    id: ElementId,
    selected: Date,
    marks: Vec<Date>,
    on_select: Option<ValueHandler<Date>>,
}

impl MiniCalendar {
    pub fn new(id: impl Into<ElementId>, selected: Date) -> Self {
        MiniCalendar {
            id: id.into(),
            selected,
            marks: Vec::new(),
            on_select: None,
        }
    }

    pub fn marks(mut self, marks: impl Into<Vec<Date>>) -> Self {
        self.marks = marks.into();
        self
    }

    pub fn on_select(mut self, f: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for MiniCalendar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let selected = self.selected;
        let weekday = selected.weekday();
        let monday = selected.add_days(-(weekday as i64));
        let week_button = |id: ElementId, icon: &'static str, days: i64| {
            let on_select = self.on_select.clone();
            icon_button(id, icon, &t).on_click(move |_, window, cx| {
                if let Some(f) = &on_select {
                    f(&selected.add_days(days), window, cx);
                }
            })
        };
        let previous = week_button(sub_id(&self.id, "prev"), "chevron-left", -7);
        let next = week_button(sub_id(&self.id, "next"), "chevron-right", 7);

        let accent = t.accent;
        let hover = t.surface_raised;
        let strip = div()
            .relative()
            .flex()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .w(px(DAY))
                    .p(px(2.0))
                    .child(div().size_full().rounded(px(10.0)).bg(accent))
                    .with_spring(
                        sub_id(&self.id, "pill"),
                        motion::spring(motion::SMOOTH, weekday as f32),
                        |d, v| d.left(px(v * DAY)),
                    ),
            )
            .children((0..7usize).map(|i| {
                let date = monday.add_days(i as i64);
                let chosen = date == selected;
                let on_select = self.on_select.clone();
                div()
                    .id(("day", i))
                    .relative()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .w(px(DAY))
                    .h(px(58.0))
                    .rounded(px(10.0))
                    .cursor_pointer()
                    .when(!chosen, |d| d.hover(move |s| s.bg(hover.opacity(0.6))))
                    .when(chosen, |d| d.text_color(t.accent_fg))
                    .child(div().text_size(px(10.0)).opacity(0.7).child(WEEKDAYS[i]))
                    .child(
                        div()
                            .text_size(px(16.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(date.day.to_string()),
                    )
                    .child(
                        div()
                            .size(px(4.0))
                            .rounded_full()
                            .when(self.marks.contains(&date), |d| {
                                d.bg(if chosen { t.accent_fg } else { t.accent })
                            }),
                    )
                    .on_click(move |_, window, cx| {
                        if let Some(f) = &on_select {
                            f(&date, window, cx);
                        }
                    })
            }));

        div().id(self.id.clone()).flex().flex_none().child(
            panel(&t)
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!(
                            "{} {}",
                            MONTHS[(selected.month - 1) as usize],
                            selected.year
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(previous)
                        .child(strip)
                        .child(next),
                ),
        )
    }
}

// ---------------------------------------------------------------------------
// Heatmap and agenda
// ---------------------------------------------------------------------------

const SQUARE: f32 = 12.0;
const GAP: f32 = 3.0;

/// A year of daily counts as shaded squares, one column a week.
#[derive(IntoElement)]
pub struct ActivityHeatmap {
    id: ElementId,
    end: Date,
    values: Vec<u32>,
    tone: Tone,
    unit: SharedString,
}

impl ActivityHeatmap {
    /// `values` holds one count a day, the last one for `end`.
    pub fn new(id: impl Into<ElementId>, end: Date, values: impl Into<Vec<u32>>) -> Self {
        ActivityHeatmap {
            id: id.into(),
            end,
            values: values.into(),
            tone: Tone::Success,
            unit: "contributions".into(),
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// What is being counted, for the hover text.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = unit.into();
        self
    }
}

impl RenderOnce for ActivityHeatmap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let hover = keyed(sub_id(&self.id, "hover"), window, cx, || None::<usize>);
        let count = self.values.len();
        let start = self.end.add_days(1 - count.max(1) as i64);
        let lead = start.weekday();
        let columns = (lead + count).div_ceil(7);
        let max = self.values.iter().copied().max().unwrap_or(0).max(1);
        let base = t.tone(self.tone);
        let hovered = hover.read(cx).filter(|i| *i < count);
        let step = SQUARE + GAP;

        let mut months = div()
            .relative()
            .h(px(14.0))
            .text_size(px(10.0))
            .text_color(t.fg_subtle);
        let mut grid = div().relative().flex().gap(px(GAP));
        let mut last_month = 0;
        let mut last_label: Option<usize> = None;
        for column in 0..columns {
            let first_day = start.add_days((column * 7) as i64 - lead as i64);
            if first_day.month != last_month {
                last_month = first_day.month;
                // Leave room so names never overlap.
                if last_label.is_none_or(|at| column - at >= 3) {
                    last_label = Some(column);
                    months = months.child(
                        div()
                            .absolute()
                            .left(px(column as f32 * step))
                            .child(short_month(first_day.month)),
                    );
                }
            }
            let cells = (0..7).map(|row| {
                let index = (column * 7 + row).checked_sub(lead).filter(|i| *i < count);
                let cell = div()
                    .id(("cell", column * 7 + row))
                    .size(px(SQUARE))
                    .rounded(px(3.0));
                match index {
                    None => cell,
                    Some(i) => {
                        let v = self.values[i];
                        let shade = if v == 0 {
                            t.surface_raised
                        } else {
                            // Four visible levels.
                            let level = (v * 4).div_ceil(max) as f32 / 4.0;
                            base.opacity(0.2 + 0.8 * level)
                        };
                        let over = hover.clone();
                        cell.bg(shade)
                            .when(hovered == Some(i), |d| d.border_1().border_color(t.fg))
                            .on_hover(move |inside, _, cx| {
                                if *inside {
                                    update(&over, cx, |h| *h = Some(i));
                                } else if *over.read(cx) == Some(i) {
                                    update(&over, cx, |h| *h = None);
                                }
                            })
                    }
                }
            });
            grid = grid.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(GAP))
                    .children(cells)
                    .with_animation(
                        sub_id(&self.id, format!("col-{column}")),
                        motion::linear(900),
                        move |d, p| d.opacity(motion::stagger(p, column, columns)),
                    ),
            );
        }

        let caption = match hovered {
            Some(i) => format!(
                "{} {} on {}",
                self.values[i],
                self.unit,
                start.add_days(i as i64).format()
            ),
            None => format!(
                "{} {} in total",
                self.values.iter().map(|v| u64::from(*v)).sum::<u64>(),
                self.unit
            ),
        };
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(5.0))
            .child(months)
            .child(grid)
            .child(div().text_size(px(11.0)).text_color(t.fg_muted).child(caption))
    }
}

/// One thing on the agenda.
#[derive(Clone)]
pub struct AgendaItem {
    pub date: Date,
    pub time: Time,
    pub title: SharedString,
    pub detail: Option<SharedString>,
    pub tone: Tone,
}

impl AgendaItem {
    pub fn new(date: Date, time: Time, title: impl Into<SharedString>) -> Self {
        AgendaItem {
            date,
            time,
            title: title.into(),
            detail: None,
            tone: Tone::Accent,
        }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// Upcoming items grouped by day, in date order.
#[derive(IntoElement)]
pub struct AgendaList {
    id: ElementId,
    items: Vec<AgendaItem>,
    on_click: Option<ValueHandler<usize>>,
}

impl AgendaList {
    pub fn new(id: impl Into<ElementId>, items: impl Into<Vec<AgendaItem>>) -> Self {
        AgendaList {
            id: id.into(),
            items: items.into(),
            on_click: None,
        }
    }

    /// Receives the index of the item in the list given to [`AgendaList::new`].
    pub fn on_click(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for AgendaList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let today = Date::today(0);
        let mut items: Vec<(usize, AgendaItem)> = self.items.into_iter().enumerate().collect();
        items.sort_by_key(|(_, item)| (item.date, item.time));
        let mut list = div().id(self.id.clone()).flex().flex_col().w_full().gap(px(6.0));
        let mut day = None;
        for (position, (index, item)) in items.into_iter().enumerate() {
            if day != Some(item.date) {
                day = Some(item.date);
                let name = match item.date.to_days() - today.to_days() {
                    0 => "Today".to_string(),
                    1 => "Tomorrow".to_string(),
                    _ => format!("{} {}", WEEKDAYS[item.date.weekday()], item.date.format()),
                };
                list = list.child(
                    div()
                        .pt(px(4.0))
                        .text_size(px(11.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(t.fg_subtle)
                        .child(name.to_uppercase()),
                );
            }
            let on_click = self.on_click.clone();
            let hover = t.surface_raised;
            let row = div()
                .id(("item", index))
                .flex()
                .items_center()
                .gap(px(12.0))
                .p(px(8.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(t.border)
                .hover(move |s| s.bg(hover))
                .child(div().w(px(44.0)).text_color(t.fg_muted).child(item.time.format()))
                .child(
                    div()
                        .w(px(3.0))
                        .h(px(28.0))
                        .rounded(px(2.0))
                        .bg(t.tone(item.tone)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().font_weight(FontWeight::MEDIUM).child(item.title))
                        .when_some(item.detail, |d, detail| {
                            d.child(div().text_size(px(11.0)).text_color(t.fg_muted).child(detail))
                        }),
                )
                .when_some(on_click, |d, f| {
                    d.cursor_pointer()
                        .on_click(move |_, window, cx| f(&index, window, cx))
                });
            list = list.child(motion::enter(
                sub_id(&self.id, format!("in-{index}")),
                (0.0, 10.0),
                motion::BASE + position as u64 * 70,
                row,
            ));
        }
        list
    }
}

// ---------------------------------------------------------------------------
// Countdown and clock
// ---------------------------------------------------------------------------

/// Days, hours, minutes and seconds left, each digit dropping in as it changes.
#[derive(IntoElement)]
pub struct Countdown {
    id: ElementId,
    target: SystemTime,
}

impl Countdown {
    pub fn new(id: impl Into<ElementId>, target: SystemTime) -> Self {
        Countdown {
            id: id.into(),
            target,
        }
    }
}

impl RenderOnce for Countdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let left = self
            .target
            .duration_since(SystemTime::now())
            .map(|d| d.as_secs_f64().ceil() as u64)
            .unwrap_or(0);
        if left > 0 {
            tick(sub_id(&self.id, "tick"), window, cx);
        }
        let parts = [
            (left / 86_400, "days"),
            (left / 3600 % 24, "hours"),
            (left / 60 % 60, "min"),
            (left % 60, "sec"),
        ];
        let id = self.id.clone();
        div()
            .id(self.id)
            .flex()
            .flex_none()
            .gap(px(8.0))
            .children(parts.into_iter().map(|(value, unit)| {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .w(px(64.0))
                    .py(px(8.0))
                    .rounded(px(t.radius))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.surface_raised)
                    .child(
                        div()
                            .h(px(34.0))
                            .overflow_hidden()
                            .text_size(px(24.0))
                            .font_weight(FontWeight::BOLD)
                            .child(motion::enter(
                                sub_id(&id, format!("{unit}-{value}")),
                                (0.0, -18.0),
                                300,
                                format!("{value:02}"),
                            )),
                    )
                    .child(div().text_size(px(10.0)).text_color(t.fg_muted).child(unit))
            }))
    }
}

/// An analog face, or digits.
#[derive(IntoElement)]
pub struct Clock {
    id: ElementId,
    utc_offset: i32,
    diameter: f32,
    digital: bool,
    seconds: bool,
}

impl Clock {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Clock {
            id: id.into(),
            utc_offset: 0,
            diameter: 140.0,
            digital: false,
            seconds: true,
        }
    }

    /// Minutes east of UTC, e.g. 60 for Paris in winter.
    pub fn utc_offset(mut self, minutes: i32) -> Self {
        self.utc_offset = minutes;
        self
    }

    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    pub fn digital(mut self, digital: bool) -> Self {
        self.digital = digital;
        self
    }

    pub fn seconds(mut self, seconds: bool) -> Self {
        self.seconds = seconds;
        self
    }
}

impl RenderOnce for Clock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        tick(sub_id(&self.id, "tick"), window, cx);
        let day = now_secs(self.utc_offset).rem_euclid(86_400);
        let (hour, minute, second) = (day / 3600, day / 60 % 60, day % 60);
        let seconds = self.seconds;
        if self.digital {
            let mut text = format!("{hour:02}:{minute:02}");
            if seconds {
                text.push_str(&format!(":{second:02}"));
            }
            return div()
                .flex_none()
                .font_family(t.mono_family.clone())
                .text_size(px(28.0))
                .font_weight(FontWeight::BOLD)
                .child(text)
                .into_any_element();
        }
        let diameter = self.diameter;
        let (face, rim, ink, faint, accent) =
            (t.surface_raised, t.border_strong, t.fg, t.fg_subtle, t.accent);
        div()
            .flex_none()
            .size(px(diameter))
            .child(canvas_of(move |b, window, _| {
                use std::f32::consts::TAU;
                let c = b.center();
                let r = diameter / 2.0;
                draw::disc(window, c, r, rim);
                draw::disc(window, c, r - 2.0, face);
                for i in 0..12 {
                    let a = i as f32 / 12.0 * TAU;
                    let inner = if i % 3 == 0 { r - 14.0 } else { r - 10.0 };
                    draw::line(
                        window,
                        &[draw::polar(c, inner, a), draw::polar(c, r - 6.0, a)],
                        if i % 3 == 0 { 2.5 } else { 1.2 },
                        faint,
                    );
                }
                let mut hand = |turn: f32, length: f32, width: f32, color: Hsla| {
                    let tip = draw::polar(c, r * length, turn * TAU);
                    draw::line(window, &[c, tip], width, color);
                    draw::disc(window, tip, width / 2.0, color);
                };
                hand((day % 43_200) as f32 / 43_200.0, 0.5, 4.5, ink);
                hand((day % 3600) as f32 / 3600.0, 0.72, 3.0, ink);
                if seconds {
                    hand(second as f32 / 60.0, 0.8, 1.5, accent);
                }
                draw::disc(window, c, 4.5, accent);
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::Date;

    #[test]
    fn day_numbers_round_trip_over_leap_years() {
        assert_eq!(Date::new(1970, 1, 1).to_days(), 0);
        for days in -800..30_000 {
            assert_eq!(Date::from_days(days).to_days(), days);
        }
    }

    #[test]
    fn february_follows_the_leap_rule() {
        assert_eq!(Date::days_in(2024, 2), 29);
        assert_eq!(Date::days_in(2100, 2), 28);
        assert_eq!(Date::days_in(2000, 2), 29);
        assert_eq!(Date::new(2025, 2, 31).day, 28);
    }
}
