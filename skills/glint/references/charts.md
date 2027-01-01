# `glint::components::charts`

## API

### Curve

How a line travels between its points.

```rust
Curve::{Smooth, Linear, Step}
```

### Series

A named run of numbers.

```rust
pub fn new(name: impl Into<SharedString>, values: impl Into<Vec<f32>>) -> Self
pub fn color(mut self, color: Hsla) -> Self
```

### LineChart

Lines over evenly spaced labels; `.area(true)` fills under them.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn labels<T: Into<SharedString>>(mut self, labels: impl IntoIterator<Item = T>) -> Self
pub fn series(mut self, series: Series) -> Self
pub fn smooth(mut self, smooth: bool) -> Self
```

### AreaChart

A [`LineChart`] with the area filled.

```rust
pub fn new(id: impl Into<ElementId>) -> LineChart
```

### BarChart

Columns per label: side by side, or `.stacked(true)`.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn labels<T: Into<SharedString>>(mut self, labels: impl IntoIterator<Item = T>) -> Self
pub fn series(mut self, series: Series) -> Self
pub fn horizontal(mut self) -> Self
pub fn color_by(mut self, f: impl Fn(usize, usize, f32) -> Option<Hsla> + 'static) -> Self
```

### BarFill

How the bars of a [`BarChart`] are filled.

```rust
BarFill::{Solid, Gradient, Hatched, HatchedFocus}
```

### StackedBar

A [`BarChart`] with its series piled up.

```rust
pub fn new(id: impl Into<ElementId>) -> BarChart
```

### BarsList

Horizontal labelled bars, a ranking.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn format(mut self, f: impl Fn(f32) -> String + 'static) -> Self
pub fn item(mut self, label: impl Into<SharedString>, value: f32) -> Self
```

### DonutChart

Parts of a whole. Hovering a slice pops it out, dims the rest and names it.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn slice(mut self, label: impl Into<SharedString>, value: f32) -> Self
pub fn colored_slice(mut self, label: impl Into<SharedString>, value: f32, color: Hsla) -> Self
pub fn start_angle(mut self, degrees: f32) -> Self
pub fn sweep(mut self, degrees: f32) -> Self
pub fn format(mut self, f: impl Fn(f32) -> String + 'static) -> Self
pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
pub fn hole(mut self, hole: f32) -> Self
pub fn center_label(mut self, label: impl Into<SharedString>) -> Self
```

### PieChart

A [`DonutChart`] without the hole.

```rust
pub fn new(id: impl Into<ElementId>) -> DonutChart
```

### RadarChart

Several measures on spokes around a centre.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn axes<T: Into<SharedString>>(mut self, axes: impl IntoIterator<Item = T>) -> Self
pub fn series(mut self, series: Series) -> Self
pub fn max(mut self, max: f32) -> Self
```

### RadialBar

Concentric progress arcs, one per item, against a shared maximum.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(mut self, label: impl Into<SharedString>, value: f32) -> Self
```

### Gauge

A dial whose needle swings to its value.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn range(mut self, min: f32, max: f32) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn zone(mut self, upper: f32, tone: Tone) -> Self
```

### TickGauge

A dial made of tick marks: the ticks up to the value light up and a knob rides the end. For a score out of 100 in a stat tile.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn range(mut self, min: f32, max: f32) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
```

### Sparkline

A tiny trend line for a table cell or a stat card.

```rust
pub fn new(id: impl Into<ElementId>, values: impl Into<Vec<f32>>) -> Self
pub fn size(mut self, width: f32, height: f32) -> Self
```

### ScatterChart

Points on two number axes.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn group(mut self, name: impl Into<SharedString>, points: impl Into<Vec<(f32, f32)>>) -> Self
```

### Candle

One period of a price.

```rust
pub fn new(label: impl Into<SharedString>, open: f32, high: f32, low: f32, close: f32) -> Self
```

### CandlestickChart

Open, high, low and close per period. `.colors([up, down])` overrides green and red.

```rust
pub fn new(id: impl Into<ElementId>, candles: impl Into<Vec<Candle>>) -> Self
```

### FunnelChart

Stages that narrow, with the share kept from the first.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn stage(mut self, label: impl Into<SharedString>, value: f32) -> Self
```

### Treemap

Nested share shown as tiles sized by value.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(mut self, label: impl Into<SharedString>, value: f32) -> Self
```

### SankeyDiagram

Flows between named nodes, as wide as they are large. Hovering names a node or a flow.  Layout, drawing and hover are `gpui-component`'s `SankeyChart` (Apache-2.0), in the Glint palette.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn link(mut self, from: impl Into<SharedString>, to: impl Into<SharedString>, value: f32) -> Self
pub fn colors(mut self, colors: impl IntoIterator<Item = Hsla>) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn node_width(mut self, width: f32) -> Self
pub fn node_padding(mut self, padding: f32) -> Self
pub fn format(mut self, f: impl Fn(f32) -> String + 'static) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### LineChart

```rust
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
```

### AreaChart

```rust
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
```

### BarChart

```rust
fn bars(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-bars",
        ..BAR_SPEC
    };
    playground(spec, window, cx, |id, motion, k| {
        columns(BarChart::new(id), motion, k)
    })
}
```

### StackedBar

```rust
fn stacked(window: &mut Window, cx: &mut App) -> AnyElement {
    let spec = Spec {
        key: "ch-stacked",
        ..BAR_SPEC
    };
    playground(spec, window, cx, |id, motion, k| {
        columns(StackedBar::new(id), motion, k)
    })
}
```

### BarsList

```rust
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
```

### ChartAxes

```rust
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
```

### HorizontalBars

```rust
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
```

### SankeyDiagram

```rust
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
```

### HalfDonut

```rust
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
```

### DonutChart

```rust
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
```

### PieChart

```rust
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
```

### RadarChart

```rust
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
```

### RadialBar

```rust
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
```

### Gauge

```rust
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
```

### Sparkline

```rust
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
```

### ScatterChart

```rust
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
```

### CandlestickChart

```rust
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
```

### FunnelChart

```rust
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
```

### Treemap

```rust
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
```
