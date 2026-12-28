use glint::{
    components::{
        button::{Button, ButtonVariant, Size},
        charts::*,
        controls::{SegmentedControl, Slider, Switch},
        pickers::Select,
    },
    prelude::*,
    reveal::{Easing, Entrance, Motion},
    state::{keyed, update},
};

use crate::demo::{Demo, column, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("LineChart", "Draws along, then the dots pop", line),
        demo("AreaChart", "Rises from the baseline", area),
        demo("BarChart", "Columns grow one after another", bars),
        demo("StackedBar", "Columns piled up", stacked),
        demo("BarsList", "A ranking", bars_list),
        demo("ChartAxes", "Formats, fixed axis, target line and own tooltip", axes),
        demo("HorizontalBars", "Bars run sideways, coloured one by one", sideways),
        demo("SankeyDiagram", "Flows between nodes", sankey),
        demo("HalfDonut", "Part of a turn, clickable slices", half_donut),
        demo("DonutChart", "Sweeps, then the slices part", donut),
        demo("PieChart", "Without the hole", pie),
        demo("RadarChart", "Grows from the centre", radar),
        demo("RadialBar", "Concentric arcs", radial),
        demo("Gauge", "A needle that swings", gauge),
        demo("Sparkline", "Tiny trends", sparkline),
        demo("ScatterChart", "Points on two axes", scatter),
        demo("CandlestickChart", "Price periods", candles),
        demo("FunnelChart", "Stages that narrow", funnel),
        demo("Treemap", "Tiles sized by value", treemap),
    ]
}

/// What the controls above a chart currently say.
#[derive(Clone)]
struct Knobs {
    entrance: usize,
    easing: usize,
    palette: usize,
    duration: f32,
    curve: usize,
    on: Vec<bool>,
    amount: Vec<f32>,
    /// Raised to replay the entrance.
    run: u32,
    /// Raised to change the numbers.
    shuffle: u32,
}

impl Knobs {
    fn curve(&self) -> Curve {
        Curve::ALL[self.curve]
    }

    fn colors(&self) -> Vec<Hsla> {
        let hexes: &[u32] = match self.palette {
            1 => &[0x0ea5e9, 0x14b8a6, 0x6366f1, 0x22d3ee, 0x3b82f6, 0x2dd4bf],
            2 => &[0xf97316, 0xec4899, 0xf59e0b, 0xef4444, 0xa855f7, 0xfb7185],
            _ => &[],
        };
        hexes.iter().map(|&h| gpui::rgb(h).into()).collect()
    }

    /// `base`, nudged differently after every shuffle.
    fn value(&self, ix: usize, base: f32) -> f32 {
        if self.shuffle == 0 {
            return base;
        }
        let wave = (self.shuffle as f32 * 7.31 + ix as f32 * 2.17).sin();
        (base * (1.0 + 0.4 * wave)).round()
    }
}

/// Which controls a demo offers besides entrance, easing, duration, colours and replay.
struct Spec {
    key: &'static str,
    curve: bool,
    shuffle: bool,
    toggles: &'static [(&'static str, bool)],
    /// `(name, start, min, max, step)`.
    sliders: &'static [(&'static str, f32, f32, f32, f32)],
}

const BARE: Spec = Spec {
    key: "",
    curve: false,
    shuffle: true,
    toggles: &[],
    sliders: &[],
};

fn playground(
    spec: Spec,
    window: &mut Window,
    cx: &mut App,
    chart: impl FnOnce(SharedString, Motion, &Knobs) -> AnyElement,
) -> AnyElement {
    let key = spec.key;
    let id = move |part: &str| SharedString::from(format!("{key}-{part}"));
    let state = keyed(id("knobs"), window, cx, || Knobs {
        entrance: Entrance::ALL
            .iter()
            .position(|e| *e == Entrance::Grow)
            .unwrap_or(0),
        easing: 0,
        palette: 0,
        duration: 900.0,
        curve: 0,
        on: spec.toggles.iter().map(|t| t.1).collect(),
        amount: spec.sliders.iter().map(|s| s.1).collect(),
        run: 0,
        shuffle: 0,
    });
    let knobs = state.read(cx).clone();
    let motion = Motion::new(Entrance::ALL[knobs.entrance])
        .easing(Easing::ALL[knobs.easing])
        .duration(knobs.duration as u64);

    let (entrance, easing, palette, replay, shuffle) = (
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
        state.clone(),
    );
    let top = row()
        .child(
            Select::new(id("entrance"), Entrance::ALL.map(Entrance::name))
                .width(140.0)
                .selected(Some(knobs.entrance))
                .on_change(move |v, _, cx| {
                    update(&entrance, cx, |k| {
                        k.entrance = *v;
                        k.run += 1;
                    })
                }),
        )
        .child(
            Select::new(id("easing"), Easing::ALL.map(Easing::name))
                .width(120.0)
                .selected(Some(knobs.easing))
                .on_change(move |v, _, cx| {
                    update(&easing, cx, |k| {
                        k.easing = *v;
                        k.run += 1;
                    })
                }),
        )
        .child(
            Select::new(id("palette"), ["Theme colours", "Ocean", "Sunset"])
                .width(150.0)
                .selected(Some(knobs.palette))
                .on_change(move |v, _, cx| update(&palette, cx, |k| k.palette = *v)),
        )
        .child(
            Button::new(id("replay"))
                .label("Replay")
                .icon("rotate-ccw")
                .size(Size::Sm)
                .variant(ButtonVariant::Outline)
                .on_click(move |_, _, cx| update(&replay, cx, |k| k.run += 1)),
        )
        .when(spec.shuffle, |d| {
            d.child(
                Button::new(id("shuffle"))
                    .label("New data")
                    .icon("shuffle")
                    .size(Size::Sm)
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_, _, cx| update(&shuffle, cx, |k| k.shuffle += 1)),
            )
        });

    let mut settings = row().gap_4();
    if spec.curve {
        let state = state.clone();
        let mut curve = SegmentedControl::new(id("curve"))
            .item_width(70.0)
            .selected(knobs.curve)
            .on_change(move |v, _, cx| update(&state, cx, |k| k.curve = *v));
        for c in Curve::ALL {
            curve = curve.item(c.name());
        }
        settings = settings.child(curve);
    }
    for (i, (name, _)) in spec.toggles.iter().enumerate() {
        let state = state.clone();
        settings = settings.child(
            Switch::new(id(name))
                .label(*name)
                .size(Size::Sm)
                .checked(knobs.on[i])
                .on_change(move |v, _, cx| update(&state, cx, |k| k.on[i] = *v)),
        );
    }

    let mut sliders = row().gap_6();
    let all = std::iter::once(("Duration ms", knobs.duration, 200.0, 2400.0, 100.0, None)).chain(
        spec.sliders
            .iter()
            .enumerate()
            .map(|(i, s)| (s.0, knobs.amount[i], s.2, s.3, s.4, Some(i))),
    );
    for (name, value, min, max, step, slot) in all {
        let state = state.clone();
        sliders = sliders.child(
            column()
                .gap_1()
                .child(label(format!("{name}: {}", (value * 100.0).round() / 100.0), cx))
                .child(
                    Slider::new(id(name))
                        .width(130.0)
                        .range(min, max)
                        .step(step)
                        .value(value)
                        .on_change(move |v, _, cx| {
                            update(&state, cx, |k| match slot {
                                Some(i) => k.amount[i] = *v,
                                None => k.duration = *v,
                            })
                        }),
                ),
        );
    }

    let drawn = chart(id(&format!("chart-{}", knobs.run)), motion, &knobs);
    column()
        .w_full()
        .child(top)
        .child(settings)
        .child(sliders)
        .child(div().w_full().pt_2().child(drawn))
        .into_any_element()
}

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];

fn series(k: &Knobs, name: &'static str, offset: usize, values: [f32; 8]) -> Series {
    Series::new(
        name,
        values
            .iter()
            .enumerate()
            .map(|(i, v)| k.value(i + offset, *v))
            .collect::<Vec<_>>(),
    )
}

fn visits(k: &Knobs) -> Series {
    series(
        k,
        "Visits",
        0,
        [120.0, 180.0, 150.0, 240.0, 210.0, 300.0, 280.0, 360.0],
    )
}

fn orders(k: &Knobs) -> Series {
    series(
        k,
        "Orders",
        11,
        [60.0, 90.0, 110.0, 100.0, 160.0, 150.0, 210.0, 230.0],
    )
}

const LINE_TOGGLES: &[(&str, bool)] = &[
    ("Dots", true),
    ("Values", false),
    ("Grid", true),
    ("Axis", true),
    ("Legend", true),
    ("Tooltip", true),
];

fn lines(chart: LineChart, motion: Motion, k: &Knobs) -> AnyElement {
    chart
        .motion(motion)
        .colors(k.colors())
        .labels(MONTHS)
        .series(visits(k))
        .series(orders(k))
        .curve(k.curve())
        .dots(k.on[0])
        .values(k.on[1])
        .grid(k.on[2])
        .axis(k.on[3])
        .legend(k.on[4])
        .tooltip(k.on[5])
        .stroke(k.amount[0])
        .height(k.amount[1])
        .into_any_element()
}

fn line(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-line",
        curve: true,
        toggles: LINE_TOGGLES,
        sliders: &[
            ("Stroke", 2.0, 1.0, 6.0, 0.5),
            ("Height", 220.0, 120.0, 360.0, 10.0),
        ],
        ..BARE
    };
    playground(spec, window, cx, |id, motion, k| {
        lines(LineChart::new(id), motion, k)
    })
}

fn area(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-area",
        curve: true,
        toggles: LINE_TOGGLES,
        sliders: &[
            ("Stroke", 2.0, 0.0, 6.0, 0.5),
            ("Height", 220.0, 120.0, 360.0, 10.0),
            ("Fill", 0.34, 0.05, 0.9, 0.05),
        ],
        ..BARE
    };
    playground(spec, window, cx, |id, motion, k| {
        lines(AreaChart::new(id).fill_opacity(k.amount[2]), motion, k)
    })
}

fn columns(chart: BarChart, motion: Motion, k: &Knobs) -> AnyElement {
    chart
        .motion(motion)
        .colors(k.colors())
        .labels(MONTHS)
        .series(visits(k))
        .series(orders(k))
        .values(k.on[0])
        .grid(k.on[1])
        .axis(k.on[2])
        .legend(k.on[3])
        .tooltip(k.on[4])
        .radius(k.amount[0])
        .gap(k.amount[1])
        .group_width(k.amount[2])
        .into_any_element()
}

const BAR_SPEC: Spec = Spec {
    toggles: &[
        ("Values", false),
        ("Grid", true),
        ("Axis", true),
        ("Legend", true),
        ("Tooltip", true),
    ],
    sliders: &[
        ("Radius", 4.0, 0.0, 16.0, 1.0),
        ("Gap", 2.0, 0.0, 10.0, 1.0),
        ("Width", 0.68, 0.2, 0.95, 0.05),
    ],
    ..BARE
};

fn bars(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-bars",
        ..BAR_SPEC
    };
    playground(spec, window, cx, |id, motion, k| {
        columns(BarChart::new(id), motion, k)
    })
}

fn stacked(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-stacked",
        ..BAR_SPEC
    };
    playground(spec, window, cx, |id, motion, k| {
        columns(StackedBar::new(id), motion, k)
    })
}

fn bars_list(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-list",
        toggles: &[("Values", true)],
        sliders: &[
            ("Bar height", 30.0, 18.0, 48.0, 2.0),
            ("Radius", 6.0, 0.0, 24.0, 1.0),
        ],
        ..BARE
    };
    playground(spec, window, cx, |id, motion, k| {
        let mut list = BarsList::new(id)
            .motion(motion)
            .colors(k.colors())
            .values(k.on[0])
            .bar_height(k.amount[0])
            .radius(k.amount[1]);
        let pages = [
            ("/home", 8420.0),
            ("/pricing", 5130.0),
            ("/docs", 3980.0),
            ("/blog", 2210.0),
            ("/contact", 940.0),
        ];
        for (i, (name, value)) in pages.into_iter().enumerate() {
            list = list.item(name, k.value(i, value));
        }
        div().w(px(460.0)).child(list).into_any_element()
    })
}

fn donut(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-donut",
        toggles: &[("Values", true), ("Legend", true)],
        sliders: &[
            ("Thickness", 0.34, 0.1, 0.6, 0.02),
            ("Gap", 2.0, 0.0, 10.0, 1.0),
            ("Size", 200.0, 140.0, 300.0, 10.0),
        ],
        ..BARE
    };
    playground(spec, window, cx, |id, motion, k| {
        let mut chart = DonutChart::new(id)
            .motion(motion)
            .colors(k.colors())
            .values(k.on[0])
            .legend(k.on[1])
            .hole(1.0 - k.amount[0])
            .gap(k.amount[1])
            .diameter(k.amount[2])
            .center_label("Sessions");
        let devices = [
            ("Desktop", 540.0),
            ("Mobile", 380.0),
            ("Tablet", 120.0),
            ("Other", 60.0),
        ];
        for (i, (name, value)) in devices.into_iter().enumerate() {
            chart = chart.slice(name, k.value(i, value));
        }
        chart.into_any_element()
    })
}

fn pie(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-pie",
        toggles: &[("Values", true), ("Legend", true), ("Tooltip", true)],
        sliders: &[("Gap", 3.0, 0.0, 12.0, 1.0)],
        ..BARE
    };
    playground(spec, window, cx, |id, motion, k| {
        PieChart::new(id)
            .motion(motion)
            .colors(k.colors())
            .values(k.on[0])
            .legend(k.on[1])
            .tooltip(k.on[2])
            .gap(k.amount[0])
            .slice("Rust", k.value(0, 62.0))
            .slice("TypeScript", k.value(1, 24.0))
            .slice("Other", k.value(2, 14.0))
            .into_any_element()
    })
}

fn radar(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-radar",
        toggles: &[
            ("Dots", true),
            ("Grid", true),
            ("Axis", true),
            ("Legend", true),
            ("Tooltip", true),
        ],
        sliders: &[
            ("Rings", 4.0, 1.0, 8.0, 1.0),
            ("Stroke", 2.0, 0.5, 5.0, 0.5),
            ("Fill", 0.22, 0.0, 0.7, 0.02),
        ],
        ..BARE
    };
    playground(spec, window, cx, |id, motion, k| {
        let model = |name: &'static str, offset: usize, values: [f32; 6]| {
            Series::new(
                name,
                values
                    .iter()
                    .enumerate()
                    .map(|(i, v)| k.value(i + offset, *v).min(100.0))
                    .collect::<Vec<_>>(),
            )
        };
        RadarChart::new(id)
            .motion(motion)
            .colors(k.colors())
            .axes(["Speed", "Power", "Range", "Comfort", "Price", "Safety"])
            .series(model("Model A", 0, [80.0, 60.0, 70.0, 90.0, 50.0, 85.0]))
            .series(model("Model B", 9, [55.0, 90.0, 85.0, 60.0, 75.0, 65.0]))
            .max(100.0)
            .dots(k.on[0])
            .grid(k.on[1])
            .axis(k.on[2])
            .legend(k.on[3])
            .tooltip(k.on[4])
            .rings(k.amount[0] as usize)
            .stroke(k.amount[1])
            .fill_opacity(k.amount[2])
            .into_any_element()
    })
}

fn radial(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-radial",
        toggles: &[("Track", true), ("Legend", true)],
        sliders: &[("Thickness", 14.0, 4.0, 24.0, 1.0), ("Gap", 5.0, 0.0, 14.0, 1.0)],
        ..BARE
    };
    playground(spec, window, cx, |id, motion, k| {
        RadialBar::new(id)
            .motion(motion)
            .colors(k.colors())
            .track(k.on[0])
            .legend(k.on[1])
            .thickness(k.amount[0])
            .gap(k.amount[1])
            .item("Move", k.value(0, 82.0).min(100.0))
            .item("Exercise", k.value(1, 64.0).min(100.0))
            .item("Stand", k.value(2, 45.0).min(100.0))
            .into_any_element()
    })
}

fn gauge(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-gauge",
        shuffle: false,
        toggles: &[
            ("Needle", true),
            ("Overshoot", true),
            ("Zones", true),
            ("Values", true),
        ],
        sliders: &[
            ("Load", 72.0, 0.0, 100.0, 1.0),
            ("Ticks", 11.0, 0.0, 31.0, 1.0),
            ("Thickness", 14.0, 6.0, 28.0, 1.0),
        ],
        ..BARE
    };
    playground(spec, window, cx, |id, motion, k| {
        let mut gauge = Gauge::new(id)
            .motion(motion)
            .colors(k.colors())
            .diameter(220.0)
            .label("Load")
            .needle(k.on[0])
            .overshoot(k.on[1])
            .values(k.on[3])
            .value(k.amount[0])
            .ticks(k.amount[1] as usize)
            .thickness(k.amount[2]);
        if k.on[2] {
            gauge = gauge
                .zone(60.0, Tone::Success)
                .zone(85.0, Tone::Warning)
                .zone(100.0, Tone::Danger);
        }
        gauge.into_any_element()
    })
}

fn sparkline(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-spark",
        curve: true,
        toggles: &[("Area", true), ("Dots", false), ("End dot", true)],
        sliders: &[("Stroke", 2.0, 1.0, 4.0, 0.25)],
        ..BARE
    };
    playground(spec, window, cx, |id, motion, k| {
        let runs = [
            (Tone::Accent, [3.0, 5.0, 4.0, 8.0, 7.0, 11.0, 10.0, 14.0]),
            (Tone::Danger, [12.0, 11.0, 13.0, 9.0, 8.0, 6.0, 7.0, 4.0]),
            (Tone::Success, [5.0, 9.0, 6.0, 10.0, 7.0, 12.0, 9.0, 13.0]),
        ];
        let mut shown = row().gap_8().pt_4();
        for (n, (tone, values)) in runs.into_iter().enumerate() {
            let values: Vec<f32> = values
                .iter()
                .enumerate()
                .map(|(i, v)| k.value(i + n * 9, *v))
                .collect();
            // The first colour of the palette wins over the tone, so pass it only when chosen.
            let colors = k.colors().into_iter().skip(n).take(1);
            shown = shown.child(
                Sparkline::new(SharedString::from(format!("{id}-{n}")), values)
                    .motion(motion)
                    .colors(colors)
                    .tone(tone)
                    .size(190.0, 52.0)
                    .curve(k.curve())
                    .area(k.on[0])
                    .dots(k.on[1])
                    .end_dot(k.on[2])
                    .stroke(k.amount[0]),
            );
        }
        shown.into_any_element()
    })
}

fn scatter(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-scatter",
        toggles: &[("Grid", true), ("Axis", true), ("Legend", true)],
        sliders: &[("Radius", 4.5, 2.0, 10.0, 0.5)],
        ..BARE
    };
    playground(spec, window, cx, |id, motion, k| {
        let cloud = |seed: u32, lift: f32| -> Vec<(f32, f32)> {
            (0..24u32)
                .map(|i| {
                    let a = (i + seed).wrapping_mul(2_654_435_761) >> 25;
                    let b = (i + seed + 71).wrapping_mul(2_246_822_519) >> 26;
                    let y = a as f32 * 0.6 + b as f32 + lift;
                    (a as f32, k.value((i + seed) as usize, y))
                })
                .collect()
        };
        ScatterChart::new(id)
            .motion(motion)
            .colors(k.colors())
            .grid(k.on[0])
            .axis(k.on[1])
            .legend(k.on[2])
            .radius(k.amount[0])
            .group("Group A", cloud(3, 0.0))
            .group("Group B", cloud(41, 45.0))
            .into_any_element()
    })
}

fn candles(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-candles",
        toggles: &[("Grid", true), ("Axis", true), ("Tooltip", true)],
        sliders: &[("Body", 0.6, 0.2, 0.95, 0.05), ("Radius", 1.5, 0.0, 8.0, 0.5)],
        ..BARE
    };
    playground(spec, window, cx, |id, motion, k| {
        let phase = k.shuffle as f32 * 1.9;
        let mut open = 100.0f32;
        let days: Vec<Candle> = (0..30usize)
            .map(|i| {
                let x = i as f32;
                let close = 100.0 + (x * 0.55 + phase).sin() * 9.0 + (x * 1.7 + phase).sin() * 4.0 + x * 0.5;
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
        CandlestickChart::new(id, days)
            .motion(motion)
            .colors(k.colors().into_iter().take(2))
            .grid(k.on[0])
            .axis(k.on[1])
            .tooltip(k.on[2])
            .body_width(k.amount[0])
            .radius(k.amount[1])
            .into_any_element()
    })
}

fn funnel(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-funnel",
        toggles: &[("Legend", true), ("Values", true)],
        sliders: &[
            ("Stage height", 40.0, 24.0, 64.0, 2.0),
            ("Gap", 2.0, 0.0, 12.0, 1.0),
        ],
        ..BARE
    };
    playground(spec, window, cx, |id, motion, k| {
        let mut chart = FunnelChart::new(id)
            .motion(motion)
            .colors(k.colors())
            .legend(k.on[0])
            .values(k.on[1])
            .stage_height(k.amount[0])
            .gap(k.amount[1]);
        let stages = [
            ("Visitors", 12000.0),
            ("Sign ups", 6400.0),
            ("Trials", 3100.0),
            ("Paid", 1200.0),
        ];
        for (i, (name, value)) in stages.into_iter().enumerate() {
            chart = chart.stage(name, k.value(i, value));
        }
        chart.into_any_element()
    })
}

fn treemap(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-tree",
        toggles: &[("Values", true), ("Tooltip", true)],
        sliders: &[("Radius", 8.0, 0.0, 20.0, 1.0), ("Gap", 3.0, 0.0, 12.0, 1.0)],
        ..BARE
    };
    playground(spec, window, cx, |id, motion, k| {
        let mut chart = Treemap::new(id)
            .motion(motion)
            .colors(k.colors())
            .values(k.on[0])
            .tooltip(k.on[1])
            .radius(k.amount[0])
            .gap(k.amount[1]);
        let items = [
            ("Video", 420.0),
            ("Photos", 310.0),
            ("Apps", 180.0),
            ("Music", 140.0),
            ("Documents", 90.0),
            ("Mail", 60.0),
            ("Other", 35.0),
        ];
        for (i, (name, value)) in items.into_iter().enumerate() {
            chart = chart.item(name, k.value(i, value));
        }
        chart.into_any_element()
    })
}

fn axes(_window: &mut Window, _cx: &mut App) -> AnyElement {
    const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    column()
        .child(
            LineChart::new("latency")
                .labels(DAYS)
                .series(Series::new("p95", [180.0, 220.0, 205.0, 340.0, 260.0, 190.0, 175.0]))
                .format(|v| format!("{v:.0} ms"))
                .axis_width(48.0)
                .y_domain(0.0, 400.0)
                .ticks(8)
                .dashed_grid()
                .reference_line(250.0, "Budget")
                .tooltip_content(|day, _, cx| {
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(Icon::new("clock").size(12.0).color(cx.theme().accent))
                        .child(DAYS[day])
                }),
        )
        .into_any_element()
}

fn sideways(_window: &mut Window, cx: &mut App) -> AnyElement {
    let t = cx.theme().clone();
    let (bad, good) = (t.danger, t.success);
    BarChart::new("growth")
        .horizontal()
        .labels(["Europe", "North America", "Asia Pacific", "Latin America"])
        .series(Series::new("Growth", [18.0, 11.0, 27.0, 4.0]))
        .color_by(move |_, _, v| {
            if v < 10.0 {
                Some(bad)
            } else if v > 20.0 {
                Some(good)
            } else {
                None
            }
        })
        .format(|v| format!("{v:.0}%"))
        .reference_line(15.0, "Target")
        .values(true)
        .into_any_element()
}

fn sankey(_window: &mut Window, _cx: &mut App) -> AnyElement {
    SankeyDiagram::new("budget")
        .link("Sales", "Revenue", 70.0)
        .link("Services", "Revenue", 30.0)
        .link("Revenue", "Costs", 60.0)
        .link("Revenue", "Profit", 40.0)
        .link("Costs", "Salaries", 40.0)
        .link("Costs", "Hosting", 20.0)
        .format(|v| format!("${v:.0}k"))
        .into_any_element()
}

fn half_donut(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("half-picked", window, cx, || SharedString::from("Click a slice"));
    let text = picked.read(cx).clone();
    let set = picked.clone();
    column()
        .child(
            DonutChart::new("storage")
                .slice("Photos", 48.0)
                .slice("Video", 30.0)
                .colored_slice("Free", 22.0, cx.theme().border_strong)
                .start_angle(-90.0)
                .sweep(180.0)
                .format(|v| format!("{v:.0} GB"))
                .on_select(move |i, _, cx| {
                    let text = format!("Slice {}", i + 1);
                    update(&set, cx, |p| *p = text.into());
                }),
        )
        .child(label(text, cx))
        .into_any_element()
}
