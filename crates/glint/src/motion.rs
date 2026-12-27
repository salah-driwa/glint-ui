//! One motion language: a few springs, a few durations, and entrance helpers.
//!
//! Two tools:
//! - Value changes (switch knob, tab pill, hover lift): `with_spring(id, motion::spring(cfg, target), ..)`.
//!   Retargeting keeps the velocity, so fast repeated clicks stay smooth.
//! - Entrances and loops: `with_animation(id, motion::once(ms), ..)`. Change the id to replay.

use std::time::Duration;

use gpui::{
    Animation, AnimationElement, AnimationExt as _, Div, ElementId, Hsla, IntoElement, ParentElement, Rgba,
    SpringAnimation, SpringConfig, Styled as _, div, px,
};

pub const FAST: u64 = 140;
pub const BASE: u64 = 220;
pub const SLOW: u64 = 420;

/// Quick and firm: knobs, ticks, pressed states.
pub const SNAPPY: SpringConfig = SpringConfig::new(520.0, 36.0, 1.0);
/// The default: menus, pills, panels.
pub const SMOOTH: SpringConfig = SpringConfig::new(300.0, 32.0, 1.0);
/// Visible overshoot: playful things.
pub const BOUNCY: SpringConfig = SpringConfig::new(380.0, 20.0, 1.0);
/// Slow and soft: large surfaces, numbers.
pub const GENTLE: SpringConfig = SpringConfig::new(140.0, 24.0, 1.0);

pub fn spring(config: SpringConfig, target: f32) -> SpringAnimation<f32> {
    SpringAnimation::new(config).to(target)
}

/// Plays once, fast start and soft landing.
pub fn once(ms: u64) -> Animation {
    Animation::new(Duration::from_millis(ms)).with_easing(ease_out_expo)
}

/// Plays once at a constant rate, for when the caller shapes the curve itself.
pub fn linear(ms: u64) -> Animation {
    Animation::new(Duration::from_millis(ms))
}

/// Repeats for ever, `t` from 0 to 1. Every user of the same length stays in step.
pub fn looping(ms: u64) -> Animation {
    Animation::new(Duration::from_millis(ms)).repeat_synced()
}

pub fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn ease_out_expo(t: f32) -> f32 {
    if t >= 1.0 {
        1.0
    } else {
        1.0 - 2f32.powf(-10.0 * t.max(0.0))
    }
}

pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Goes a little past the target and settles back.
pub fn ease_out_back(t: f32) -> f32 {
    const OVER: f32 = 1.6;
    let u = t.clamp(0.0, 1.0) - 1.0;
    1.0 + (OVER + 1.0) * u * u * u + OVER * u * u
}

pub fn ease_out_elastic(t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    2f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * (std::f32::consts::TAU / 3.0)).sin() + 1.0
}

pub fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

pub fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a, b) = (a.to_rgb(), b.to_rgb());
    let t = t.clamp(0.0, 1.0);
    Rgba {
        r: lerp(a.r, b.r, t),
        g: lerp(a.g, b.g, t),
        b: lerp(a.b, b.b, t),
        a: lerp(a.a, b.a, t),
    }
    .into()
}

/// Where item `ix` of a staggered entrance is when the whole run is at `t` (0 to 1).
pub fn stagger(t: f32, ix: usize, count: usize) -> f32 {
    let count = count.max(1) as f32;
    let start = 0.5 * ix as f32 / count;
    ease_out_expo(((t - start) / 0.5).clamp(0.0, 1.0))
}

/// Fade in while sliding from `(dx, dy)` pixels away. The child keeps its place in the layout.
pub fn enter(
    id: impl Into<ElementId>,
    (dx, dy): (f32, f32),
    ms: u64,
    child: impl IntoElement,
) -> AnimationElement<Div> {
    div()
        .relative()
        .child(child)
        .with_animation(id, once(ms), move |el, t| {
            el.left(px(dx * (1.0 - t))).top(px(dy * (1.0 - t))).opacity(t)
        })
}
