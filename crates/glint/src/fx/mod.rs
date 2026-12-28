//! A small CPU shader engine. GPUI 0.3.0 has no custom shaders, so a Rust function paints a
//! picture on the background executor and the picture is stretched with `img`. The picture is
//! as fine as the machine can paint in time, and coarser when it cannot.
//!
//! ```ignore
//! Shader::new("sky", |u, v, t| [u, v, 0.5 + 0.5 * t.sin(), 1.0]).w_full().h(px(200.0))
//! Shader::effect("hero", Effect::Aurora).rounded_corners(14.0).h(px(240.0)).child("On top")
//! ```
//!
//! One frame is in flight at a time, the rate is capped, nothing is drawn while off screen,
//! and with reduce motion a single still frame is shown.

mod effects;
mod glass;
mod noise;

use web_time::Instant;
use std::{
    sync::Arc,
    time::Duration,
};

use gpui::{ObjectFit, RenderImage, StyleRefinement, img};
use image::RgbaImage;

use crate::prelude::*;
use crate::state::{sub_id, update};

pub use effects::{Effect, Palette};

/// Red, green, blue, alpha, each 0 to 1. Alpha is not premultiplied.
pub type Color = [f32; 4];

/// The most pixels one frame may hold; larger areas are drawn coarser.
const MAX_PIXELS: f32 = if cfg!(target_family = "wasm") {
    250_000.0
} else {
    600_000.0
};
/// Seconds one frame may take to paint. A browser paints on the thread that draws the app.
const BUDGET: f32 = if cfg!(target_family = "wasm") {
    0.012
} else {
    0.025
};
/// The moment shown when motion is off.
const STILL: f32 = 7.3;

/// What a program knows about the frame it is drawing.
#[derive(Clone, Copy, Debug)]
pub struct Tick {
    /// Seconds since the shader appeared, times its speed.
    pub time: f32,
    /// The mouse, 0 to 1 across the shader, when it is over it.
    pub pointer: Option<(f32, f32)>,
}

/// The picture being painted.
pub struct Raster {
    width: u32,
    height: u32,
    /// Blue, green, red, alpha: the order `gpui::RenderImage` expects.
    data: Vec<u8>,
}

fn byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0) as u8
}

impl Raster {
    fn new(width: u32, height: u32) -> Self {
        Raster {
            width,
            height,
            data: vec![0; (width * height * 4) as usize],
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Width divided by height.
    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height.max(1) as f32
    }

    /// Colour every pixel. `u` and `v` run from 0 to 1, left to right and top to bottom.
    pub fn fill(&mut self, mut shade: impl FnMut(f32, f32) -> Color) {
        let (w, h) = (self.width as f32, self.height as f32);
        let width = self.width as usize;
        for (ix, px) in self.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let u = ((ix % width) as f32 + 0.5) / w;
            let v = ((ix / width) as f32 + 0.5) / h;
            let [r, g, b, a] = shade(u, v);
            px.copy_from_slice(&[byte(b), byte(g), byte(r), byte(a)]);
        }
    }

    /// Lay a colour over one pixel; outside the picture does nothing.
    pub fn blend(&mut self, x: i32, y: i32, [r, g, b, a]: Color) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let ix = (y as usize * self.width as usize + x as usize) * 4;
        let a = a.clamp(0.0, 1.0);
        let px = &mut self.data[ix..ix + 4];
        for (c, new) in px.iter_mut().zip([b, g, r]) {
            let old = f32::from(*c) / 255.0;
            *c = byte(old + (new - old) * a);
        }
        let old = f32::from(px[3]) / 255.0;
        px[3] = byte(old + (1.0 - old) * a);
    }

    /// A soft round dot, centre and radius in pixels.
    pub fn dot(&mut self, cx: f32, cy: f32, radius: f32, [r, g, b, a]: Color) {
        let reach = radius + 1.0;
        for y in (cy - reach).floor() as i32..=(cy + reach).ceil() as i32 {
            for x in (cx - reach).floor() as i32..=(cx + reach).ceil() as i32 {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let cover = (radius + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.blend(x, y, [r, g, b, a * cover]);
                }
            }
        }
    }

    fn finish(self) -> Option<Arc<RenderImage>> {
        let buffer = RgbaImage::from_raw(self.width, self.height, self.data)?;
        Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
    }
}

/// Paints one whole frame.
pub type Program = Arc<dyn Fn(&Tick, &mut Raster) + Send + Sync + 'static>;

struct Live {
    image: Option<Arc<RenderImage>>,
    busy: bool,
    /// From 0, the coarsest picture, to 1, one painted pixel a screen pixel.
    quality: f32,
    start: Instant,
    last: Option<Instant>,
    /// Size and redraw key of the picture on screen.
    drawn: Option<(u32, u32, u64)>,
}

enum Source {
    Custom(Program),
    Effect(Effect),
}

/// A box with a shader behind its children. Size it with the usual style methods.
#[derive(IntoElement)]
pub struct Shader {
    id: ElementId,
    source: Source,
    base: gpui::Div,
    children: Vec<AnyElement>,
    cell: Option<f32>,
    fps: f32,
    speed: f32,
    radius: f32,
    animate: bool,
    redraw_key: u64,
}

impl Shader {
    fn from_source(id: impl Into<ElementId>, source: Source) -> Self {
        Shader {
            id: id.into(),
            source,
            base: div(),
            children: Vec::new(),
            cell: None,
            fps: 30.0,
            speed: 1.0,
            radius: 0.0,
            animate: true,
            redraw_key: 0,
        }
    }

    /// Shade each pixel with a function of `(u, v, time)`.
    pub fn new(
        id: impl Into<ElementId>,
        shade: impl Fn(f32, f32, f32) -> Color + Send + Sync + 'static,
    ) -> Self {
        Self::program(id, move |tick: &Tick, raster: &mut Raster| {
            raster.fill(|u, v| shade(u, v, tick.time));
        })
    }

    /// Paint whole frames, for effects that splat dots or prepare things once per frame.
    pub fn program(
        id: impl Into<ElementId>,
        program: impl Fn(&Tick, &mut Raster) + Send + Sync + 'static,
    ) -> Self {
        Self::from_source(id, Source::Custom(Arc::new(program)))
    }

    /// One of the ready-made backgrounds, coloured from the theme.
    pub fn effect(id: impl Into<ElementId>, effect: Effect) -> Self {
        Self::from_source(id, Source::Effect(effect))
    }

    /// Screen pixels per painted pixel, fixed. Larger is faster and softer. Without it the
    /// picture is as fine as can be painted in time.
    pub fn cell(mut self, cell: f32) -> Self {
        self.cell = Some(cell.max(1.0));
        self
    }

    /// Most frames a second.
    pub fn fps(mut self, fps: f32) -> Self {
        self.fps = fps.clamp(1.0, 60.0);
        self
    }

    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    pub fn rounded_corners(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// `false` shows one still frame.
    pub fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
        self
    }

    /// Change this when a custom program's inputs change, so a still picture is redrawn.
    pub fn redraw_key(mut self, key: u64) -> Self {
        self.redraw_key = key;
        self
    }
}

impl Styled for Shader {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl ParentElement for Shader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Shader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The coarsest and the finest cell to paint with.
        let (program, coarse, fine, key) = match self.source {
            Source::Custom(program) => {
                let (coarse, fine) = self.cell.map_or((4.0, 1.0), |c| (c, c));
                (program, coarse, fine, self.redraw_key)
            }
            Source::Effect(effect) => {
                let palette = Palette::from_theme(cx.theme());
                // Grain and dither are meant to be seen as dots.
                let dotted = matches!(effect, Effect::Grain | Effect::Dither);
                let fine = if dotted { effect.cell() } else { 1.0 };
                let (coarse, fine) = self.cell.map_or((effect.cell(), fine), |c| (c, c));
                (
                    effect.program(palette),
                    coarse,
                    fine,
                    self.redraw_key ^ palette.key() ^ effect as u64,
                )
            }
        };

        let live = window.use_keyed_state(sub_id(&self.id, "shader"), cx, |_, cx| {
            cx.on_release(|live: &mut Live, cx| {
                if let Some(image) = live.image.take() {
                    cx.drop_image(image, None);
                }
            })
            .detach();
            Live {
                image: None,
                busy: false,
                quality: 0.5,
                start: Instant::now(),
                last: None,
                drawn: None,
            }
        });
        let image = live.read(cx).image.clone();

        let animating = self.animate && !cx.reduce_motion();
        let interval = Duration::from_secs_f32(1.0 / self.fps);
        let speed = self.speed;
        let driver = canvas(
            move |bounds, window, cx| {
                // Off screen nothing is scheduled; scrolling back repaints and restarts.
                if !bounds.intersects(&window.content_mask().bounds) {
                    return;
                }
                let (wide, tall) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                if wide < 1.0 || tall < 1.0 {
                    return;
                }
                // A still picture is painted once, so it can be the finest.
                let quality = if animating { live.read(cx).quality } else { 1.0 };
                let cell = coarse * (fine / coarse).powf(quality);
                let (mut w, mut h) = (wide / cell, tall / cell);
                if w * h > MAX_PIXELS {
                    let k = (MAX_PIXELS / (w * h)).sqrt();
                    (w, h) = (w * k, h * k);
                }
                let (w, h) = (w.ceil().max(1.0) as u32, h.ceil().max(1.0) as u32);
                let stamp = (w, h, key);

                let state = live.read(cx);
                if state.busy || !(animating || state.drawn != Some(stamp)) {
                    return;
                }
                let delay = state
                    .last
                    .map_or(Duration::ZERO, |last| interval.saturating_sub(last.elapsed()));
                let time = if animating {
                    (state.start.elapsed() + delay).as_secs_f32() * speed
                } else {
                    STILL
                };
                let mouse = window.mouse_position();
                let pointer = bounds.contains(&mouse).then(|| {
                    (
                        f32::from(mouse.x - bounds.origin.x) / wide,
                        f32::from(mouse.y - bounds.origin.y) / tall,
                    )
                });
                live.update(cx, |s, _| s.busy = true);

                let weak = live.downgrade();
                let program = program.clone();
                let tick = Tick { time, pointer };
                window
                    .spawn(cx, async move |cx| {
                        if !delay.is_zero() {
                            cx.background_executor().timer(delay).await;
                        }
                        let began = Instant::now();
                        let (image, took) = cx
                            .background_executor()
                            .spawn(async move {
                                let began = Instant::now();
                                let mut raster = Raster::new(w, h);
                                program(&tick, &mut raster);
                                (raster.finish(), began.elapsed().as_secs_f32())
                            })
                            .await;
                        cx.update(|window, cx| {
                            let Some(live) = weak.upgrade() else {
                                return;
                            };
                            let old = live.read(cx).image.clone();
                            update(&live, cx, |s| {
                                s.image = image;
                                s.busy = false;
                                if took > BUDGET {
                                    s.quality = (s.quality - 0.15).max(0.0);
                                } else if took < BUDGET * 0.5 {
                                    s.quality = (s.quality + 0.1).min(1.0);
                                }
                                s.last = Some(began);
                                s.drawn = Some(stamp);
                            });
                            // Or every frame would stay in graphics memory.
                            if let Some(old) = old {
                                window.drop_image(old).ok();
                            }
                        })
                        .ok();
                    })
                    .detach();
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        let radius = self.radius;
        self.base
            .relative()
            .overflow_hidden()
            .rounded(px(radius))
            .child(driver)
            .when_some(image, |d, image| {
                d.child(
                    img(image)
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .object_fit(ObjectFit::Fill)
                        .rounded(px(radius)),
                )
            })
            .children(self.children)
    }
}
