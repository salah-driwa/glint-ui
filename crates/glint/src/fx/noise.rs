//! Cheap repeatable randomness for the shaders.

/// A fixed "random" number from 0 to 1 for a grid point.
pub fn hash(x: i32, y: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x27d4_eb2d) ^ (y as u32).wrapping_mul(0x1656_67b1);
    n = (n ^ (n >> 15)).wrapping_mul(0x85eb_ca6b);
    n ^= n >> 13;
    (n & 0xffff) as f32 / 65535.0
}

/// How strongly the grid point's slope, in a "random" direction, pulls at an offset from it.
fn slope(x: i32, y: i32, dx: f32, dy: f32) -> f32 {
    let (sin, cos) = (hash(x, y) * std::f32::consts::TAU).sin_cos();
    cos * dx + sin * dy
}

/// Smooth noise from 0 to 1. Gradient noise: blending fixed values per grid point instead
/// shows the grid as square blotches.
pub fn value(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let fade = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (sx, sy) = (fade(fx), fade(fy));
    let (a, b) = (slope(ix, iy, fx, fy), slope(ix + 1, iy, fx - 1.0, fy));
    let c = slope(ix, iy + 1, fx, fy - 1.0);
    let d = slope(ix + 1, iy + 1, fx - 1.0, fy - 1.0);
    let top = a + (b - a) * sx;
    let bottom = c + (d - c) * sx;
    (0.5 + (top + (bottom - top) * sy) * 0.9).clamp(0.0, 1.0)
}

/// Three layers of noise, 0 to 1.
pub fn fbm(x: f32, y: f32) -> f32 {
    let mut sum = 0.0;
    let mut size = 0.57;
    let mut scale = 1.0;
    for _ in 0..3 {
        sum += value(x * scale, y * scale) * size;
        scale *= 2.03;
        size *= 0.5;
    }
    sum
}
