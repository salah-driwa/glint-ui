use glint::{
    components::{
        button::{Button, ButtonVariant, Size},
        motion_fx::*,
    },
    prelude::*,
    state::{keyed, update},
};

use crate::demo::{Demo, column, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("FadeIn", "Fade and slide from any side", fade_in),
        demo("Stagger", "Children arrive one after another", stagger),
        demo("Presence", "Animates in, and out before leaving", presence),
        demo("Marquee", "Endless scroll that stops under the pointer", marquee),
        demo("AnimatedList", "New rows push the old ones down", animated_list),
        demo("BorderBeam", "A comet running round the border", border_beam),
        demo("ShineBorder", "A shimmering border", shine_border),
        demo("SpotlightCard", "Light that follows the pointer", spotlight),
        demo("GlowCard", "Border lights up near the pointer", glow),
        demo("LiftCard", "Rises on hover", lift),
        demo("FlipCard", "Click to turn it over", flip),
        demo("CardStack", "Click to deal the top card", stack),
        demo("ExpandableCard", "Opens to show the details", expandable),
        demo("Carousel", "Arrows, dots, drag and autoplay", carousel),
        demo(
            "Carousel, several",
            "Three at once; your state, or focus it and use the arrows",
            carousel_many,
        ),
        demo("CompareSlider", "Drag the divider between two views", compare),
        demo("Confetti", "A burst of paper", confetti),
        demo("Particles", "Linked dots that avoid the pointer", particles),
        demo("Meteors", "Falling streaks", meteors),
        demo("OrbitingIcons", "Icons circling on rings", orbit),
        demo("AnimatedBeam", "Light travelling between nodes", beam),
        demo("Magnetic", "Leans toward the pointer", magnetic),
        demo("Lens", "A magnifying glass", lens),
    ]
}

/// A stage with a button that draws it afresh; `stage` gets a number to put in its ids.
fn replayable(
    name: &'static str,
    window: &mut Window,
    cx: &mut App,
    stage: impl FnOnce(usize, &App) -> AnyElement,
) -> AnyElement {
    let runs = keyed("replay", window, cx, || 0usize);
    let run = *runs.read(cx);
    column()
        .child(stage(run, cx))
        .child(
            row().child(
                Button::new(SharedString::from(format!("mfx-replay-{name}")))
                    .label("Replay")
                    .icon("rotate-ccw")
                    .variant(ButtonVariant::Outline)
                    .size(Size::Sm)
                    .on_click(move |_, _, cx| update(&runs, cx, |n| *n += 1)),
            ),
        )
        .into_any_element()
}

/// A plain block to move around.
fn tile(text: impl Into<SharedString>, cx: &App) -> gpui::Div {
    let t = cx.theme();
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .px_4()
        .py_3()
        .rounded(px(t.radius))
        .border_1()
        .border_color(t.border)
        .bg(t.surface_raised)
        .child(text.into())
}

/// A title over a muted line.
fn words(title: &'static str, body: &'static str, cx: &App) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
        .child(
            div()
                .text_size(px(12.0))
                .text_color(cx.theme().fg_muted)
                .child(body),
        )
}

fn fade_in(window: &mut Window, cx: &mut App) -> AnyElement {
    replayable("fade", window, cx, |run, cx| {
        row()
            .child(FadeIn::new(("mfx-fade-up", run)).child(tile("From below", cx)))
            .child(
                FadeIn::new(("mfx-fade-left", run))
                    .from(Enter::Left)
                    .delay(150)
                    .child(tile("From the left", cx)),
            )
            .child(
                FadeIn::new(("mfx-fade-down", run))
                    .from(Enter::Above)
                    .delay(300)
                    .child(tile("From above", cx)),
            )
            .into_any_element()
    })
}

fn stagger(window: &mut Window, cx: &mut App) -> AnyElement {
    replayable("stagger", window, cx, |run, cx| {
        Stagger::new(("mfx-stagger", run))
            .row()
            .children(
                ["Plan", "Design", "Build", "Test", "Ship"].map(|step| tile(step, cx).into_any_element()),
            )
            .into_any_element()
    })
}

fn presence(window: &mut Window, cx: &mut App) -> AnyElement {
    let open = keyed("open", window, cx, || true);
    let shown = *open.read(cx);
    column()
        .child(
            row().child(
                Button::new("mfx-presence-toggle")
                    .label(if shown { "Hide" } else { "Show" })
                    .size(Size::Sm)
                    .on_click(move |_, _, cx| update(&open, cx, |o| *o = !*o)),
            ),
        )
        .child(
            div().h(px(52.0)).child(
                Presence::new("mfx-presence")
                    .open(shown)
                    .child(row().child(tile("Saved to your library", cx))),
            ),
        )
        .into_any_element()
}

fn marquee(_window: &mut Window, _cx: &mut App) -> AnyElement {
    fn tags(names: &'static [&'static str]) -> impl Fn(&mut Window, &mut App) -> Vec<AnyElement> {
        move |_, cx| {
            names
                .iter()
                .map(|name| tile(*name, cx).into_any_element())
                .collect()
        }
    }
    column()
        .child(Marquee::new(
            "mfx-marquee",
            tags(&["Fast", "Native", "Typed", "Themed", "Animated"]),
        ))
        .child(
            Marquee::new(
                "mfx-marquee-back",
                tags(&["Windows", "macOS", "Linux", "No webview"]),
            )
            .reverse()
            .speed(28.0),
        )
        .into_any_element()
}

fn animated_list(window: &mut Window, cx: &mut App) -> AnyElement {
    const NEWS: [(&str, &str); 4] = [
        ("credit-card", "Payment received"),
        ("user", "New teammate joined"),
        ("message-square", "Someone replied to you"),
        ("cloud", "Backup finished"),
    ];
    let feed = keyed("feed", window, cx, || vec![2usize, 1, 0]);
    let items = feed.read(cx).clone();
    let t = cx.theme().clone();
    let mut list = AnimatedList::new("mfx-list");
    for n in items {
        let (icon, text) = NEWS[n % NEWS.len()];
        list = list.item(
            n.to_string(),
            tile(text, cx)
                .justify_start()
                .gap_3()
                .h_full()
                .w_full()
                .child(Icon::new(icon).color(t.accent)),
        );
    }
    column()
        .child(
            row().child(
                Button::new("mfx-list-add")
                    .label("Add notification")
                    .icon("plus")
                    .size(Size::Sm)
                    .on_click(move |_, _, cx| {
                        update(&feed, cx, |f| {
                            let next = f.first().map_or(0, |n| n + 1);
                            f.insert(0, next);
                            f.truncate(8);
                        })
                    }),
            ),
        )
        .child(div().w(px(340.0)).child(list))
        .into_any_element()
}

fn border_beam(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .child(BorderBeam::new("mfx-beam-border").width(280.0).child(words(
            "Pro plan",
            "Everything in Free, and unlimited projects.",
            cx,
        )))
        .into_any_element()
}

fn shine_border(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .child(ShineBorder::new("mfx-shine").width(280.0).child(words(
            "Early access",
            "The border keeps catching the light.",
            cx,
        )))
        .into_any_element()
}

fn spotlight(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .child(SpotlightCard::new("mfx-spot-a").width(240.0).child(words(
            "Analytics",
            "Move the pointer over this card.",
            cx,
        )))
        .child(SpotlightCard::new("mfx-spot-b").width(240.0).child(words(
            "Automation",
            "A soft light goes where you go.",
            cx,
        )))
        .into_any_element()
}

fn glow(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .child(GlowCard::new("mfx-glow-a").width(240.0).child(words(
            "Secure",
            "The nearest edge lights up.",
            cx,
        )))
        .child(GlowCard::new("mfx-glow-b").width(240.0).child(words(
            "Reliable",
            "Try moving along the border.",
            cx,
        )))
        .into_any_element()
}

fn lift(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .child(
            LiftCard::new("mfx-lift-a")
                .width(220.0)
                .child(words("Starter", "Hover to lift.", cx)),
        )
        .child(
            LiftCard::new("mfx-lift-b")
                .width(220.0)
                .child(words("Studio", "The shadow deepens too.", cx)),
        )
        .into_any_element()
}

fn flip(_window: &mut Window, cx: &mut App) -> AnyElement {
    let face = |title, body, cx: &App| words(title, body, cx).size_full().items_center().justify_center();
    row()
        .child(
            FlipCard::new("mfx-flip")
                .front(face("Question", "Click to see the answer", cx))
                .back(face("Answer", "Forty two", cx)),
        )
        .into_any_element()
}

fn stack(_window: &mut Window, _cx: &mut App) -> AnyElement {
    CardStack::new("mfx-stack", 4, |ix, _, cx| {
        let (title, body) = [
            ("Monday", "Review the roadmap"),
            ("Tuesday", "Pair on the renderer"),
            ("Wednesday", "Write the docs"),
            ("Thursday", "Release day"),
        ][ix % 4];
        words(title, body, cx).p_4().into_any_element()
    })
    .into_any_element()
}

fn expandable(_window: &mut Window, cx: &mut App) -> AnyElement {
    ExpandableCard::new("mfx-expand", "Order 1042")
        .subtitle("3 items, shipping tomorrow")
        .child(tile("Aluminium bracket x 12", cx))
        .child(tile("Spacer ring x 40", cx))
        .child(tile("Cover plate x 4", cx))
        .into_any_element()
}

fn carousel(_window: &mut Window, _cx: &mut App) -> AnyElement {
    div()
        .w(px(440.0))
        .child(
            Carousel::new("mfx-carousel", 4, |ix, _, cx| {
                let t = cx.theme();
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(t.series(ix).opacity(0.18))
                    .text_size(px(28.0))
                    .font_weight(FontWeight::BOLD)
                    .child(format!("Slide {}", ix + 1))
                    .into_any_element()
            })
            .autoplay(4.0),
        )
        .into_any_element()
}

fn compare(_window: &mut Window, cx: &mut App) -> AnyElement {
    let t = cx.theme().clone();
    let side = |name: &'static str, fill: Hsla| {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(fill)
            .text_size(px(22.0))
            .font_weight(FontWeight::BOLD)
            .child(name)
    };
    CompareSlider::new("mfx-compare")
        .before(side("Before the polish", t.surface_sunken))
        .after(side("After the polish", motion::mix(t.surface, t.accent, 0.3)))
        .into_any_element()
}

fn confetti(window: &mut Window, cx: &mut App) -> AnyElement {
    let fired = keyed("fired", window, cx, || 0usize);
    let count = *fired.read(cx);
    div()
        .flex()
        .justify_center()
        .py(px(60.0))
        .child(
            Confetti::new("mfx-confetti").fire(count).child(
                Button::new("mfx-confetti-fire")
                    .label("Celebrate")
                    .icon("party-popper")
                    .on_click(move |_, _, cx| update(&fired, cx, |n| *n += 1)),
            ),
        )
        .into_any_element()
}

fn particles(_window: &mut Window, _cx: &mut App) -> AnyElement {
    Particles::new("mfx-particles")
        .child(
            div()
                .text_size(px(22.0))
                .font_weight(FontWeight::BOLD)
                .child("Move your pointer"),
        )
        .into_any_element()
}

fn meteors(_window: &mut Window, _cx: &mut App) -> AnyElement {
    Meteors::new("mfx-meteors")
        .child(
            div()
                .text_size(px(22.0))
                .font_weight(FontWeight::BOLD)
                .child("Meteor shower"),
        )
        .into_any_element()
}

fn orbit(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .justify_center()
        .child(
            OrbitingIcons::new("mfx-orbit")
                .ring(60.0, 12.0, &["mail", "bell", "star"])
                .ring(108.0, -20.0, &["cloud", "database", "cpu", "globe"]),
        )
        .into_any_element()
}

fn beam(_window: &mut Window, cx: &mut App) -> AnyElement {
    column()
        .child(
            AnimatedBeam::new("mfx-nodes")
                .node(0.08, 0.15, "github")
                .node(0.08, 0.5, "mail")
                .node(0.08, 0.85, "database")
                .node(0.5, 0.5, "sparkles")
                .node(0.92, 0.5, "user")
                .link(0, 3, -30.0)
                .link(1, 3, 0.0)
                .link(2, 3, 30.0)
                .link(3, 4, 0.0),
        )
        .child(label("Sources flow into the model, then on to you.", cx))
        .into_any_element()
}

fn magnetic(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .child(Magnetic::new("mfx-magnet-a").child(Button::new("mfx-magnet-button").label("Come closer")))
        .child(
            Magnetic::new("mfx-magnet-b").strength(0.6).child(
                Button::new("mfx-magnet-icon")
                    .icon("heart")
                    .variant(ButtonVariant::Soft)
                    .size(Size::Lg)
                    .pill(),
            ),
        )
        .into_any_element()
}

fn lens(_window: &mut Window, _cx: &mut App) -> AnyElement {
    Lens::new("mfx-lens", 360.0, 180.0, |scale, _, cx| {
        let t = cx.theme();
        let mut page = div().relative().size_full();
        for y in 0..6 {
            for x in 0..12 {
                page = page.child(
                    div()
                        .absolute()
                        .left(px((14.0 + x as f32 * 30.0) * scale))
                        .top(px((12.0 + y as f32 * 30.0) * scale))
                        .size(px(6.0 * scale))
                        .rounded_full()
                        .bg(t.series(x + y).opacity(0.6)),
                );
            }
        }
        page.child(
            div()
                .absolute()
                .left(px(70.0 * scale))
                .top(px(74.0 * scale))
                .whitespace_nowrap()
                .text_size(px(15.0 * scale))
                .font_weight(FontWeight::BOLD)
                .child("The details are in here"),
        )
        .into_any_element()
    })
    .into_any_element()
}

fn carousel_many(window: &mut Window, cx: &mut App) -> AnyElement {
    let at = keyed("at", window, cx, || 0usize);
    let now = *at.read(cx);
    column()
        .w(px(480.0))
        .child(
            Carousel::new("mfx-many", 8, |ix, _, cx| {
                div()
                    .size_full()
                    .p_1()
                    .child(tile(format!("{}", ix + 1), cx).size_full())
                    .into_any_element()
            })
            .height(110.0)
            .per_view(3)
            .index(now)
            .on_change(move |to, _, cx| {
                let to = *to;
                update(&at, cx, |s| *s = to);
            }),
        )
        .child(label(format!("First shown: {}", now + 1), cx))
        .into_any_element()
}
