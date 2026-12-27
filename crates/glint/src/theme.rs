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
            font_family: SANS.into(),
            mono_family: MONO.into(),
        }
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

    /// Colours for chart series and avatars; `ix` wraps around.
    pub fn series(&self, ix: usize) -> Hsla {
        [
            self.accent,
            self.info,
            self.success,
            self.warning,
            self.danger,
            hex(0xc084fc),
            hex(0x2dd4bf),
            hex(0xf472b6),
        ][ix % 8]
    }

    fn drop(&self, y: f32, blur: f32, alpha: f32) -> BoxShadow {
        let alpha = if self.is_dark() { alpha * 2.2 } else { alpha };
        BoxShadow {
            color: hsla(0.0, 0.0, 0.0, alpha.min(1.0)),
            offset: point(px(0.0), px(y)),
            blur_radius: px(blur),
            spread_radius: px(0.0),
            inset: false,
        }
    }

    pub fn shadow_sm(&self) -> Vec<BoxShadow> {
        vec![self.drop(1.0, 3.0, 0.10)]
    }

    pub fn shadow_md(&self) -> Vec<BoxShadow> {
        vec![self.drop(2.0, 6.0, 0.08), self.drop(8.0, 20.0, 0.10)]
    }

    pub fn shadow_lg(&self) -> Vec<BoxShadow> {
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

fn build(mode: Mode, accent: Accent, cx: &App) -> Theme {
    let mut theme = Theme::new(mode, accent);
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
    set(build(mode, accent, cx), cx);
}

pub fn set_accent(accent: Accent, cx: &mut App) {
    let mode = cx.theme().mode;
    set(build(mode, accent, cx), cx);
}
