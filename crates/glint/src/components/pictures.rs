//! Web pictures that shimmer until they arrive, and generated stand-ins for sample data.
//!
//! The app's HTTP client does the fetching. On the desktop, `desktop::PictureCache` is one.

use crate::components::feedback::Skeleton;
use crate::prelude::*;
use gpui::{ImageSource, ObjectFit, img};

/// A picture from `url`, with a shimmering block in its place until it arrives.
///
/// A picture of another shape is cropped to fit, with square corners on the cropped sides.
pub fn web_picture(url: &str, width: f32, height: f32, radius: f32) -> impl IntoElement {
    let url = SharedString::from(url.to_string());
    let waiting = url.clone();
    let picture = img(ImageSource::from(url))
        .w(px(width))
        .h(px(height))
        .flex_none()
        .rounded(px(radius))
        .object_fit(ObjectFit::Cover)
        .with_loading(move || {
            Skeleton::new(waiting.clone())
                .width(width)
                .height(height)
                .radius(radius)
                .into_any_element()
        })
        .with_fallback(move || {
            div()
                .w(px(width))
                .h(px(height))
                .rounded(px(radius))
                .flex()
                .items_center()
                .justify_center()
                .bg(hsla(0.0, 0.0, 0.5, 0.18))
                .child(Icon::new("image-off").size(20.0))
                .into_any_element()
        });
    // GPUI does not clip a covering image by itself: it would spill over its neighbours.
    div()
        .w(px(width))
        .h(px(height))
        .flex_none()
        .rounded(px(radius))
        .overflow_hidden()
        .child(picture)
}

const HOST: &str = "https://art.invalid/";

/// The address of a picture drawn from `seed`: sample data with no network, no licences and nobody
/// real. It only means something to an HTTP client that calls [`draw_art`], such as
/// `desktop::PictureCache`.
pub fn art_url(seed: u64, width: u32, height: u32) -> String {
    format!("{HOST}{seed}/{width}x{height}.png")
}

/// The PNG behind an art address, or `None` for any other address.
pub fn draw_art(url: &str) -> Option<image::ImageResult<Vec<u8>>> {
    let rest = url.strip_prefix(HOST)?;
    let (seed, size) = rest.trim_end_matches(".png").split_once('/')?;
    let (width, height) = size.split_once('x')?;
    let seed: u64 = seed.parse().ok()?;
    let width: u32 = width.parse().ok()?;
    let height: u32 = height.parse().ok()?;
    Some(paint(seed, width.clamp(8, 1600), height.clamp(8, 1600)))
}

fn paint(seed: u64, width: u32, height: u32) -> image::ImageResult<Vec<u8>> {
    let hue = (seed.wrapping_mul(67) % 360) as f32;
    let sky_top = rgb(hue, 0.55, 0.58);
    let sky_bottom = rgb(hue + 55.0, 0.60, 0.30);
    let far = rgb(hue + 200.0, 0.30, 0.22);
    let near = rgb(hue + 220.0, 0.35, 0.12);
    let sun_x = 0.2 + (seed % 7) as f32 * 0.1;
    let sun_y = 0.25 + (seed % 3) as f32 * 0.08;
    let phase = (seed % 100) as f32 * 0.37;
    let aspect = width as f32 / height as f32;

    let picture = image::RgbImage::from_fn(width, height, |x, y| {
        let u = x as f32 / width as f32;
        let v = y as f32 / height as f32;
        let far_ridge = 0.62 + 0.10 * (u * 7.0 + phase).sin() + 0.04 * (u * 19.0 + phase).sin();
        let near_ridge = 0.78 + 0.09 * (u * 5.0 + phase * 2.0).sin() + 0.03 * (u * 23.0).sin();
        let sun = (((u - sun_x) * aspect).powi(2) + (v - sun_y).powi(2)).sqrt();
        let color = if v > near_ridge {
            near
        } else if v > far_ridge {
            far
        } else if sun < 0.11 {
            [250, 240, 225]
        } else {
            let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * v) as u8;
            [0, 1, 2].map(|i| mix(sky_top[i], sky_bottom[i]))
        };
        image::Rgb(color)
    });

    let mut bytes = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut bytes, image::ImageFormat::Png)?;
    Ok(bytes.into_inner())
}

fn rgb(hue: f32, saturation: f32, lightness: f32) -> [u8; 3] {
    let hue = hue.rem_euclid(360.0) / 60.0;
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let x = chroma * (1.0 - (hue % 2.0 - 1.0).abs());
    let (r, g, b) = match hue as u32 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let lift = lightness - chroma / 2.0;
    [r, g, b].map(|channel| ((channel + lift) * 255.0) as u8)
}
