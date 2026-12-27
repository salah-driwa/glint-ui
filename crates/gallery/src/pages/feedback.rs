use glint::{
    components::{
        button::{Button, ButtonVariant, Size},
        feedback::*,
    },
    prelude::*,
    state::{keyed, update},
};

use crate::demo::{Demo, column, demo, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("Alert", "Boxed messages, dismissible", alert),
        demo("Callout", "A note set into text", callout),
        demo("Progress", "Spring fill, stripes, indeterminate", progress),
        demo("RingProgress", "Circular progress", ring),
        demo("SemiCircleProgress", "Half ring", semi),
        demo("Meter", "Segments with thresholds", meter),
        demo("Spinner", "Ring, dots, bars, pulse, orbit", spinners),
        demo("Skeleton", "Shimmering placeholders", skeleton),
        demo("LoadingOverlay", "Blocks content while loading", overlay),
        demo("EmptyState", "Nothing here yet", empty),
        demo("Result", "A mark that draws itself", result),
        demo("MultiStepLoader", "Stages ticking off", steps),
        demo("StatusDot", "Live indicators", status),
        demo("LiquidGauge", "A filling vessel", liquid),
    ]
}

/// A value from 0 to 1 with buttons to change it.
fn stepper(window: &mut Window, cx: &mut App) -> (f32, AnyElement) {
    let state = keyed("value", window, cx, || 0.6f32);
    let value = *state.read(cx);
    let (less, more) = (state.clone(), state);
    let buttons = row()
        .child(
            Button::new("fb-less")
                .icon("minus")
                .variant(ButtonVariant::Outline)
                .size(Size::Sm)
                .on_click(move |_, _, cx| update(&less, cx, |v| *v = (*v - 0.15).max(0.0))),
        )
        .child(
            Button::new("fb-more")
                .icon("plus")
                .variant(ButtonVariant::Outline)
                .size(Size::Sm)
                .on_click(move |_, _, cx| update(&more, cx, |v| *v = (*v + 0.15).min(1.0))),
        )
        .into_any_element();
    (value, buttons)
}

fn alert(window: &mut Window, cx: &mut App) -> AnyElement {
    let shown = keyed("shown", window, cx, || true);
    let visible = *shown.read(cx);
    let (hide, show) = (shown.clone(), shown);
    column()
        .child(Alert::new("fb-info", "A new version is ready").description("Restart to update."))
        .child(Alert::new("fb-ok", "Payment received").tone(Tone::Success))
        .child(Alert::new("fb-warn", "Storage almost full").tone(Tone::Warning))
        .map(|d| {
            if visible {
                d.child(
                    Alert::new("fb-bad", "Upload failed")
                        .tone(Tone::Danger)
                        .description("The connection dropped.")
                        .on_close(move |_, cx| update(&hide, cx, |s| *s = false)),
                )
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

fn callout(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(
            Callout::new(Tone::Info)
                .title("Good to know")
                .child("Callouts sit inside long text without shouting."),
        )
        .child(
            Callout::new(Tone::Warning)
                .title("Careful")
                .child("This setting applies to every project."),
        )
        .into_any_element()
}

fn progress(window: &mut Window, cx: &mut App) -> AnyElement {
    let (value, buttons) = stepper(window, cx);
    column()
        .child(
            Progress::new("fb-p1")
                .value(value)
                .label("Uploading")
                .show_value(true),
        )
        .child(
            Progress::new("fb-p2")
                .value(value)
                .striped(true)
                .size(Size::Lg)
                .tone(Tone::Success),
        )
        .child(Progress::new("fb-p3").indeterminate(true).size(Size::Sm))
        .child(buttons)
        .into_any_element()
}

fn ring(window: &mut Window, cx: &mut App) -> AnyElement {
    let (value, buttons) = stepper(window, cx);
    column()
        .child(
            row()
                .child(RingProgress::new("fb-r1").value(value).label("done"))
                .child(
                    RingProgress::new("fb-r2")
                        .value(value)
                        .tone(Tone::Success)
                        .diameter(130.0)
                        .thickness(14.0),
                ),
        )
        .child(buttons)
        .into_any_element()
}

fn semi(window: &mut Window, cx: &mut App) -> AnyElement {
    let (value, buttons) = stepper(window, cx);
    column()
        .child(SemiCircleProgress::new("fb-semi").value(value).label("of quota"))
        .child(buttons)
        .into_any_element()
}

fn meter(window: &mut Window, cx: &mut App) -> AnyElement {
    let (value, buttons) = stepper(window, cx);
    column()
        .child(Meter::new("fb-meter").value(value).label("Disk usage"))
        .child(buttons)
        .into_any_element()
}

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

fn empty(_: &mut Window, _: &mut App) -> AnyElement {
    EmptyState::new("fb-empty", "No projects yet")
        .icon("folder-plus")
        .description("Create one to get started.")
        .action(Button::new("fb-create").label("New project").icon("plus"))
        .into_any_element()
}

fn result(window: &mut Window, cx: &mut App) -> AnyElement {
    let run = keyed("run", window, cx, || 0usize);
    let n = *run.read(cx);
    let marks = [
        (Tone::Success, "Done"),
        (Tone::Danger, "Failed"),
        (Tone::Warning, "Check this"),
        (Tone::Info, "For your information"),
    ];
    let mut line = row().justify_around();
    for (i, (tone, title)) in marks.into_iter().enumerate() {
        let id = SharedString::from(format!("fb-result-{i}-{n}"));
        line = line.child(ResultView::new(id, tone, title));
    }
    column()
        .child(line)
        .child(
            row().child(
                Button::new("fb-replay")
                    .label("Replay")
                    .icon("rotate-ccw")
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_, _, cx| update(&run, cx, |n| *n += 1)),
            ),
        )
        .into_any_element()
}

fn steps(window: &mut Window, cx: &mut App) -> AnyElement {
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
        .child(MultiStepLoader::new("fb-steps", names).current(current))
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

fn status(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .gap_6()
        .child(StatusDot::new("fb-d1", Tone::Success).pulse(true).label("Online"))
        .child(StatusDot::new("fb-d2", Tone::Warning).label("Away"))
        .child(StatusDot::new("fb-d3", Tone::Danger).pulse(true).label("Down"))
        .child(StatusDot::new("fb-d4", Tone::Neutral).label("Offline"))
        .into_any_element()
}

fn liquid(window: &mut Window, cx: &mut App) -> AnyElement {
    let (value, buttons) = stepper(window, cx);
    column()
        .child(
            row().child(LiquidGauge::new("fb-l1").value(value)).child(
                LiquidGauge::new("fb-l2")
                    .value(value)
                    .tone(Tone::Accent)
                    .diameter(160.0),
            ),
        )
        .child(buttons)
        .into_any_element()
}
