use glint::{
    components::{
        button::{Button, ButtonVariant, Size},
        charts::*,
    },
    prelude::*,
    state::{keyed, update},
};

use crate::demo::{Demo, column, demo, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("LineChart", "Draws in, tooltip follows", line),
        demo("AreaChart", "Lines with a gradient fill", area),
        demo("BarChart", "Grouped columns", bars),
        demo("StackedBar", "Columns piled up", stacked),
        demo("BarsList", "A ranking", bars_list),
        demo("DonutChart", "Hover a slice", donut),
        demo("PieChart", "Without the hole", pie),
        demo("RadarChart", "Several measures at once", radar),
        demo("RadialBar", "Concentric arcs", radial),
        demo("Gauge", "A needle on a dial", gauge),
        demo("Sparkline", "Tiny trends", sparkline),
        demo("ScatterChart", "Points on two axes", scatter),
        demo("CandlestickChart", "Price periods", candles),
        demo("FunnelChart", "Stages that narrow", funnel),
        demo("Treemap", "Tiles sized by value", treemap),
    ]
}

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

fn visits() -> Series {
    Series::new(
        "Visits",
        vec![120.0, 180.0, 150.0, 240.0, 210.0, 300.0, 280.0, 360.0],
    )
}

fn orders() -> Series {
    Series::new(
        "Orders",
        vec![60.0, 90.0, 110.0, 100.0, 160.0, 150.0, 210.0, 230.0],
    )
}

fn line(window: &mut Window, cx: &mut App) -> AnyElement {
    let run = keyed("run", window, cx, || 0usize);
    let n = *run.read(cx);
    column()
        .child(
            LineChart::new(SharedString::from(format!("ch-line-{n}")))
                .labels(MONTHS)
                .series(visits())
                .series(orders())
                .dots(true),
        )
        .child(
            row().child(
                Button::new("ch-replay")
                    .label("Replay")
                    .icon("rotate-ccw")
                    .size(Size::Sm)
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_, _, cx| update(&run, cx, |n| *n += 1)),
            ),
        )
        .into_any_element()
}

fn area(_: &mut Window, _: &mut App) -> AnyElement {
    AreaChart::new("ch-area")
        .labels(MONTHS)
        .series(visits())
        .series(orders())
        .into_any_element()
}

fn bars(_: &mut Window, _: &mut App) -> AnyElement {
    BarChart::new("ch-bars")
        .labels(MONTHS)
        .series(visits())
        .series(orders())
        .into_any_element()
}

fn stacked(_: &mut Window, _: &mut App) -> AnyElement {
    StackedBar::new("ch-stacked")
        .labels(MONTHS)
        .series(visits())
        .series(orders())
        .into_any_element()
}

fn bars_list(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .w(px(460.0))
        .child(
            BarsList::new("ch-list")
                .item("/home", 8420.0)
                .item("/pricing", 5130.0)
                .item("/docs", 3980.0)
                .item("/blog", 2210.0)
                .item("/contact", 940.0),
        )
        .into_any_element()
}

fn donut(_: &mut Window, _: &mut App) -> AnyElement {
    DonutChart::new("ch-donut")
        .slice("Desktop", 540.0)
        .slice("Mobile", 380.0)
        .slice("Tablet", 120.0)
        .slice("Other", 60.0)
        .center_label("Sessions")
        .into_any_element()
}

fn pie(_: &mut Window, _: &mut App) -> AnyElement {
    PieChart::new("ch-pie")
        .slice("Rust", 62.0)
        .slice("TypeScript", 24.0)
        .slice("Other", 14.0)
        .into_any_element()
}

fn radar(_: &mut Window, _: &mut App) -> AnyElement {
    RadarChart::new("ch-radar")
        .axes(["Speed", "Power", "Range", "Comfort", "Price", "Safety"])
        .series(Series::new("Model A", vec![80.0, 60.0, 70.0, 90.0, 50.0, 85.0]))
        .series(Series::new("Model B", vec![55.0, 90.0, 85.0, 60.0, 75.0, 65.0]))
        .max(100.0)
        .into_any_element()
}

fn radial(_: &mut Window, _: &mut App) -> AnyElement {
    RadialBar::new("ch-radial")
        .item("Move", 82.0)
        .item("Exercise", 64.0)
        .item("Stand", 45.0)
        .into_any_element()
}

fn gauge(window: &mut Window, cx: &mut App) -> AnyElement {
    let speed = keyed("speed", window, cx, || 42.0f32);
    let value = *speed.read(cx);
    column()
        .child(
            Gauge::new("ch-gauge")
                .value(value)
                .label("Load")
                .zone(60.0, Tone::Success)
                .zone(85.0, Tone::Warning)
                .zone(100.0, Tone::Danger),
        )
        .child(
            row().child(
                Button::new("ch-shift")
                    .label("Change load")
                    .size(Size::Sm)
                    .on_click(move |_, _, cx| update(&speed, cx, |v| *v = (*v + 29.0) % 101.0)),
            ),
        )
        .into_any_element()
}

fn sparkline(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .gap_8()
        .child(Sparkline::new(
            "ch-s1",
            vec![3.0, 5.0, 4.0, 8.0, 7.0, 11.0, 10.0, 14.0],
        ))
        .child(
            Sparkline::new("ch-s2", vec![12.0, 11.0, 13.0, 9.0, 8.0, 6.0, 7.0, 4.0])
                .tone(Tone::Danger)
                .area(true),
        )
        .child(
            Sparkline::new("ch-s3", vec![5.0, 9.0, 6.0, 10.0, 7.0, 12.0, 9.0, 13.0])
                .tone(Tone::Success)
                .area(true)
                .size(180.0, 48.0),
        )
        .into_any_element()
}

fn scatter(_: &mut Window, _: &mut App) -> AnyElement {
    let cloud = |seed: u32, lift: f32| -> Vec<(f32, f32)> {
        (0..24u32)
            .map(|i| {
                let a = (i + seed).wrapping_mul(2_654_435_761) >> 25;
                let b = (i + seed + 71).wrapping_mul(2_246_822_519) >> 26;
                (a as f32, a as f32 * 0.6 + b as f32 + lift)
            })
            .collect()
    };
    ScatterChart::new("ch-scatter")
        .group("Group A", cloud(3, 0.0))
        .group("Group B", cloud(41, 45.0))
        .into_any_element()
}

fn candles(_: &mut Window, _: &mut App) -> AnyElement {
    let mut open = 100.0f32;
    let days: Vec<Candle> = (0..30usize)
        .map(|i| {
            let x = i as f32;
            let close = 100.0 + (x * 0.55).sin() * 9.0 + (x * 1.7).sin() * 4.0 + x * 0.5;
            let candle = Candle::new(
                format!("{}", i + 1),
                open,
                open.max(close) + 2.0 + (x * 2.3).sin().abs() * 3.0,
                open.min(close) - 2.0 - (x * 3.1).sin().abs() * 3.0,
                close,
            );
            open = close;
            candle
        })
        .collect();
    CandlestickChart::new("ch-candles", days).into_any_element()
}

fn funnel(_: &mut Window, _: &mut App) -> AnyElement {
    FunnelChart::new("ch-funnel")
        .stage("Visitors", 12000.0)
        .stage("Sign ups", 6400.0)
        .stage("Trials", 3100.0)
        .stage("Paid", 1200.0)
        .into_any_element()
}

fn treemap(_: &mut Window, _: &mut App) -> AnyElement {
    Treemap::new("ch-tree")
        .item("Video", 420.0)
        .item("Photos", 310.0)
        .item("Apps", 180.0)
        .item("Music", 140.0)
        .item("Documents", 90.0)
        .item("Mail", 60.0)
        .item("Other", 35.0)
        .into_any_element()
}
