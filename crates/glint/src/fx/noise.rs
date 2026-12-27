//! Cheap repeatable randomness for the shaders.

/// A fixed "random" number from 0 to 1 for a grid point.
pub fn hash(x: i32, y: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x27d4_eb2d) ^ (y as u32).wrapping_mul(0x1656_67b1);
    n = (n ^ (n >> 15)).wrapping_mul(0x85eb_ca6b);
    n ^= n >> 13;
    (n & 0xffff) as f32 / 65535.0
}

/// Smooth noise from 0 to 1.
pub fn value(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let top = hash(ix, iy) + (hash(ix + 1, iy) - hash(ix, iy)) * sx;
    let bottom = hash(ix, iy + 1) + (hash(ix + 1, iy + 1) - hash(ix, iy + 1)) * sx;
    top + (bottom - top) * sy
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
