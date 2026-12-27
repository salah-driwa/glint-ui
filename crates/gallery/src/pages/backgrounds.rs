use glint::{
    fx::{Effect, Shader},
    prelude::*,
};

use crate::demo::{Demo, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("Shader engine", "Your own function of (u, v, time)", engine),
        demo("Aurora", "Curtains of light", aurora),
        demo("Plasma", "Classic moving plasma", plasma),
        demo("Waves", "Layered rolling waves", waves),
        demo("Silk", "Folding cloth with a sheen", silk),
        demo("Iridescence", "Oil film; follows the mouse a little", iridescence),
        demo("MetaBalls", "Blobs that merge; the mouse adds one", meta_balls),
        demo("Vortex", "Spiral arms", vortex),
        demo(
            "Starfield",
            "Flying through stars; steer with the mouse",
            starfield,
        ),
        demo("Noise / Grain", "Film grain over a gradient", grain),
        demo("Dither", "Ordered dithering of a moving cloud", dither),
        demo("GridGlow", "A grid lit around the mouse", grid_glow),
        demo(
            "DotField",
            "Dots that swell and move away from the mouse",
            dot_field,
        ),
        demo("Ripple", "Water rings; hover to make more", ripple),
        demo("LightRays", "Beams from above", light_rays),
        demo("Topography", "Drifting contour lines", topography),
        demo(
            "LiquidGlass",
            "A bending lens, from BoardLocal; move the mouse",
            liquid_glass,
        ),
    ]
}

fn stage(effect: Effect) -> AnyElement {
    Shader::effect("shader", effect)
        .rounded_corners(12.0)
        .w_full()
        .h(px(220.0))
        .into_any_element()
}

fn engine(_: &mut Window, cx: &mut App) -> AnyElement {
    let shade = |u: f32, v: f32, t: f32| {
        let ring = (((u - 0.5).hypot(v - 0.5) * 30.0 - t * 3.0).sin() + 1.0) / 2.0;
        [u * ring, v * ring, ring, 1.0]
    };
    let custom = Shader::new("custom", shade)
        .rounded_corners(12.0)
        .w(px(260.0))
        .h(px(150.0));
    let still = Shader::new("still", shade)
        .animate(false)
        .rounded_corners(12.0)
        .w(px(260.0))
        .h(px(150.0));
    let fg = cx.theme().accent_fg;
    let on_top = Shader::effect("on-top", Effect::Aurora)
        .rounded_corners(12.0)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .w(px(260.0))
        .h(px(150.0))
        .text_color(fg)
        .child(
            div()
                .text_size(px(20.0))
                .font_weight(FontWeight::BOLD)
                .child("Children on top"),
        )
        .child("drawn over the shader");
    row()
        .child(custom)
        .child(still)
        .child(on_top)
        .child(label("middle: one still frame", cx))
        .into_any_element()
}

fn aurora(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::Aurora)
}

fn plasma(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::Plasma)
}

fn waves(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::Waves)
}

fn silk(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::Silk)
}

fn iridescence(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::Iridescence)
}

fn meta_balls(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::MetaBalls)
}

fn vortex(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::Vortex)
}

fn starfield(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::Starfield)
}

fn grain(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::Grain)
}

fn dither(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::Dither)
}

fn grid_glow(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::GridGlow)
}

fn dot_field(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::DotField)
}

fn ripple(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::Ripple)
}

fn light_rays(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::LightRays)
}

fn topography(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::Topography)
}

fn liquid_glass(_: &mut Window, _: &mut App) -> AnyElement {
    stage(Effect::LiquidGlass)
}
