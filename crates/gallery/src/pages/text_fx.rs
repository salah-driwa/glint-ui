use glint::{
    components::{
        button::{Button, ButtonVariant, Size},
        text_fx::*,
    },
    prelude::*,
    state::{keyed, update},
};

use crate::demo::{Demo, column, demo, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("Typewriter", "Types, pauses, deletes and types again", typewriter),
        demo("TextGenerate", "Words appear one by one", generate),
        demo("FlipWords", "A word that keeps changing", flip_words),
        demo("NumberTicker", "Counts up to each new value", ticker),
        demo("RollingDigits", "Odometer digits", rolling),
        demo("SplitText", "Letters rise into place", split),
        demo("GradientText", "Theme colours across the text", gradient),
        demo("ShinyText", "A passing band of light", shiny),
        demo("GlitchText", "Bursts of colour split and torn lines", glitch),
        demo("DecryptedText", "Scrambled characters settle", decrypted),
        demo("WaveText", "Letters ride a wave", wave),
        demo("MarkerHighlight", "A marker stroke drawn behind words", marker),
        demo("SparklesText", "Twinkles around a title", sparkles),
        demo("SplitFlap", "Departure board", split_flap),
    ]
}

/// A stage with a button that draws it afresh; `stage` gets a number to put in its ids.
fn replayable(
    name: &'static str,
    window: &mut Window,
    cx: &mut App,
    stage: impl FnOnce(usize) -> AnyElement,
) -> AnyElement {
    let runs = keyed("replay", window, cx, || 0usize);
    let run = *runs.read(cx);
    column()
        .child(stage(run))
        .child(
            row().child(
                Button::new(SharedString::from(format!("tfx-replay-{name}")))
                    .label("Replay")
                    .icon("rotate-ccw")
                    .variant(ButtonVariant::Outline)
                    .size(Size::Sm)
                    .on_click(move |_, _, cx| update(&runs, cx, |n| *n += 1)),
            ),
        )
        .into_any_element()
}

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

fn generate(window: &mut Window, cx: &mut App) -> AnyElement {
    replayable("generate", window, cx, |run| {
        TextGenerate::new(
            ("tfx-generate", run),
            "Every word fades in and settles a few pixels upward, so a paragraph reads as if it were being written for you.",
        )
        .into_any_element()
    })
}

fn flip_words(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .child(div().text_size(px(24.0)).child("Make it"))
        .child(FlipWords::new(
            "tfx-flip",
            ["faster", "smoother", "native", "yours"],
        ))
        .into_any_element()
}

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

fn split(window: &mut Window, cx: &mut App) -> AnyElement {
    replayable("split", window, cx, |run| {
        SplitText::new(("tfx-split", run), "Hello, one letter after another").into_any_element()
    })
}

fn gradient(_window: &mut Window, _cx: &mut App) -> AnyElement {
    column()
        .child(GradientText::new("tfx-gradient", "A still gradient headline"))
        .child(GradientText::new("tfx-gradient-moving", "And one that drifts").animated())
        .into_any_element()
}

fn shiny(_window: &mut Window, _cx: &mut App) -> AnyElement {
    ShinyText::new("tfx-shiny", "Thinking about your question...").into_any_element()
}

fn glitch(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .child(GlitchText::new("tfx-glitch", "SYSTEM FAULT"))
        .into_any_element()
}

fn decrypted(window: &mut Window, cx: &mut App) -> AnyElement {
    replayable("decrypted", window, cx, |run| {
        DecryptedText::new(("tfx-decrypted", run), "Access granted. Welcome back, operator.")
            .into_any_element()
    })
}

fn wave(_window: &mut Window, _cx: &mut App) -> AnyElement {
    WaveText::new("tfx-wave", "Riding the wave").into_any_element()
}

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

fn sparkles(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .child(SparklesText::new("tfx-sparkles", "Brand new"))
        .into_any_element()
}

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
