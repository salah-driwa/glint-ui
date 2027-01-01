//! Colours, radius and shadows. Components take everything from here.

use std::rc::Rc;

use gpui::{App, BoxShadow, Global, Hsla, SharedString, hsla, point, px, rgb};
use gpui_kit::component::{Theme as KitTheme, ThemeMode};

#[cfg(not(target_family = "wasm"))]
const SANS: &str = "Segoe UI";
#[cfg(not(target_family = "wasm"))]
const MONO: &str = "Consolas";

// A browser offers no system fonts: the app must add these two with `text_system().add_fonts`.
#[cfg(target_family = "wasm")]
const SANS: &str = "Inter Variable";
#[cfg(target_family = "wasm")]
const MONO: &str = "Fira Mono";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Light,
    Dark,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Accent {
    Violet,
    Blue,
    Cyan,
    Emerald,
    Amber,
    Rose,
}

impl Accent {
    pub const ALL: [Accent; 6] = [
        Accent::Violet,
        Accent::Blue,
        Accent::Cyan,
        Accent::Emerald,
        Accent::Amber,
        Accent::Rose,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Accent::Violet => "Violet",
            Accent::Blue => "Blue",
            Accent::Cyan => "Cyan",
            Accent::Emerald => "Emerald",
            Accent::Amber => "Amber",
            Accent::Rose => "Rose",
        }
    }

    /// Dark-mode and light-mode shades.
    fn shades(self) -> (u32, u32) {
        match self {
            Accent::Violet => (0x8b7cff, 0x6d5ce8),
            Accent::Blue => (0x5b8cff, 0x2f6bea),
            Accent::Cyan => (0x35c4dc, 0x0e8fa8),
            Accent::Emerald => (0x3ecf8e, 0x14905c),
            Accent::Amber => (0xf0a83a, 0xc27c0e),
            Accent::Rose => (0xff6b93, 0xd93a68),
        }
    }
}

/// A ready-made look: colours for surfaces, text and accent. Pair with a [`Mode`] of its own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Preset {
    /// Warm grey page, white cards, black accent.
    LightMono,
    /// Sand page, cream cards, a coral to pink gradient accent.
    SoftGradient,
    /// The dark default.
    Dark,
}

impl Preset {
    pub const ALL: [Preset; 3] = [Preset::LightMono, Preset::SoftGradient, Preset::Dark];

    pub fn name(self) -> &'static str {
        match self {
            Preset::LightMono => "Light mono",
            Preset::SoftGradient => "Soft gradient",
            Preset::Dark => "Dark",
        }
    }

    pub fn mode(self) -> Mode {
        match self {
            Preset::Dark => Mode::Dark,
            _ => Mode::Light,
        }
    }
}

/// How much room things take: padding in cards and rows scales with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Density {
    Compact,
    #[default]
    Comfortable,
    Spacious,
}

impl Density {
    pub const ALL: [Density; 3] = [Density::Compact, Density::Comfortable, Density::Spacious];

    pub fn name(self) -> &'static str {
        match self {
            Density::Compact => "Compact",
            Density::Comfortable => "Comfortable",
            Density::Spacious => "Spacious",
        }
    }

    /// Multiplier for paddings and gaps.
    pub fn scale(self) -> f32 {
        match self {
            Density::Compact => 0.75,
            Density::Comfortable => 1.0,
            Density::Spacious => 1.3,
        }
    }
}

/// How deep the drop shadows are.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Shadows {
    None,
    Soft,
    #[default]
    Normal,
    Strong,
}

impl Shadows {
    pub const ALL: [Shadows; 4] = [Shadows::None, Shadows::Soft, Shadows::Normal, Shadows::Strong];

    pub fn name(self) -> &'static str {
        match self {
            Shadows::None => "None",
            Shadows::Soft => "Soft",
            Shadows::Normal => "Normal",
            Shadows::Strong => "Strong",
        }
    }

    fn strength(self) -> f32 {
        match self {
            Shadows::None => 0.0,
            Shadows::Soft => 0.5,
            Shadows::Normal => 1.0,
            Shadows::Strong => 1.8,
        }
    }
}

/// The meaning of a colour, for buttons, badges, alerts and the like.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tone {
    Neutral,
    #[default]
    Accent,
    Success,
    Warning,
    Danger,
    Info,
}

#[derive(Clone, Debug)]
pub struct Theme {
    pub mode: Mode,
    pub accent_name: Accent,
    pub bg: Hsla,
    pub surface: Hsla,
    pub surface_raised: Hsla,
    pub surface_sunken: Hsla,
    /// Dimming layer behind dialogs.
    pub scrim: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,
    pub fg: Hsla,
    pub fg_muted: Hsla,
    pub fg_subtle: Hsla,
    pub accent: Hsla,
    pub accent_fg: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    pub info: Hsla,
    /// Base corner radius in pixels.
    pub radius: f32,
    /// The far end of the accent where a gradient is drawn; the same as `accent` when flat.
    pub accent_to: Hsla,
    pub density: Density,
    pub shadows: Shadows,
    pub font_family: SharedString,
    pub mono_family: SharedString,
}

impl Global for Theme {}

fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

impl Theme {
    pub fn new(mode: Mode, accent: Accent) -> Self {
        let dark = mode == Mode::Dark;
        let pick = |d: u32, l: u32| hex(if dark { d } else { l });
        let (accent_dark, accent_light) = accent.shades();
        Theme {
            mode,
            accent_name: accent,
            bg: pick(0x0e0f13, 0xf6f7f9),
            surface: pick(0x16181e, 0xffffff),
            surface_raised: pick(0x1e212a, 0xf0f2f5),
            surface_sunken: pick(0x0a0b0e, 0xeaecf0),
            scrim: hsla(0.0, 0.0, 0.0, if dark { 0.6 } else { 0.35 }),
            border: pick(0x282b35, 0xe2e4e9),
            border_strong: pick(0x3a3e4a, 0xc9ccd4),
            fg: pick(0xeceef2, 0x15171c),
            fg_muted: pick(0xa4a9b5, 0x545a66),
            fg_subtle: pick(0x6c7280, 0x8b919d),
            accent: pick(accent_dark, accent_light),
            accent_fg: hex(0xffffff),
            success: pick(0x3ecf8e, 0x14905c),
            warning: pick(0xf0a83a, 0xb87609),
            danger: pick(0xf0555c, 0xd23a42),
            info: pick(0x4aa8ff, 0x1c7ed6),
            radius: 10.0,
            accent_to: pick(accent_dark, accent_light),
            density: Density::Comfortable,
            shadows: Shadows::Normal,
            font_family: SANS.into(),
            mono_family: MONO.into(),
        }
    }

    /// A theme in the colours of `preset`.
    pub fn from_preset(preset: Preset, accent: Accent) -> Self {
        let mut t = Theme::new(preset.mode(), accent);
        let set = |c: &mut Hsla, v: u32| *c = hex(v);
        match preset {
            Preset::Dark => {}
            Preset::LightMono => {
                set(&mut t.bg, 0xeeedeb);
                set(&mut t.surface, 0xffffff);
                set(&mut t.surface_raised, 0xf5f4f2);
                set(&mut t.surface_sunken, 0xe6e5e2);
                set(&mut t.border, 0xe7e5e1);
                set(&mut t.border_strong, 0xcfccc6);
                set(&mut t.fg, 0x111111);
                set(&mut t.fg_muted, 0x55534f);
                set(&mut t.fg_subtle, 0x8d8a84);
                set(&mut t.accent, 0x111111);
                t.accent_to = t.accent;
                t.radius = 16.0;
            }
            Preset::SoftGradient => {
                set(&mut t.bg, 0xe9e6e1);
                set(&mut t.surface, 0xf8f6f3);
                set(&mut t.surface_raised, 0xf1eeea);
                set(&mut t.surface_sunken, 0xe2dfd9);
                set(&mut t.border, 0xe4e0da);
                set(&mut t.border_strong, 0xcdc8c0);
                set(&mut t.fg, 0x141823);
                set(&mut t.fg_muted, 0x5b5e68);
                set(&mut t.fg_subtle, 0x8f9199);
                set(&mut t.accent, 0xf0645a);
                set(&mut t.accent_to, 0xee4d9b);
                t.radius = 20.0;
            }
        }
        t
    }

    pub fn is_dark(&self) -> bool {
        self.mode == Mode::Dark
    }

    pub fn tone(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Neutral => self.fg_muted,
            Tone::Accent => self.accent,
            Tone::Success => self.success,
            Tone::Warning => self.warning,
            Tone::Danger => self.danger,
            Tone::Info => self.info,
        }
    }

    /// A faint fill of a tone, for soft badges and alerts.
    pub fn soft(&self, tone: Tone) -> Hsla {
        self.tone(tone).opacity(if self.is_dark() { 0.18 } else { 0.12 })
    }

    /// Colours for chart series and avatars; `ix` wraps around. The accent comes first and no
    /// other colour is close to it, so two series never look alike.
    pub fn series(&self, ix: usize) -> Hsla {
        const SPARE: [u32; 11] = [
            0x4aa8ff, 0x3ecf8e, 0xf0a83a, 0xf0555c, 0xc084fc, 0x2dd4bf, 0xf472b6, 0xa3e635, 0xfb923c, 0x94a3b8,
            0x818cf8,
        ];

        let near = |c: Hsla| {
            let d = (c.h - self.accent.h).abs();
            d.min(1.0 - d) < 0.05 && c.s > 0.2 && self.accent.s > 0.2
        };
        let others: Vec<Hsla> = SPARE.iter().map(|c| hex(*c)).filter(|c| !near(*c)).collect();
        // The accent, then the others; the cycle is one colour shorter when one is left out.
        match ix % (others.len() + 1) {
            0 => self.accent,
            k => others[k - 1],
        }
    }

    /// Padding or gap `px` scaled by the density.
    pub fn space(&self, px: f32) -> f32 {
        (px * self.density.scale()).round()
    }

    fn drop(&self, y: f32, blur: f32, alpha: f32) -> BoxShadow {
        let alpha = if self.is_dark() { alpha * 2.2 } else { alpha } * self.shadows.strength();
        BoxShadow {
            color: hsla(0.0, 0.0, 0.0, alpha.min(1.0)),
            offset: point(px(0.0), px(y)),
            blur_radius: px(blur),
            spread_radius: px(0.0),
            inset: false,
        }
    }

    pub fn shadow_sm(&self) -> Vec<BoxShadow> {
        if self.shadows == Shadows::None {
            return Vec::new();
        }
        vec![self.drop(1.0, 3.0, 0.10)]
    }

    pub fn shadow_md(&self) -> Vec<BoxShadow> {
        if self.shadows == Shadows::None {
            return Vec::new();
        }
        vec![self.drop(2.0, 6.0, 0.08), self.drop(8.0, 20.0, 0.10)]
    }

    pub fn shadow_lg(&self) -> Vec<BoxShadow> {
        if self.shadows == Shadows::None {
            return Vec::new();
        }
        vec![self.drop(6.0, 14.0, 0.10), self.drop(20.0, 48.0, 0.18)]
    }

    /// A coloured halo; `strength` from 0 to 1.
    pub fn glow(&self, color: Hsla, strength: f32) -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: color.opacity(0.55 * strength),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(22.0 * strength),
            spread_radius: px(1.0 * strength),
            inset: false,
        }]
    }

    /// The ring drawn around a focused control.
    pub fn focus_ring(&self) -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: self.accent.opacity(0.45),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(3.0),
            inset: false,
        }]
    }
}

/// `cx.theme()` anywhere an `App` is reachable.
pub trait ActiveTheme {
    fn theme(&self) -> &Theme;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Theme {
        self.global::<Theme>()
    }
}

pub fn init(cx: &mut App) {
    set(Theme::new(Mode::Dark, Accent::Violet), cx);
}

type Change = Rc<dyn Fn(&mut Theme)>;

struct Custom(Change);

impl Global for Custom {}

/// Change any colour, the radius or the fonts, and keep the change when the mode or accent is
/// switched: `theme::customize(|t| t.accent = rgb(0xff5500).into(), cx)`.
pub fn customize(change: impl Fn(&mut Theme) + 'static, cx: &mut App) {
    let change: Change = Rc::new(change);
    cx.set_global(Custom(change));
    let (mode, accent) = (cx.theme().mode, cx.theme().accent_name);
    set(build(mode, accent, cx), cx);
}

/// Everything a settings panel changes; kept across mode and accent switches.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    /// `None` is the classic light or dark theme of the mode.
    pub preset: Option<Preset>,
    /// `None` keeps what the preset or mode decides.
    pub radius: Option<f32>,
    pub density: Density,
    pub shadows: Shadows,
}

impl Global for Look {}

impl Default for Look {
    fn default() -> Self {
        Look {
            preset: None,
            radius: None,
            density: Density::Comfortable,
            shadows: Shadows::Normal,
        }
    }
}

/// The current look.
pub fn look(cx: &App) -> Look {
    cx.try_global::<Look>().copied().unwrap_or_default()
}

fn set_look(look: Look, cx: &mut App) {
    cx.set_global(look);
    let (mode, accent) = (cx.theme().mode, cx.theme().accent_name);
    set(build(mode, accent, cx), cx);
}

/// Switch to a preset: colours, mode and its own corner radius.
pub fn set_preset(preset: Preset, cx: &mut App) {
    let next = Look {
        preset: Some(preset),
        radius: None,
        ..look(cx)
    };
    cx.set_global(next);
    let accent = cx.theme().accent_name;
    set(build(preset.mode(), accent, cx), cx);
}

/// Corner radius of the base theme; cards and buttons follow.
pub fn set_radius(radius: f32, cx: &mut App) {
    set_look(Look { radius: Some(radius), ..look(cx) }, cx);
}

pub fn set_density(density: Density, cx: &mut App) {
    set_look(Look { density, ..look(cx) }, cx);
}

pub fn set_shadows(shadows: Shadows, cx: &mut App) {
    set_look(Look { shadows, ..look(cx) }, cx);
}

fn build(mode: Mode, accent: Accent, cx: &App) -> Theme {
    let look = look(cx);
    let mut theme = match look.preset.filter(|p| p.mode() == mode) {
        Some(preset) => Theme::from_preset(preset, accent),
        None => Theme::new(mode, accent),
    };
    // A preset keeps its own accent; the accent choice only applies to the classic themes.
    if let Some(r) = look.radius {
        theme.radius = r;
    }
    theme.density = look.density;
    theme.shadows = look.shadows;
    if let Some(custom) = cx.try_global::<Custom>() {
        (custom.0)(&mut theme);
    }
    theme
}

/// Replace the theme and repaint. Keeps the text inputs from `gpui-kit` in the same mode.
pub fn set(theme: Theme, cx: &mut App) {
    let kit = match theme.mode {
        Mode::Dark => ThemeMode::Dark,
        Mode::Light => ThemeMode::Light,
    };
    cx.set_global(theme);
    KitTheme::change(kit, None, cx);
    // The kit's inputs have their own font choice, which may not exist here.
    let kit_theme = KitTheme::global_mut(cx);
    kit_theme.font_family = SANS.into();
    kit_theme.mono_font_family = MONO.into();
    cx.refresh_windows();
}

pub fn set_mode(mode: Mode, cx: &mut App) {
    let accent = cx.theme().accent_name;
    // A preset belongs to one mode: leaving it returns to the classic themes.
    if look(cx).preset.is_some_and(|p| p.mode() != mode) {
        cx.set_global(Look { preset: None, ..look(cx) });
    }
    set(build(mode, accent, cx), cx);
}

pub fn set_accent(accent: Accent, cx: &mut App) {
    let mode = cx.theme().mode;
    set(build(mode, accent, cx), cx);
}
