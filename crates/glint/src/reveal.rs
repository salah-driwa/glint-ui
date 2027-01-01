//! Entrances the caller can choose, played when a thing first scrolls into view.
//!
//! - `Motion` says how: entrance style, easing, duration, delay, stagger. Unset parts come from the
//!   app-wide default (`set_defaults`).
//! - `Appear` wraps any element with an entrance.
//! - Components that draw themselves (charts) use `on_view` and `Motion::progress`.

use std::time::Duration;

use web_time::Instant;

use gpui::{
    Animation, AnyElement, App, Bounds, Element, ElementId, Global, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, ParentElement, Pixels, RenderOnce, Styled, Window, canvas, div, px,
};

use crate::{
    motion,
    state::{keyed, sub_id},
};

/// How something arrives.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Entrance {
    None,
    Fade,
    #[default]
    Rise,
    Drop,
    SlideLeft,
    SlideRight,
    /// Uncovered from left to right (charts, bars, text).
    Wipe,
    /// Grows from its base (bars, arcs, areas).
    Grow,
}

impl Entrance {
    pub const ALL: [Entrance; 8] = [
        Entrance::None,
        Entrance::Fade,
        Entrance::Rise,
        Entrance::Drop,
        Entrance::SlideLeft,
        Entrance::SlideRight,
        Entrance::Wipe,
        Entrance::Grow,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Entrance::None => "None",
            Entrance::Fade => "Fade",
            Entrance::Rise => "Rise",
            Entrance::Drop => "Drop",
            Entrance::SlideLeft => "Slide left",
            Entrance::SlideRight => "Slide right",
            Entrance::Wipe => "Wipe",
            Entrance::Grow => "Grow",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Easing {
    /// Quick start, long soft landing.
    #[default]
    Smooth,
    Expo,
    InOut,
    /// Overshoots a little.
    Back,
    Elastic,
    Linear,
}

impl Easing {
    pub const ALL: [Easing; 6] = [
        Easing::Smooth,
        Easing::Expo,
        Easing::InOut,
        Easing::Back,
        Easing::Elastic,
        Easing::Linear,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Easing::Smooth => "Smooth",
            Easing::Expo => "Expo",
            Easing::InOut => "In-out",
            Easing::Back => "Back",
            Easing::Elastic => "Elastic",
            Easing::Linear => "Linear",
        }
    }

    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            // cubic-bezier(0.2, 0.7, 0.2, 1)
            Easing::Smooth => bezier(0.2, 0.7, 0.2, 1.0, t),
            Easing::Expo => motion::ease_out_expo(t),
            Easing::InOut => motion::ease_in_out_cubic(t),
            Easing::Back => motion::ease_out_back(t),
            Easing::Elastic => motion::ease_out_elastic(t),
            Easing::Linear => t,
        }
    }
}

/// CSS `cubic-bezier(x1, y1, x2, y2)` at time `x`.
pub fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let at = |a: f32, b: f32, s: f32| {
        let r = 1.0 - s;
        3.0 * r * r * s * a + 3.0 * r * s * s * b + s * s * s
    };
    // The x curve only rises, so halving the range finds the parameter.
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..20 {
        let mid = (low + high) / 2.0;
        if at(x1, x2, mid) < x {
            low = mid;
        } else {
            high = mid;
        }
    }
    at(y1, y2, (low + high) / 2.0)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Motion {
    pub entrance: Entrance,
    pub easing: Easing,
    pub duration_ms: u64,
    pub delay_ms: u64,
    /// Wait between one item and the next.
    pub stagger_ms: u64,
}

impl Default for Motion {
    fn default() -> Self {
        Motion {
            entrance: Entrance::Rise,
            easing: Easing::Smooth,
            duration_ms: 600,
            delay_ms: 80,
            stagger_ms: 60,
        }
    }
}

impl Motion {
    pub fn new(entrance: Entrance) -> Self {
        Motion {
            entrance,
            ..Motion::default()
        }
    }

    pub fn entrance(mut self, entrance: Entrance) -> Self {
        self.entrance = entrance;
        self
    }

    pub fn easing(mut self, easing: Easing) -> Self {
        self.easing = easing;
        self
    }

    pub fn duration(mut self, ms: u64) -> Self {
        self.duration_ms = ms;
        self
    }

    pub fn delay(mut self, ms: u64) -> Self {
        self.delay_ms = ms;
        self
    }

    pub fn stagger(mut self, ms: u64) -> Self {
        self.stagger_ms = ms;
        self
    }

    fn total_ms(&self, count: usize) -> u64 {
        let after = self.stagger_ms * count.saturating_sub(1) as u64;
        (self.delay_ms + self.duration_ms + after).max(1)
    }

    pub(crate) fn length_ms(&self, count: usize) -> u64 {
        self.total_ms(count)
    }

    /// The clock for `count` items; pass its value to `progress`.
    pub fn animation(&self, count: usize) -> Animation {
        Animation::new(Duration::from_millis(self.total_ms(count)))
    }

    /// Eased progress of item `ix` when the clock of `count` items reads `t` (0 to 1).
    pub fn progress(&self, t: f32, ix: usize, count: usize) -> f32 {
        if self.entrance == Entrance::None {
            return 1.0;
        }
        let now = t * self.total_ms(count) as f32;
        let start = (self.delay_ms + self.stagger_ms * ix as u64) as f32;
        self.easing.apply((now - start) / self.duration_ms.max(1) as f32)
    }

    /// Fade and shift `el` for progress `v`. Wipe and Grow are for components that draw
    /// themselves; on a plain element they fade.
    pub fn style<E: Styled>(&self, el: E, v: f32) -> E {
        let away = 1.0 - v;
        let fade = v.clamp(0.0, 1.0);
        match self.entrance {
            Entrance::None => el,
            Entrance::Fade | Entrance::Wipe | Entrance::Grow => el.opacity(fade),
            Entrance::Rise => el.top(px(18.0 * away)).opacity(fade),
            Entrance::Drop => el.top(px(-18.0 * away)).opacity(fade),
            Entrance::SlideLeft => el.left(px(32.0 * away)).opacity(fade),
            Entrance::SlideRight => el.left(px(-32.0 * away)).opacity(fade),
        }
    }
}

/// App-wide motion choices; a settings screen changes these.
#[derive(Clone, Copy)]
struct Defaults {
    motion: Motion,
    /// Play again each time a thing scrolls back into view.
    repeat: bool,
    /// Raised to play every entrance again.
    round: u64,
}

impl Global for Defaults {}

fn all(cx: &App) -> Defaults {
    cx.try_global::<Defaults>().copied().unwrap_or(Defaults {
        motion: Motion::default(),
        repeat: false,
        round: 0,
    })
}

fn change(cx: &mut App, f: impl FnOnce(&mut Defaults)) {
    let mut next = all(cx);
    f(&mut next);
    cx.set_global(next);
    cx.refresh_windows();
}

pub fn defaults(cx: &App) -> Motion {
    all(cx).motion
}

pub fn set_defaults(motion: Motion, cx: &mut App) {
    change(cx, |d| {
        d.motion = motion;
        d.round += 1;
    });
}

pub fn repeats(cx: &App) -> bool {
    all(cx).repeat
}

pub fn set_repeats(repeat: bool, cx: &mut App) {
    change(cx, |d| d.repeat = repeat);
}

/// Play every entrance on screen again.
pub fn replay(cx: &mut App) {
    change(cx, |d| d.round += 1);
}

/// Whether a component has been on screen, and the id its entrance should use.
pub struct OnView {
    /// The component being watched.
    pub id: ElementId,
    seen: gpui::Entity<bool>,
    pub shown: bool,
    /// Changes when the entrance should start again.
    pub key: ElementId,
}

impl OnView {
    /// Play the entrance again whenever `replay` changes (when it is set).
    pub fn replayed(mut self, replay: &Option<gpui::SharedString>) -> Self {
        if let Some(key) = replay {
            self.key = sub_id(&self.key, key);
        }
        self
    }

    /// Put this inside a `.relative()` parent covering the component.
    pub fn probe(&self) -> impl IntoElement + use<> {
        let seen = self.seen.clone();
        canvas(
            move |bounds, window, cx| {
                let view = window.content_mask().bounds;
                // A thin strip showing at the edge does not count.
                let edge = px(24.0).min(bounds.size.height / 2.0);
                let visible = bounds.bottom() - edge > view.top() && bounds.top() + edge < view.bottom();
                let was = *seen.read(cx);
                let gone = bounds.bottom() < view.top() || bounds.top() > view.bottom();
                let now = if visible {
                    true
                } else if gone && repeats(cx) {
                    false
                } else {
                    was
                };
                if now != was {
                    seen.update(cx, |s, _| *s = now);
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

pub fn on_view(id: &ElementId, window: &mut Window, cx: &mut App) -> OnView {
    let seen = keyed(sub_id(id, "seen"), window, cx, || false);
    let shown = *seen.read(cx);
    let round = all(cx).round;
    OnView {
        id: id.clone(),
        seen,
        shown,
        key: sub_id(id, format!("reveal-{round}-{shown}")),
    }
}

/// Like GPUI's `with_animation`, but the element id never changes, so state held by children
/// survives a replay. The clock restarts when `key` changes and `f` gets 0 to 1 over `ms`.
pub(crate) fn played<E: IntoElement + 'static>(
    element: E,
    id: ElementId,
    key: ElementId,
    ms: u64,
    f: impl Fn(E, f32) -> E + 'static,
) -> Played<E> {
    Played {
        id,
        key,
        ms,
        element: Some(element),
        animator: Box::new(f),
    }
}

pub(crate) struct Played<E> {
    id: ElementId,
    key: ElementId,
    ms: u64,
    element: Option<E>,
    animator: Box<dyn Fn(E, f32) -> E>,
}

impl<E: IntoElement + 'static> Element for Played<E> {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let key = self.key.clone();
        let started = window.with_element_state(
            global_id.expect("Played has an id"),
            |state: Option<(ElementId, Instant)>, _| {
                let state = match state {
                    Some((old, start)) if old == key => (old, start),
                    _ => (key, Instant::now()),
                };
                (state.1, state)
            },
        );
        let t = if cx.reduce_motion() {
            1.0
        } else {
            (started.elapsed().as_secs_f32() * 1000.0 / self.ms.max(1) as f32).min(1.0)
        };
        if t < 1.0 {
            window.request_animation_frame();
        }
        let element = self.element.take().expect("laid out once");
        let mut element = (self.animator)(element, t).into_any_element();
        (element.request_layout(window, cx), element)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

/// `Appear::new("stats").child(card)`, or with `.motion(..)` to choose the entrance.
/// `.index(2, 4)` staggers it as the third of four.
#[derive(IntoElement)]
pub struct Appear {
    id: ElementId,
    motion: Option<Motion>,
    index: usize,
    count: usize,
    children: Vec<AnyElement>,
}

impl Appear {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Appear {
            id: id.into(),
            motion: None,
            index: 0,
            count: 1,
            children: Vec::new(),
        }
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn index(mut self, index: usize, count: usize) -> Self {
        self.index = index;
        self.count = count;
        self
    }
}

impl ParentElement for Appear {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Appear {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let (index, count, shown) = (self.index, self.count, view.shown);
        let body = div().relative().flex_1().children(self.children);
        div()
            .relative()
            .flex()
            .flex_col()
            .child(view.probe())
            .child(played(
                body,
                sub_id(&view.id, "appear"),
                view.key.clone(),
                how.length_ms(count),
                move |el, t| {
                    let v = if shown {
                        how.progress(t, index, count)
                    } else if how.entrance == Entrance::None {
                        1.0
                    } else {
                        0.0
                    };
                    how.style(el, v)
                },
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bezier_keeps_its_ends_and_only_rises() {
        assert!(bezier(0.2, 0.7, 0.2, 1.0, 0.0).abs() < 1e-3);
        assert!((bezier(0.2, 0.7, 0.2, 1.0, 1.0) - 1.0).abs() < 1e-3);
        let steps: Vec<f32> = (0..=20).map(|i| Easing::Smooth.apply(i as f32 / 20.0)).collect();
        assert!(steps.windows(2).all(|w| w[1] >= w[0]));
    }

    #[test]
    fn every_easing_starts_at_zero_and_ends_at_one() {
        for easing in Easing::ALL {
            assert!(easing.apply(0.0).abs() < 0.01, "{}", easing.name());
            assert!((easing.apply(1.0) - 1.0).abs() < 0.01, "{}", easing.name());
        }
    }

    #[test]
    fn later_items_wait_for_the_stagger() {
        let how = Motion::default()
            .easing(Easing::Linear)
            .delay(0)
            .duration(100)
            .stagger(100);
        // Halfway through a 200 ms run of two items: the first has landed, the second starts.
        assert!((how.progress(0.5, 0, 2) - 1.0).abs() < 1e-3);
        assert!(how.progress(0.5, 1, 2).abs() < 1e-3);
        assert!((how.progress(1.0, 1, 2) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn no_entrance_is_already_finished() {
        assert_eq!(Motion::new(Entrance::None).progress(0.0, 3, 5), 1.0);
    }
}
