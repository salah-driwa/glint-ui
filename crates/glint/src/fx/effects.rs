//! The ready-made backgrounds.

use std::{
    f32::consts::{PI, TAU},
    sync::Arc,
};

use gpui::Hsla;

use super::{Color, Program, Raster, Tick, glass, noise};
use crate::theme::Theme;

pub(super) type Rgb = [f32; 3];

/// The theme colours a background is painted with.
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Rgb,
    pub fg: Rgb,
    pub a: Rgb,
    pub b: Rgb,
    pub c: Rgb,
}

fn rgb(colour: Hsla) -> Rgb {
    let c = colour.to_rgb();
    [c.r, c.g, c.b]
}

impl Palette {
    pub fn from_theme(t: &Theme) -> Self {
        Palette {
            bg: rgb(t.bg),
            fg: rgb(t.fg),
            a: rgb(t.accent),
            b: rgb(t.info),
            c: rgb(t.series(5)),
        }
    }

    /// Differs when the theme does.
    pub(super) fn key(&self) -> u64 {
        [self.bg, self.fg, self.a]
            .iter()
            .flatten()
            .fold(0u64, |k, v| k.wrapping_mul(131).wrapping_add((v * 255.0) as u64))
    }

    /// Three-colour ramp, `x` from 0 to 1.
    fn ramp(&self, x: f32) -> Rgb {
        let x = x.clamp(0.0, 1.0) * 2.0;
        if x < 1.0 {
            mix(self.a, self.b, x)
        } else {
            mix(self.b, self.c, x - 1.0)
        }
    }
}

pub(super) fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn solid([r, g, b]: Rgb) -> Color {
    [r, g, b, 1.0]
}

fn with_alpha([r, g, b]: Rgb, a: f32) -> Color {
    [r, g, b, a]
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    Aurora,
    Plasma,
    Waves,
    Silk,
    Iridescence,
    MetaBalls,
    Vortex,
    Starfield,
    Grain,
    Dither,
    GridGlow,
    DotField,
    Ripple,
    LightRays,
    Topography,
    LiquidGlass,
}

impl Effect {
    pub const ALL: [Effect; 16] = [
        Effect::Aurora,
        Effect::Plasma,
        Effect::Waves,
        Effect::Silk,
        Effect::Iridescence,
        Effect::MetaBalls,
        Effect::Vortex,
        Effect::Starfield,
        Effect::Grain,
        Effect::Dither,
        Effect::GridGlow,
        Effect::DotField,
        Effect::Ripple,
        Effect::LightRays,
        Effect::Topography,
        Effect::LiquidGlass,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Effect::Aurora => "Aurora",
            Effect::Plasma => "Plasma",
            Effect::Waves => "Waves",
            Effect::Silk => "Silk",
            Effect::Iridescence => "Iridescence",
            Effect::MetaBalls => "MetaBalls",
            Effect::Vortex => "Vortex",
            Effect::Starfield => "Starfield",
            Effect::Grain => "Grain",
            Effect::Dither => "Dither",
            Effect::GridGlow => "GridGlow",
            Effect::DotField => "DotField",
            Effect::Ripple => "Ripple",
            Effect::LightRays => "LightRays",
            Effect::Topography => "Topography",
            Effect::LiquidGlass => "LiquidGlass",
        }
    }

    /// Soft effects can be painted coarse; thin lines and dots cannot.
    pub(super) fn cell(self) -> f32 {
        match self {
            Effect::Aurora | Effect::MetaBalls | Effect::LightRays => 5.0,
            Effect::Plasma | Effect::Silk | Effect::Iridescence | Effect::Vortex => 4.0,
            Effect::Waves | Effect::Ripple => 3.0,
            Effect::LiquidGlass => 2.0,
            Effect::Starfield
            | Effect::Grain
            | Effect::Dither
            | Effect::GridGlow
            | Effect::DotField
            | Effect::Topography => 1.5,
        }
    }

    pub fn program(self, p: Palette) -> Program {
        match self {
            Effect::Aurora => Arc::new(move |t: &Tick, r: &mut Raster| aurora(p, t, r)),
            Effect::Plasma => Arc::new(move |t: &Tick, r: &mut Raster| plasma(p, t, r)),
            Effect::Waves => Arc::new(move |t: &Tick, r: &mut Raster| waves(p, t, r)),
            Effect::Silk => Arc::new(move |t: &Tick, r: &mut Raster| silk(p, t, r)),
            Effect::Iridescence => Arc::new(move |t: &Tick, r: &mut Raster| iridescence(p, t, r)),
            Effect::MetaBalls => Arc::new(move |t: &Tick, r: &mut Raster| meta_balls(p, t, r)),
            Effect::Vortex => Arc::new(move |t: &Tick, r: &mut Raster| vortex(p, t, r)),
            Effect::Starfield => Arc::new(move |t: &Tick, r: &mut Raster| starfield(p, t, r)),
            Effect::Grain => Arc::new(move |t: &Tick, r: &mut Raster| grain(p, t, r)),
            Effect::Dither => Arc::new(move |t: &Tick, r: &mut Raster| dither(p, t, r)),
            Effect::GridGlow => Arc::new(move |t: &Tick, r: &mut Raster| grid_glow(p, t, r)),
            Effect::DotField => Arc::new(move |t: &Tick, r: &mut Raster| dot_field(p, t, r)),
            Effect::Ripple => Arc::new(move |t: &Tick, r: &mut Raster| ripple(p, t, r)),
            Effect::LightRays => Arc::new(move |t: &Tick, r: &mut Raster| light_rays(p, t, r)),
            Effect::Topography => Arc::new(move |t: &Tick, r: &mut Raster| topography(p, t, r)),
            Effect::LiquidGlass => Arc::new(move |t: &Tick, r: &mut Raster| glass::paint(p, t, r)),
        }
    }
}

fn aurora(p: Palette, tick: &Tick, r: &mut Raster) {
    let t = tick.time * 0.25;
    r.fill(|u, v| {
        let mut colour = p.bg;
        for (i, tone) in [p.a, p.b, p.c].into_iter().enumerate() {
            let k = i as f32;
            let wobble = noise::fbm(u * 2.2 + k * 7.0 + t, t * 0.6 + k);
            let height = 0.25 + 0.18 * k + (wobble - 0.5) * 0.7;
            let d = v - height;
            // Sharp lower edge, long tail upwards, like a curtain.
            let spread = if d < 0.0 { 0.34 } else { 0.11 };
            let streak = 0.65 + 0.35 * noise::value(u * 26.0 + k * 3.0 - t * 2.0, t);
            let light = (-(d / spread).powi(2)).exp() * streak;
            colour = mix(colour, tone, light * 0.75);
        }
        solid(colour)
    });
}

fn plasma(p: Palette, tick: &Tick, r: &mut Raster) {
    let t = tick.time * 0.6;
    let aspect = r.aspect();
    r.fill(|u, v| {
        let (x, y) = (u * aspect * 6.0, v * 6.0);
        let (cx, cy) = (x - 3.0 - (t * 0.7).sin() * 2.0, y - 3.0 - (t * 0.5).cos() * 2.0);
        let n = (x + t).sin()
            + (y * 0.8 - t * 1.3).sin()
            + ((x + y) * 0.5 + t * 0.5).sin()
            + ((cx * cx + cy * cy).sqrt() * 1.6 - t).sin();
        solid(mix(p.bg, p.ramp(n / 8.0 + 0.5), 0.8))
    });
}

fn waves(p: Palette, tick: &Tick, r: &mut Raster) {
    let t = tick.time;
    let tall = r.height() as f32;
    r.fill(|u, v| {
        let mut colour = p.bg;
        for i in 0..4 {
            let k = i as f32;
            let line = 0.42
                + 0.13 * k
                + 0.07 * (u * (5.0 + k) + t * (0.8 + 0.25 * k) + k * 1.7).sin()
                + 0.03 * (u * 13.0 - t * 1.4 + k).sin();
            let under = ((v - line) * tall + 0.5).clamp(0.0, 1.0);
            colour = mix(colour, p.ramp(k / 3.0), under * 0.35);
        }
        solid(colour)
    });
}

fn silk(p: Palette, tick: &Tick, r: &mut Raster) {
    let t = tick.time * 0.3;
    let aspect = r.aspect();
    r.fill(|u, v| {
        let (mut x, mut y) = (u * aspect * 2.4, v * 2.4);
        x += 0.45 * (y * 2.0 + t).sin();
        y += 0.45 * (x * 1.7 - t * 1.2).sin();
        let fold = (x * 3.0 + y * 2.0 + (x - y * 1.4 + t).sin() * 2.0).sin();
        let shade = fold * 0.5 + 0.5;
        let cloth = mix(p.bg, p.a, 0.2 + 0.55 * shade);
        let sheen = shade.powi(8) * 0.45;
        solid(mix(cloth, [1.0; 3], sheen))
    });
}

fn iridescence(p: Palette, tick: &Tick, r: &mut Raster) {
    let t = tick.time * 0.35;
    let aspect = r.aspect();
    let pointer = tick.pointer.unwrap_or((0.5, 0.5));
    r.fill(|u, v| {
        let (x, y) = ((u - pointer.0 * 0.2) * aspect * 2.0, (v - pointer.1 * 0.2) * 2.0);
        let film = noise::fbm(x + t, y - t * 0.7) * 3.0 + x * 0.35 + y * 0.2;
        let hue = |shift: f32| 0.5 + 0.5 * (TAU * (film + shift)).cos();
        let oil = [hue(0.0), hue(0.33), hue(0.67)];
        solid(mix(mix(p.bg, p.a, 0.45), oil, 0.42))
    });
}

fn meta_balls(p: Palette, tick: &Tick, r: &mut Raster) {
    let t = tick.time * 0.5;
    let aspect = r.aspect();
    let mut balls: Vec<(f32, f32, f32)> = (0..6)
        .map(|i| {
            let k = i as f32;
            let x = 0.5 + 0.38 * (t * (0.7 + k * 0.11) + k * 2.1).sin();
            let y = 0.5 + 0.34 * (t * (0.9 - k * 0.07) + k * 1.3).cos();
            (x * aspect, y, 0.09 + 0.025 * (k % 3.0))
        })
        .collect();
    if let Some((x, y)) = tick.pointer {
        balls.push((x * aspect, y, 0.12));
    }
    r.fill(|u, v| {
        let field: f32 = balls
            .iter()
            .map(|&(x, y, size)| {
                let (dx, dy) = (u * aspect - x, v - y);
                size * size / (dx * dx + dy * dy).max(1e-4)
            })
            .sum();
        let body = smooth(0.9, 1.15, field);
        let halo = smooth(0.2, 1.0, field) * 0.3;
        let glow = mix(p.bg, p.a, halo);
        solid(mix(glow, p.ramp((u + v) * 0.5 + (field - 1.0) * 0.08), body))
    });
}

fn vortex(p: Palette, tick: &Tick, r: &mut Raster) {
    let t = tick.time;
    let aspect = r.aspect();
    r.fill(|u, v| {
        let (x, y) = ((u - 0.5) * aspect, v - 0.5);
        let d = (x * x + y * y).sqrt().max(1e-3);
        let turn = y.atan2(x) / TAU;
        let arms = ((turn * 5.0 + d.ln() * 1.6 - t * 0.25) * TAU).sin() * 0.5 + 0.5;
        let grit = noise::value(turn * 40.0 + d.ln() * 6.0, d * 9.0 - t);
        let light = arms.powi(3) * (0.55 + 0.45 * grit) * smooth(0.02, 0.2, d);
        let fade = 1.0 - smooth(0.35, 0.95, d);
        solid(mix(p.bg, p.ramp(d * 1.4), light * fade))
    });
}

fn starfield(p: Palette, tick: &Tick, r: &mut Raster) {
    let (w, h) = (r.width() as f32, r.height() as f32);
    r.fill(|u, v| {
        let d = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt();
        solid(mix(mix(p.bg, p.a, 0.14), p.bg, d * 1.8))
    });
    let (aim_x, aim_y) = tick.pointer.unwrap_or((0.5, 0.5));
    let (cx, cy) = (w * (0.35 + aim_x * 0.3), h * (0.35 + aim_y * 0.3));
    let reach = w.max(h) * 0.12;
    for i in 0..220 {
        let angle = noise::hash(i, 1) * TAU;
        let out = 0.15 + noise::hash(i, 2) * 0.85;
        // Depth falls from 1 (far) to 0 (passing by), then the star starts again.
        let depth = 1.0 - (noise::hash(i, 3) + tick.time * 0.09).fract();
        let far = reach * out / depth.max(0.04);
        let x = cx + angle.cos() * far;
        let y = cy + angle.sin() * far;
        let near = 1.0 - depth;
        let tint = mix(p.fg, p.a, noise::hash(i, 4));
        r.dot(x, y, 0.35 + near * near * 1.8, with_alpha(tint, 0.2 + near * 0.8));
    }
}

fn grain(p: Palette, tick: &Tick, r: &mut Raster) {
    let frame = (tick.time * 24.0) as i32;
    let (w, h) = (r.width() as f32, r.height() as f32);
    r.fill(|u, v| {
        let base = mix(mix(p.bg, p.a, 0.35 * (1.0 - u)), p.c, 0.25 * v * u);
        let n = noise::hash((u * w) as i32 + frame * 131, (v * h) as i32 - frame * 71);
        solid(mix(base, p.fg, (n - 0.5).max(0.0) * 0.32))
    });
}

/// Ordered dithering of a moving cloud, in blocks of two pixels.
fn dither(p: Palette, tick: &Tick, r: &mut Raster) {
    const BAYER: [[f32; 4]; 4] = [
        [0.0, 8.0, 2.0, 10.0],
        [12.0, 4.0, 14.0, 6.0],
        [3.0, 11.0, 1.0, 9.0],
        [15.0, 7.0, 13.0, 5.0],
    ];
    let t = tick.time * 0.2;
    let (w, h) = (r.width() as f32, r.height() as f32);
    r.fill(|u, v| {
        let (bx, by) = ((u * w) as usize / 2, (v * h) as usize / 2);
        let (x, y) = (bx as f32 / 40.0, by as f32 / 40.0);
        let cloud = noise::fbm(x + t, y + (x + t).sin() * 0.4);
        let level = smooth(0.25, 0.75, cloud);
        let on = level > (BAYER[by % 4][bx % 4] + 0.5) / 16.0;
        solid(if on { mix(p.bg, p.a, 0.85) } else { p.bg })
    });
}

fn grid_glow(p: Palette, tick: &Tick, r: &mut Raster) {
    let t = tick.time * 0.35;
    let (w, h) = (r.width() as f32, r.height() as f32);
    let (gx, gy) = tick
        .pointer
        .unwrap_or((0.5 + 0.35 * t.sin(), 0.5 + 0.3 * (t * 1.7).cos()));
    const STEP: f32 = 18.0;
    r.fill(|u, v| {
        let (x, y) = (u * w, v * h);
        let d = ((x - gx * w).powi(2) + (y - gy * h).powi(2)).sqrt();
        let glow = (-(d / (h * 0.55)).powi(2)).exp();
        let on_line = x % STEP < 1.0 || y % STEP < 1.0;
        let under = mix(p.bg, p.a, glow * 0.22);
        if on_line {
            solid(mix(mix(under, p.fg, 0.08), p.a, glow))
        } else {
            solid(under)
        }
    });
}

fn dot_field(p: Palette, tick: &Tick, r: &mut Raster) {
    let t = tick.time;
    let (w, h) = (r.width() as f32, r.height() as f32);
    r.fill(|_, _| solid(p.bg));
    const STEP: f32 = 12.0;
    let pointer = tick.pointer.map(|(x, y)| (x * w, y * h));
    let columns = (w / STEP).ceil() as i32;
    let rows = (h / STEP).ceil() as i32;
    for row in 0..=rows {
        for column in 0..=columns {
            let (mut x, mut y) = (column as f32 * STEP, row as f32 * STEP);
            let swell = ((x * 0.035 + y * 0.02 - t * 1.6).sin() * 0.5 + 0.5).powi(2);
            let mut lift = swell * 0.6;
            if let Some((px, py)) = pointer {
                let (dx, dy) = (x - px, y - py);
                let d = (dx * dx + dy * dy).sqrt().max(1.0);
                let push = (1.0 - d / 60.0).max(0.0);
                x += dx / d * push * 9.0;
                y += dy / d * push * 9.0;
                lift = lift.max(push);
            }
            let tint = mix(mix(p.bg, p.fg, 0.28), p.a, lift);
            r.dot(x, y, 0.8 + lift * 1.3, solid(tint));
        }
    }
}

fn ripple(p: Palette, tick: &Tick, r: &mut Raster) {
    let t = tick.time;
    let aspect = r.aspect();
    // Drops fall in turn at made-up places; the mouse is one more, still going.
    let mut drops: Vec<(f32, f32, f32, f32)> = (0..4)
        .map(|i| {
            let phase = t / 2.4 + i as f32 * 0.25;
            let round = phase.floor() as i32;
            let age = phase.fract();
            let x = noise::hash(round, i) * aspect;
            let y = noise::hash(round, i + 11);
            (x, y, age * 0.9, 1.0 - age)
        })
        .collect();
    if let Some((x, y)) = tick.pointer {
        drops.push((x * aspect, y, (t * 0.5).fract() * 0.5, 1.0));
    }
    r.fill(|u, v| {
        let mut height = 0.0f32;
        for &(x, y, radius, strength) in &drops {
            let d = ((u * aspect - x).powi(2) + (v - y).powi(2)).sqrt();
            let off = d - radius;
            height += (off * 55.0).cos() * (-(off * 14.0).powi(2)).exp() * strength;
        }
        let water = mix(p.bg, p.a, 0.14 + 0.1 * v);
        let tone = if height > 0.0 { p.a } else { p.bg };
        solid(mix(water, tone, height.abs() * 0.8))
    });
}

fn light_rays(p: Palette, tick: &Tick, r: &mut Raster) {
    let t = tick.time * 0.3;
    let aspect = r.aspect();
    r.fill(|u, v| {
        let (x, y) = ((u - 0.5) * aspect, v + 0.15);
        let angle = x.atan2(y) / PI;
        let d = (x * x + y * y).sqrt();
        let beams =
            noise::value(angle * 14.0 + t, t * 0.5) * noise::value(angle * 29.0 - t * 1.4, 4.0 - t * 0.3);
        let fall = (-d * 1.6).exp();
        let light = beams * 2.4 * fall + fall * fall * 0.6;
        solid(mix(mix(p.bg, p.a, light), p.b, light * u * 0.5))
    });
}

fn topography(p: Palette, tick: &Tick, r: &mut Raster) {
    let t = tick.time * 0.08;
    let (w, h) = (r.width() as usize, r.height() as usize);
    // One height per pixel first, so a line is where the level changes between neighbours.
    let mut heights = vec![0.0f32; w * h];
    for (ix, value) in heights.iter_mut().enumerate() {
        let (x, y) = ((ix % w) as f32 / 90.0, (ix / w) as f32 / 90.0);
        *value = noise::fbm(x + t, y - t * 0.6) * 12.0;
    }
    let level = |x: usize, y: usize| heights[y.min(h - 1) * w + x.min(w - 1)].floor();
    r.fill(|u, v| {
        let (x, y) = ((u * w as f32) as usize, (v * h as f32) as usize);
        let here = level(x, y);
        let line = here != level(x + 1, y) || here != level(x, y + 1);
        let land = mix(p.bg, p.a, here / 70.0);
        solid(if line { mix(land, p.a, 0.7) } else { land })
    });
}
