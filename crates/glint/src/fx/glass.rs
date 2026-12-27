//! Liquid glass, ported from BoardLocal: a lens that blurs and bends what is behind it, with
//! a bright rim. Here it looks at a painted wallpaper in place of the screen.

use image::{RgbaImage, imageops};

use super::{
    Raster, Tick,
    effects::{Palette, Rgb, mix},
    noise,
};

/// Drifting blobs with a few short lines that stand for text.
fn wallpaper(p: Palette, time: f32, wide: u32, tall: u32) -> RgbaImage {
    let blobs: [(f32, f32, Rgb); 3] = [
        (0.2 + 0.1 * (time * 0.5).sin(), 0.75, p.a),
        (0.78, 0.6 + 0.2 * (time * 0.4).cos(), p.b),
        (0.5 + 0.2 * (time * 0.3).cos(), 0.15, p.c),
    ];
    let aspect = wide as f32 / tall.max(1) as f32;
    let mut out = RgbaImage::new(wide, tall);
    for (x, y, pixel) in out.enumerate_pixels_mut() {
        let (u, v) = (x as f32 / wide as f32, y as f32 / tall as f32);
        let mut colour = p.bg;
        for (bx, by, blob) in blobs {
            let d = (((u - bx) * aspect).powi(2) + (v - by).powi(2)).sqrt();
            colour = mix(colour, blob, (1.0 - d / 0.75).max(0.0));
        }
        let (row, step) = ((y / 17) as i32, x + y / 17 * 29);
        if (7..10).contains(&(y % 17)) && step % (50 + (noise::hash(row, 3) * 25.0) as u32) < 32 {
            colour = mix(colour, p.fg, 0.5);
        }
        // Kept red, green, blue: the engine swaps the order when it takes the picture.
        pixel.0 = [
            (colour[0] * 255.0) as u8,
            (colour[1] * 255.0) as u8,
            (colour[2] * 255.0) as u8,
            255,
        ];
    }
    out
}

fn sample(picture: &RgbaImage, x: f32, y: f32) -> Rgb {
    let (w, h) = picture.dimensions();
    let x = (x.max(0.0) as u32).min(w - 1);
    let y = (y.max(0.0) as u32).min(h - 1);
    let p = picture.get_pixel(x, y).0;
    [0, 1, 2].map(|i| f32::from(p[i]) / 255.0)
}

/// How far a point is outside the rounded box (negative inside), and which way is out.
fn edge((px, py): (f32, f32), (half_w, half_h): (f32, f32), round: f32) -> (f32, (f32, f32)) {
    let (qx, qy) = (px.abs() - (half_w - round), py.abs() - (half_h - round));
    let corner = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let distance = corner + qx.max(qy).min(0.0) - round;
    let normal = if qx > 0.0 && qy > 0.0 {
        (qx / corner, qy / corner)
    } else if qx > qy {
        (1.0, 0.0)
    } else {
        (0.0, 1.0)
    };
    (distance, (normal.0 * px.signum(), normal.1 * py.signum()))
}

/// How hard the edge bends light, from the border (0) to where the glass turns flat (1):
/// Snell's law through a "squircle" shaped edge.
fn refraction(across: f32) -> f32 {
    let left = (1.0 - across).clamp(0.0, 1.0);
    let height = (1.0 - left.powi(4)).max(0.0).powf(0.25);
    let slope = left.powi(3) / height.max(0.2).powi(3);
    let inside = slope.atan();
    let bent = (inside.sin() / 1.5).asin();
    ((inside - bent).tan() * (0.4 + height) * 1.4).clamp(0.0, 1.0)
}

pub(super) fn paint(p: Palette, tick: &Tick, r: &mut Raster) {
    let (wide, tall) = (r.width(), r.height());
    let (w, h) = (wide as f32, tall as f32);
    let sharp = wallpaper(p, tick.time, wide, tall);
    let soft = imageops::fast_blur(&sharp, 2.0);

    let (u, v) = tick.pointer.unwrap_or((
        0.5 + 0.22 * (tick.time * 0.6).sin(),
        0.5 + 0.16 * (tick.time * 0.9).cos(),
    ));
    let half = ((w * 0.2).max(20.0), (h * 0.22).max(14.0));
    let round = half.0.min(half.1);
    let centre = (u * w, v * h);
    let bezel = round * 0.8;
    let bend = round * 1.1;

    r.fill(|u, v| {
        let at = (u * w, v * h);
        let (distance, n) = edge((at.0 - centre.0, at.1 - centre.1), half, round);
        let cover = (0.5 - distance).clamp(0.0, 1.0);
        let mut colour = sample(&sharp, at.0, at.1);
        // A soft shadow lifts the lens off the page.
        let shade = (1.0 - distance.max(0.0) / 14.0).max(0.0);
        colour = mix(colour, [0.0; 3], shade * shade * 0.28 * (1.0 - cover));
        if cover > 0.0 {
            let depth = (-distance).max(0.0);
            let across = (depth / bezel.max(1.0)).min(1.0);
            let pull = refraction(across) * bend / 2.0;
            let mut glass = sample(&soft, at.0 - n.0 * pull, at.1 - n.1 * pull);
            // Light from above and to the left catches that side and the one opposite.
            let lit = (n.0 * 0.5 + n.1 * 0.866).abs();
            let rim = (1.0 - depth / 1.6).max(0.0) * (0.15 + 0.85 * lit * lit) * 0.75;
            let glow = (1.0 - across).powi(3) * 0.08;
            glass = mix(glass, [1.0; 3], 0.06 + rim + glow);
            colour = mix(colour, glass, cover);
        }
        [colour[0], colour[1], colour[2], 1.0]
    });
}
