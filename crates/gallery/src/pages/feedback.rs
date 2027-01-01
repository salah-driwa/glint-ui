use glint::{
    components::{
        button::{Button, ButtonVariant, Size},
        controls::{SegmentedControl, Switch},
        feedback::*,
        loading::{Load, nothing},
        pictures::{art_url, web_picture},
        pickers::Select,
        skeletons,
    },
    prelude::*,
    reveal::{self, Entrance, Motion},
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
        demo("Screen skeletons", "Whole screens before they load", screen_skeletons),
        demo("Load", "Loading, failed and empty, in one place", load_states),
        demo("Web pictures", "Shimmer until the picture arrives", web_pictures),
    ]
}

// ------------------------------------------------------------ controls shared by these pages

/// A row of exclusive options; returns the chosen position.
pub(super) fn choice<const N: usize>(
    id: &'static str,
    names: [&'static str; N],
    initial: usize,
    window: &mut Window,
    cx: &mut App,
) -> (usize, AnyElement) {
    let state = keyed(id, window, cx, || initial);
    let chosen = *state.read(cx);
    let mut control = SegmentedControl::new(id).selected(chosen).item_width(74.0);
    for name in names {
        control = control.item(name);
    }
    let control = control.on_change(move |ix, _, cx| {
        let ix = *ix;
        update(&state, cx, |s| *s = ix);
    });
    (chosen, control.into_any_element())
}

pub(super) fn toggle(
    id: &'static str,
    text: &'static str,
    initial: bool,
    window: &mut Window,
    cx: &mut App,
) -> (bool, AnyElement) {
    let state = keyed(id, window, cx, || initial);
    let on = *state.read(cx);
    let control = Switch::new(id)
        .label(text)
        .checked(on)
        .on_change(move |v, _, cx| {
            let v = *v;
            update(&state, cx, |s| *s = v);
        });
    (on, control.into_any_element())
}

pub(super) const TONES: [Tone; 5] = [
    Tone::Accent,
    Tone::Success,
    Tone::Warning,
    Tone::Danger,
    Tone::Info,
];
pub(super) const TONE_NAMES: [&str; 5] = ["Accent", "Success", "Warning", "Danger", "Info"];
pub(super) const SIZES: [Size; 3] = [Size::Sm, Size::Md, Size::Lg];
pub(super) const SIZE_NAMES: [&str; 3] = ["Small", "Medium", "Large"];

const ENTRANCES: [(&str, Option<Entrance>); 8] = [
    ("Toolbar choice", None),
    ("None", Some(Entrance::None)),
    ("Fade", Some(Entrance::Fade)),
    ("Rise", Some(Entrance::Rise)),
    ("Drop", Some(Entrance::Drop)),
    ("Slide left", Some(Entrance::SlideLeft)),
    ("Slide right", Some(Entrance::SlideRight)),
    ("Grow", Some(Entrance::Grow)),
];

/// An entrance picker with a replay button. Until one is picked, the toolbar's motion is used.
pub(super) fn arrival(window: &mut Window, cx: &mut App) -> (Motion, AnyElement) {
    let state = keyed("arrival", window, cx, || 0usize);
    let chosen = *state.read(cx);
    let mut motion = reveal::defaults(cx);
    if let Some(entrance) = ENTRANCES[chosen].1 {
        motion = motion.entrance(entrance);
    }
    let controls = row()
        .child(
            Select::new("arrival-entrance", ENTRANCES.map(|e| e.0))
                .selected(Some(chosen))
                .width(160.0)
                .on_change(move |ix, _, cx| {
                    let ix = *ix;
                    update(&state, cx, |s| *s = ix);
                    reveal::replay(cx);
                }),
        )
        .child(
            Button::new("arrival-replay")
                .label("Replay")
                .icon("rotate-ccw")
                .variant(ButtonVariant::Ghost)
                .size(Size::Sm)
                .on_click(|_, _, cx| reveal::replay(cx)),
        )
        .into_any_element();
    (motion, controls)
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

// On the desktop the gallery loads through `desktop::PictureCache`; a browser shows the fallback
// for generated art, since nothing there serves it.
fn web_pictures(_: &mut Window, _: &mut App) -> AnyElement {
    row()
        .child(web_picture(&art_url(7, 320, 180), 240.0, 135.0, 12.0))
        .child(web_picture("https://example.invalid/missing.png", 135.0, 135.0, 12.0))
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
