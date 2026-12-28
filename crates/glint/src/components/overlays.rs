//! Things that float above the page: dialogs, sheets, popups, menus, toasts and guides.
//!
//! Every dismissable overlay joins one stack. Only the top one hears Escape, the arrow keys
//! and outside clicks, so nested overlays close one at a time.

use std::{rc::Rc, time::Duration};

use gpui::{
    AnimationExt as _, Div, DragMoveEvent, Empty, Global, MouseDownEvent, MouseUpEvent, Render, ScrollHandle,
    SpringConfig, Subscription, WeakEntity,
};
use web_time::Instant;

use crate::components::button::{Button, ButtonVariant, Size};
use crate::input::{Input, text_state};
use crate::overlay::{MODAL, TOAST, TriggerBounds, trigger_bounds, window_layer};
use crate::prelude::*;
use crate::presence::{Phase, presence};
use crate::reveal::{Easing, Entrance, Motion};
use crate::scroll::Scrollbar;
use crate::state::{keyed, sub_id, update};

/// Popups sit above dialogs, so a menu opened inside a dialog is still on top.
const POPUP_LAYER: usize = MODAL + 5;
const EXIT: Duration = Duration::from_millis(240);

// ---------------------------------------------------------------------------------------------
// Shared pieces
// ---------------------------------------------------------------------------------------------

/// Gets a key name; returns true when it used the key.
pub(crate) type KeyHandler = Rc<dyn Fn(&str, &mut Window, &mut App) -> bool>;

pub(crate) struct Layer {
    keys: Option<KeyHandler>,
    subscription: Option<Subscription>,
}

#[derive(Default)]
struct Layers(Vec<WeakEntity<Layer>>);

impl Global for Layers {}

/// Join (or leave) the overlay stack. Call on every render, open or not.
pub(crate) fn layer(
    id: ElementId,
    open: bool,
    keys: KeyHandler,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Layer> {
    let state = keyed(id, window, cx, || Layer {
        keys: None,
        subscription: None,
    });
    let joined = state.read(cx).subscription.is_some();
    if open && !joined {
        let me = state.downgrade();
        let layers = cx.default_global::<Layers>();
        layers.0.retain(|l| l.upgrade().is_some());
        layers.0.push(me.clone());
        let subscription = cx.intercept_keystrokes(move |event, window, cx| {
            let Some(me) = me.upgrade() else { return };
            if !is_top(&me, cx) {
                return;
            }
            let Some(keys) = me.read(cx).keys.clone() else {
                return;
            };
            if keys(event.keystroke.key.as_str(), window, cx) {
                cx.stop_propagation();
            }
        });
        state.update(cx, |s, _| s.subscription = Some(subscription));
    } else if !open && joined {
        let me = state.entity_id();
        cx.default_global::<Layers>()
            .0
            .retain(|l| l.entity_id() != me && l.upgrade().is_some());
        state.update(cx, |s, _| s.subscription = None);
    }
    state.update(cx, |s, _| s.keys = Some(keys));
    state
}

pub(crate) fn is_top(layer: &Entity<Layer>, cx: &App) -> bool {
    cx.try_global::<Layers>()
        .and_then(|l| l.0.iter().rev().find_map(|w| w.upgrade()))
        .is_some_and(|top| top.entity_id() == layer.entity_id())
}

fn noop() -> Handler {
    Rc::new(|_, _| {})
}

/// Escape runs `close`.
fn escape(close: Handler) -> KeyHandler {
    Rc::new(move |key, window, cx| {
        if key == "escape" {
            close(window, cx);
            true
        } else {
            false
        }
    })
}

/// Records where the parent is, like `overlay::probe`, and asks for another frame when it moved,
/// so things drawn from those bounds catch up.
pub fn measure(store: &Entity<TriggerBounds>) -> impl IntoElement {
    let store = store.clone();
    canvas(
        move |bounds, window, cx| {
            if store.read(cx).0 != bounds {
                store.update(cx, |s, _| s.0 = bounds);
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Fade and slide `el` in from `(dx, dy)`, and back out while exiting.
pub(crate) fn reveal<E: Styled + IntoElement + 'static>(
    id: ElementId,
    phase: Phase,
    (dx, dy): (f32, f32),
    el: E,
) -> AnyElement {
    let target = if phase == Phase::Entering { 1.0 } else { 0.0 };
    el.with_spring(
        id,
        motion::spring(motion::SNAPPY, target).from(0.0),
        move |el, v| {
            el.relative()
                .left(px(dx * (1.0 - v)))
                .top(px(dy * (1.0 - v)))
                .opacity(v.clamp(0.0, 1.0))
        },
    )
    .into_any_element()
}

// ---------------------------------------------------------------------------------------------
// Chosen entrances
// ---------------------------------------------------------------------------------------------
//
// Overlays take a `Motion` of their own rather than the app-wide one, which is paced for page
// content. `Grow` zooms, `Drop` and `Rise` come from above and below, the slides from a side.
// The delay is not used; leaving plays the entrance backwards.

/// What a dialog's parts follow when no motion is chosen.
fn overlay_motion() -> Motion {
    Motion::new(Entrance::Rise).duration(240).delay(0).stagger(40)
}

/// How long a closing overlay stays on screen.
fn leave_time(motion: Option<Motion>) -> Duration {
    match motion {
        Some(how) if how.entrance == Entrance::None => Duration::ZERO,
        Some(how) => Duration::from_millis(how.duration_ms + 40),
        None => EXIT,
    }
}

/// A spring that settles in about the chosen duration; `Back` and `Elastic` overshoot.
fn spring_of(how: Motion) -> SpringConfig {
    let speed = 6600.0 / how.duration_ms.max(60) as f32;
    let damping = match how.easing {
        Easing::Back => 0.62,
        Easing::Elastic => 0.38,
        _ => 1.0,
    };
    SpringConfig::new(speed * speed, 2.0 * damping * speed, 1.0)
}

/// How far from rest a panel starts.
fn travel(entrance: Entrance) -> (f32, f32) {
    match entrance {
        Entrance::Rise => (0.0, 24.0),
        Entrance::Drop => (0.0, -24.0),
        Entrance::SlideLeft => (48.0, 0.0),
        Entrance::SlideRight => (-48.0, 0.0),
        Entrance::None | Entrance::Fade | Entrance::Wipe | Entrance::Grow => (0.0, 0.0),
    }
}

/// Like [`reveal`], by the caller's `motion` when there is one. `width` lets `Grow` zoom.
fn panel_in<E: Styled + IntoElement + 'static>(
    id: ElementId,
    phase: Phase,
    motion: Option<Motion>,
    from: (f32, f32),
    width: Option<f32>,
    el: E,
) -> AnyElement {
    let Some(how) = motion else {
        return reveal(id, phase, from, el);
    };
    if how.entrance == Entrance::None {
        return el.into_any_element();
    }
    let target = if phase == Phase::Entering { 1.0 } else { 0.0 };
    let (dx, dy) = travel(how.entrance);
    let zoom = width.filter(|_| how.entrance == Entrance::Grow);
    el.with_spring(
        id,
        motion::spring(spring_of(how), target).from(0.0),
        move |el, v| {
            let el = el
                .relative()
                .left(px(dx * (1.0 - v)))
                .top(px(dy * (1.0 - v)))
                .opacity(v.clamp(0.0, 1.0));
            match zoom {
                Some(width) => el.w(px(width * (0.82 + 0.18 * v))),
                None => el,
            }
        },
    )
    .into_any_element()
}

/// Part `ix` of `count` of a dialog, following the panel in.
fn part(id: &ElementId, how: Motion, ix: usize, count: usize, el: impl IntoElement) -> AnyElement {
    let clock = how.delay(how.duration_ms / 3);
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_none()
        .child(el)
        .with_animation(
            sub_id(id, format!("part-{ix}")),
            clock.animation(count),
            move |d, t| {
                let v = clock.progress(t, ix, count);
                d.top(px(10.0 * (1.0 - v))).opacity(v.clamp(0.0, 1.0))
            },
        )
        .into_any_element()
}

/// The look shared by every floating panel.
fn surface(t: &Theme) -> Div {
    div()
        .bg(t.surface)
        .border_1()
        .border_color(t.border)
        .rounded(px(t.radius))
        .shadow(t.shadow_lg())
        .text_color(t.fg)
        .text_size(px(13.0))
}

/// Which side of the trigger a popup opens on, and how it lines up.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Placement {
    #[default]
    BottomStart,
    Bottom,
    BottomEnd,
    TopStart,
    Top,
    TopEnd,
    Left,
    Right,
}

impl Placement {
    /// Own corner, trigger corner, offset, and where the entrance slides from.
    fn geometry(self) -> (Anchor, Anchor, (f32, f32), (f32, f32)) {
        const GAP: f32 = 6.0;
        let (down, up) = ((0.0, -8.0), (0.0, 8.0));
        match self {
            Placement::BottomStart => (Anchor::TopLeft, Anchor::BottomLeft, (0.0, GAP), down),
            Placement::Bottom => (Anchor::TopCenter, Anchor::BottomCenter, (0.0, GAP), down),
            Placement::BottomEnd => (Anchor::TopRight, Anchor::BottomRight, (0.0, GAP), down),
            Placement::TopStart => (Anchor::BottomLeft, Anchor::TopLeft, (0.0, -GAP), up),
            Placement::Top => (Anchor::BottomCenter, Anchor::TopCenter, (0.0, -GAP), up),
            Placement::TopEnd => (Anchor::BottomRight, Anchor::TopRight, (0.0, -GAP), up),
            Placement::Left => (Anchor::RightCenter, Anchor::LeftCenter, (-GAP, 0.0), (8.0, 0.0)),
            Placement::Right => (Anchor::LeftCenter, Anchor::RightCenter, (GAP, 0.0), (-8.0, 0.0)),
        }
    }
}

/// Float `content` against `bounds`. `solid` blocks the mouse from what is underneath.
fn attach(
    bounds: Bounds<Pixels>,
    own: Anchor,
    on: Anchor,
    (x, y): (f32, f32),
    solid: bool,
    content: AnyElement,
) -> AnyElement {
    deferred(
        anchored()
            .anchor(own)
            .attach(bounds, on)
            .offset(point(px(x), px(y)))
            .child(div().when(solid, |d| d.occlude()).child(content)),
    )
    .with_priority(POPUP_LAYER)
    .into_any_element()
}

/// A dimmed window-sized layer. `inside` places the panel; a click on the dim part runs
/// `dismiss` when this overlay is the top one.
fn modal(
    id: &ElementId,
    phase: Phase,
    top: Entity<Layer>,
    dismiss: Option<Handler>,
    inside: AnyElement,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let scrim_color = cx.theme().scrim;
    let target = if phase == Phase::Entering { 1.0 } else { 0.0 };
    let scrim = div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .bg(scrim_color)
        .when_some(dismiss, |d, dismiss| {
            d.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if is_top(&top, cx) {
                    dismiss(window, cx);
                }
            })
        })
        .with_spring(
            sub_id(id, "scrim"),
            motion::spring(motion::SMOOTH, target).from(0.0),
            |d, v| d.opacity(v.clamp(0.0, 1.0)),
        );
    let root = div().relative().size_full().child(scrim).child(inside);
    window_layer(MODAL, window, root)
}

/// A full-size flex box used to place a panel inside `modal`.
fn stage() -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .justify_center()
        .items_center()
}

/// Nothing to draw, without taking a slot in the parent's layout.
fn nothing() -> AnyElement {
    div().absolute().into_any_element()
}

fn close_button(id: ElementId, close: Handler) -> Button {
    Button::new(id)
        .icon("x")
        .variant(ButtonVariant::Ghost)
        .tone(Tone::Neutral)
        .size(Size::Sm)
        .on_click(move |_, window, cx| close(window, cx))
}

fn title_block(t: &Theme, title: Option<SharedString>, description: Option<SharedString>) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .gap(px(4.0))
        .when_some(title, |d, title| {
            d.child(
                div()
                    .text_size(px(16.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
        })
        .when_some(description, |d, text| {
            d.child(div().text_color(t.fg_muted).child(text))
        })
}

// ---------------------------------------------------------------------------------------------
// Dialog and AlertDialog
// ---------------------------------------------------------------------------------------------

/// A centred window over the page. Controlled: the caller owns `open`.
#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    open: bool,
    title: Option<SharedString>,
    description: Option<SharedString>,
    width: f32,
    children: Vec<AnyElement>,
    footer: Vec<AnyElement>,
    on_close: Option<Handler>,
    motion: Option<Motion>,
    radius: Option<f32>,
    close_button: bool,
}

impl Dialog {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Dialog {
            id: id.into(),
            open: false,
            title: None,
            description: None,
            width: 440.0,
            children: Vec::new(),
            footer: Vec::new(),
            on_close: None,
            motion: None,
            radius: None,
            close_button: true,
        }
    }

    /// Entrance and speed; its `stagger_ms` spaces out the parts, 0 brings them together.
    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Add an action to the bottom row.
    pub fn footer(mut self, action: impl IntoElement) -> Self {
        self.footer.push(action.into_any_element());
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let close: Handler = self.on_close.unwrap_or_else(noop);
        let top = layer(
            sub_id(&self.id, "layer"),
            self.open,
            escape(close.clone()),
            window,
            cx,
        );
        let exit = leave_time(self.motion);
        let Some(phase) = presence(sub_id(&self.id, "presence"), self.open, exit, window, cx) else {
            return nothing();
        };
        let t = cx.theme().clone();
        let height = f32::from(window.viewport_size().height);
        let scroll = keyed(sub_id(&self.id, "scroll"), window, cx, ScrollHandle::new)
            .read(cx)
            .clone();
        let how = self.motion.unwrap_or_else(overlay_motion);
        let count = 1 + self.children.len() + usize::from(!self.footer.is_empty());
        let head = div()
            .flex()
            .items_start()
            .gap(px(12.0))
            .child(title_block(&t, self.title, self.description))
            .when(self.close_button, |d| {
                d.child(close_button(sub_id(&self.id, "x"), close.clone()))
            });
        let children: Vec<AnyElement> = self
            .children
            .into_iter()
            .enumerate()
            .map(|(ix, child)| part(&self.id, how, ix + 1, count, child))
            .collect();
        let body = div()
            .relative()
            .flex()
            .flex_col()
            .min_h_0()
            .child(
                div()
                    .id(sub_id(&self.id, "body"))
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .gap(px(10.0))
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .children(children),
            )
            .child(Scrollbar::new(sub_id(&self.id, "scrollbar"), &scroll));
        let footer = (!self.footer.is_empty()).then(|| {
            let row = div().flex().justify_end().gap(px(8.0)).children(self.footer);
            part(&self.id, how, count - 1, count, row)
        });
        let panel = surface(&t)
            .occlude()
            .w(px(self.width))
            .max_h(px((height - 80.0).max(200.0)))
            .flex()
            .flex_col()
            .gap(px(14.0))
            .p(px(20.0))
            .rounded(px(self.radius.unwrap_or(t.radius + 4.0)))
            .child(part(&self.id, how, 0, count, head))
            .child(body)
            .children(footer);
        let panel = panel_in(
            sub_id(&self.id, "panel"),
            phase,
            self.motion,
            (0.0, 24.0),
            Some(self.width),
            panel,
        );
        let inside = stage().child(panel).into_any_element();
        modal(&self.id, phase, top, Some(close), inside, window, cx)
    }
}

/// A question that must be answered: outside clicks do not close it.
#[derive(IntoElement)]
pub struct AlertDialog {
    id: ElementId,
    open: bool,
    title: SharedString,
    description: Option<SharedString>,
    confirm_label: SharedString,
    cancel_label: SharedString,
    tone: Tone,
    on_confirm: Option<Handler>,
    on_cancel: Option<Handler>,
}

impl AlertDialog {
    pub fn new(id: impl Into<ElementId>) -> Self {
        AlertDialog {
            id: id.into(),
            open: false,
            title: "Are you sure?".into(),
            description: None,
            confirm_label: "Confirm".into(),
            cancel_label: "Cancel".into(),
            tone: Tone::Accent,
            on_confirm: None,
            on_cancel: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn confirm_label(mut self, label: impl Into<SharedString>) -> Self {
        self.confirm_label = label.into();
        self
    }

    pub fn cancel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel_label = label.into();
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn on_confirm(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(f));
        self
    }

    /// Also runs on Escape.
    pub fn on_cancel(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cancel: Handler = self.on_cancel.unwrap_or_else(noop);
        let confirm: Handler = self.on_confirm.unwrap_or_else(noop);
        let top = layer(
            sub_id(&self.id, "layer"),
            self.open,
            escape(cancel.clone()),
            window,
            cx,
        );
        let Some(phase) = presence(sub_id(&self.id, "presence"), self.open, EXIT, window, cx) else {
            return nothing();
        };
        let t = cx.theme().clone();
        let icon = match self.tone {
            Tone::Danger | Tone::Warning => "triangle-alert",
            _ => "circle-question-mark",
        };
        let panel = surface(&t)
            .occlude()
            .w(px(400.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .p(px(20.0))
            .rounded(px(t.radius + 4.0))
            .child(
                div()
                    .flex()
                    .gap(px(14.0))
                    .child(
                        div()
                            .flex_none()
                            .size(px(38.0))
                            .rounded(px(19.0))
                            .bg(t.soft(self.tone))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(Icon::new(icon).size(18.0).color(t.tone(self.tone))),
                    )
                    .child(title_block(&t, Some(self.title), self.description)),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new(sub_id(&self.id, "cancel"))
                            .label(self.cancel_label)
                            .variant(ButtonVariant::Outline)
                            .tone(Tone::Neutral)
                            .on_click(move |_, window, cx| cancel(window, cx)),
                    )
                    .child(
                        Button::new(sub_id(&self.id, "confirm"))
                            .label(self.confirm_label)
                            .tone(self.tone)
                            .on_click(move |_, window, cx| confirm(window, cx)),
                    ),
            );
        let inside = stage()
            .child(reveal(sub_id(&self.id, "panel"), phase, (0.0, 24.0), panel))
            .into_any_element();
        modal(&self.id, phase, top, None, inside, window, cx)
    }
}

// ---------------------------------------------------------------------------------------------
// Drawer
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Side {
    Left,
    #[default]
    Right,
    Top,
    Bottom,
}

/// A panel that slides in from an edge. `size` is its width or height.
#[derive(IntoElement)]
pub struct Drawer {
    id: ElementId,
    open: bool,
    side: Side,
    size: f32,
    title: Option<SharedString>,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
    on_close: Option<Handler>,
    motion: Option<Motion>,
    close_button: bool,
}

impl Drawer {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Drawer {
            id: id.into(),
            open: false,
            side: Side::Right,
            size: 360.0,
            title: None,
            description: None,
            children: Vec::new(),
            on_close: None,
            motion: None,
            close_button: true,
        }
    }

    /// Entrance and speed. The slides come in from the drawer's own edge.
    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl ParentElement for Drawer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let close: Handler = self.on_close.unwrap_or_else(noop);
        let top = layer(
            sub_id(&self.id, "layer"),
            self.open,
            escape(close.clone()),
            window,
            cx,
        );
        let exit = leave_time(self.motion);
        let Some(phase) = presence(sub_id(&self.id, "presence"), self.open, exit, window, cx) else {
            return nothing();
        };
        let t = cx.theme().clone();
        let (side, extent) = (self.side, self.size);
        let scroll = keyed(sub_id(&self.id, "scroll"), window, cx, ScrollHandle::new)
            .read(cx)
            .clone();
        let how = self.motion.unwrap_or_else(overlay_motion);
        let count = 1 + self.children.len();
        let children: Vec<AnyElement> = self
            .children
            .into_iter()
            .enumerate()
            .map(|(ix, child)| part(&self.id, how, ix + 1, count, child))
            .collect();
        let head = div()
            .flex()
            .items_start()
            .gap(px(12.0))
            .child(title_block(&t, self.title, self.description))
            .when(self.close_button, |d| {
                d.child(close_button(sub_id(&self.id, "x"), close.clone()))
            });
        let panel = surface(&t)
            .absolute()
            .occlude()
            .rounded(px(0.0))
            .flex()
            .flex_col()
            .gap(px(14.0))
            .p(px(20.0))
            .map(|d| match side {
                Side::Left => d.top_0().h_full().w(px(extent)),
                Side::Right => d.top_0().h_full().w(px(extent)),
                Side::Top => d.left_0().w_full().h(px(extent)),
                Side::Bottom => d.left_0().w_full().h(px(extent)),
            })
            .child(part(&self.id, how, 0, count, head))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.0))
                    .child(
                        div()
                            .id(sub_id(&self.id, "body"))
                            .flex_1()
                            .min_h(px(0.0))
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .overflow_y_scroll()
                            .track_scroll(&scroll)
                            .children(children),
                    )
                    .child(Scrollbar::new(sub_id(&self.id, "scrollbar"), &scroll)),
            );
        let target = if phase == Phase::Entering { 1.0 } else { 0.0 };
        // Where the panel starts: how far past its edge, then how it moves and fades.
        let entrance = self.motion.map(|how| how.entrance);
        let config = self.motion.map_or(motion::SMOOTH, spring_of);
        let slides = matches!(
            entrance,
            None | Some(Entrance::SlideLeft | Entrance::SlideRight | Entrance::Wipe)
        );
        let panel = panel.with_spring(
            sub_id(&self.id, "slide"),
            motion::spring(config, target).from(0.0),
            move |d, v| {
                let v = if entrance == Some(Entrance::None) { 1.0 } else { v };
                let away = 1.0 - v;
                let edge = match entrance {
                    _ if slides => -(extent + 40.0) * away,
                    Some(Entrance::Rise | Entrance::Drop) => -48.0 * away,
                    _ => 0.0,
                };
                let d = match side {
                    Side::Left => d.left(px(edge)),
                    Side::Right => d.right(px(edge)),
                    Side::Top => d.top(px(edge)),
                    Side::Bottom => d.bottom(px(edge)),
                };
                let d = if slides { d } else { d.opacity(v.clamp(0.0, 1.0)) };
                if entrance != Some(Entrance::Grow) {
                    return d;
                }
                let grown = px(extent * (0.7 + 0.3 * v));
                match side {
                    Side::Left | Side::Right => d.w(grown),
                    Side::Top | Side::Bottom => d.h(grown),
                }
            },
        );
        let inside = div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(panel)
            .into_any_element();
        modal(&self.id, phase, top, Some(close), inside, window, cx)
    }
}

// ---------------------------------------------------------------------------------------------
// BottomSheet
// ---------------------------------------------------------------------------------------------

#[derive(Clone)]
struct SheetDrag(ElementId);

/// What follows the pointer during a drag: nothing, the sheet itself moves.
struct Ghost;

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

#[derive(Default)]
struct SheetState {
    was_open: bool,
    start: f32,
    offset: f32,
}

/// A sheet from the bottom edge. Drag the handle down far enough to close it.
#[derive(IntoElement)]
pub struct BottomSheet {
    id: ElementId,
    open: bool,
    height: f32,
    title: Option<SharedString>,
    children: Vec<AnyElement>,
    on_close: Option<Handler>,
}

impl BottomSheet {
    pub fn new(id: impl Into<ElementId>) -> Self {
        BottomSheet {
            id: id.into(),
            open: false,
            height: 340.0,
            title: None,
            children: Vec::new(),
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl ParentElement for BottomSheet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for BottomSheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let close: Handler = self.on_close.unwrap_or_else(noop);
        let top = layer(
            sub_id(&self.id, "layer"),
            self.open,
            escape(close.clone()),
            window,
            cx,
        );
        let state = keyed(sub_id(&self.id, "drag"), window, cx, SheetState::default);
        if state.read(cx).was_open != self.open {
            let open = self.open;
            state.update(cx, |s, _| {
                s.was_open = open;
                // Keep the offset while closing, so the sheet carries on downwards.
                if open {
                    s.offset = 0.0;
                }
            });
        }
        let Some(phase) = presence(sub_id(&self.id, "presence"), self.open, EXIT, window, cx) else {
            return nothing();
        };
        let t = cx.theme().clone();
        let height = self.height;
        let offset = state.read(cx).offset;

        let release = {
            let state = state.clone();
            let close = close.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                if state.read(cx).offset > height * 0.3 {
                    close(window, cx);
                } else {
                    update(&state, cx, |s| s.offset = 0.0);
                }
            })
        };
        let release_out = release.clone();
        let press = state.clone();
        let handle = div()
            .id(sub_id(&self.id, "handle"))
            .w_full()
            .h(px(26.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .cursor_grab()
            .child(div().w(px(44.0)).h(px(5.0)).rounded(px(3.0)).bg(t.border_strong))
            .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, _, cx| {
                let y = f32::from(e.position.y);
                press.update(cx, |s, _| s.start = y);
            })
            .on_drag(SheetDrag(self.id.clone()), |_, _, _, cx| cx.new(|_| Ghost))
            .on_mouse_up(MouseButton::Left, move |_: &MouseUpEvent, window, cx| {
                release(window, cx)
            })
            .on_mouse_up_out(MouseButton::Left, move |_: &MouseUpEvent, window, cx| {
                release_out(window, cx)
            });

        let panel = surface(&t)
            .occlude()
            .w_full()
            .max_w(px(560.0))
            .h(px(height))
            .flex()
            .flex_col()
            .px(px(20.0))
            .pb(px(20.0))
            .gap(px(10.0))
            .rounded_tl(px(18.0))
            .rounded_tr(px(18.0))
            .rounded_bl(px(0.0))
            .rounded_br(px(0.0))
            .child(handle)
            .when_some(self.title, |d, title| {
                d.child(
                    div()
                        .text_size(px(16.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
            })
            .child(
                div()
                    .id(sub_id(&self.id, "body"))
                    .flex_1()
                    .min_h(px(0.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .overflow_y_scroll()
                    .children(self.children),
            );

        let target = if phase == Phase::Entering { 1.0 } else { 0.0 };
        let dragged = div()
            .relative()
            .w_full()
            .flex()
            .justify_center()
            .child(panel)
            .with_spring(
                sub_id(&self.id, "follow"),
                motion::spring(motion::SNAPPY, offset),
                |d, v| d.top(px(v)),
            );
        let slider = div().absolute().left_0().w_full().child(dragged).with_spring(
            sub_id(&self.id, "slide"),
            motion::spring(motion::SMOOTH, target).from(0.0),
            move |d, v| d.bottom(px(-(height + 40.0) * (1.0 - v))),
        );

        let drag_id = self.id.clone();
        let drag_state = state.clone();
        let inside = div()
            .id(sub_id(&self.id, "stage"))
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(slider)
            .on_drag_move::<SheetDrag>(move |e: &DragMoveEvent<SheetDrag>, _, cx| {
                if e.drag(cx).0 != drag_id {
                    return;
                }
                let y = f32::from(e.event.position.y);
                update(&drag_state, cx, |s| s.offset = (y - s.start).max(0.0));
            })
            .into_any_element();
        modal(&self.id, phase, top, Some(close), inside, window, cx)
    }
}

// ---------------------------------------------------------------------------------------------
// Popover and Popconfirm
// ---------------------------------------------------------------------------------------------

type Content = Rc<dyn Fn(Handler, &mut Window, &mut App) -> AnyElement>;

/// A panel next to its trigger, opened by clicking it.
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    trigger: Option<AnyElement>,
    content: Option<Content>,
    placement: Placement,
    width: f32,
    motion: Option<Motion>,
    radius: Option<f32>,
    padding: f32,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Popover {
            id: id.into(),
            trigger: None,
            content: None,
            placement: Placement::BottomStart,
            width: 260.0,
            motion: None,
            radius: None,
            padding: 14.0,
        }
    }

    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// Build the panel; the first argument closes the popover.
    pub fn content(mut self, f: impl Fn(Handler, &mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.content = Some(Rc::new(f));
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open_state = keyed(sub_id(&self.id, "open"), window, cx, || false);
        let open = *open_state.read(cx);
        let bounds = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let close: Handler = {
            let open_state = open_state.clone();
            Rc::new(move |_, cx| update(&open_state, cx, |o| *o = false))
        };
        let top = layer(sub_id(&self.id, "layer"), open, escape(close.clone()), window, cx);
        let phase = presence(
            sub_id(&self.id, "presence"),
            open,
            leave_time(self.motion),
            window,
            cx,
        );
        let t = cx.theme().clone();
        let popup = phase.map(|phase| {
            let body = self
                .content
                .as_ref()
                .map(|content| content(close.clone(), window, cx));
            let at = bounds.read(cx).0;
            let outside = close.clone();
            let mut panel = surface(&t).w(px(self.width)).p(px(self.padding)).children(body);
            if let Some(radius) = self.radius {
                panel = panel.rounded(px(radius));
            }
            let panel = panel.when(phase == Phase::Entering, |d| {
                d.on_mouse_down_out(move |e, window, cx| {
                    if is_top(&top, cx) && !at.contains(&e.position) {
                        outside(window, cx);
                    }
                })
            });
            let (own, on, offset, from) = self.placement.geometry();
            attach(
                at,
                own,
                on,
                offset,
                true,
                panel_in(
                    sub_id(&self.id, "panel"),
                    phase,
                    self.motion,
                    from,
                    Some(self.width),
                    panel,
                ),
            )
        });
        div()
            .relative()
            .flex()
            .flex_none()
            .child(measure(&bounds))
            .child(
                div()
                    .id(sub_id(&self.id, "trigger"))
                    .children(self.trigger)
                    .on_click(move |_, _, cx| update(&open_state, cx, |o| *o = !*o)),
            )
            .children(popup)
    }
}

/// A small "are you sure?" popover next to the button that asks for it.
#[derive(IntoElement)]
pub struct Popconfirm {
    id: ElementId,
    trigger: Option<AnyElement>,
    title: SharedString,
    description: Option<SharedString>,
    confirm_label: SharedString,
    tone: Tone,
    placement: Placement,
    on_confirm: Option<Handler>,
}

impl Popconfirm {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Popconfirm {
            id: id.into(),
            trigger: None,
            title: "Are you sure?".into(),
            description: None,
            confirm_label: "Yes".into(),
            tone: Tone::Danger,
            placement: Placement::Top,
            on_confirm: None,
        }
    }

    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn confirm_label(mut self, label: impl Into<SharedString>) -> Self {
        self.confirm_label = label.into();
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn on_confirm(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Popconfirm {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let (title, description, label, tone) = (self.title, self.description, self.confirm_label, self.tone);
        let confirm = self.on_confirm;
        Popover::new(sub_id(&self.id, "popover"))
            .placement(self.placement)
            .width(240.0)
            .map(|p| match self.trigger {
                Some(trigger) => p.trigger(trigger),
                None => p,
            })
            .content(move |close, _, cx| {
                let t = cx.theme().clone();
                let cancel = close.clone();
                let confirm = confirm.clone();
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .child(Icon::new("circle-alert").size(16.0).color(t.tone(tone)))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(div().font_weight(FontWeight::SEMIBOLD).child(title.clone()))
                                    .when_some(description.clone(), |d, text| {
                                        d.child(div().text_color(t.fg_muted).child(text))
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap(px(8.0))
                            .child(
                                Button::new(sub_id(&id, "no"))
                                    .label("Cancel")
                                    .size(Size::Sm)
                                    .variant(ButtonVariant::Ghost)
                                    .tone(Tone::Neutral)
                                    .on_click(move |_, window, cx| cancel(window, cx)),
                            )
                            .child(
                                Button::new(sub_id(&id, "yes"))
                                    .label(label.clone())
                                    .size(Size::Sm)
                                    .tone(tone)
                                    .on_click(move |_, window, cx| {
                                        close(window, cx);
                                        if let Some(confirm) = &confirm {
                                            confirm(window, cx);
                                        }
                                    }),
                            ),
                    )
                    .into_any_element()
            })
    }
}

// ---------------------------------------------------------------------------------------------
// Tooltip and HoverCard
// ---------------------------------------------------------------------------------------------

#[derive(Default)]
struct HoverState {
    on_trigger: bool,
    on_card: bool,
    open: bool,
    generation: u64,
}

/// Open or close after a delay, unless the pointer changes its mind first.
fn hover_intent(
    state: &Entity<HoverState>,
    card: bool,
    inside: bool,
    delays: (u64, u64),
    window: &mut Window,
    cx: &mut App,
) {
    let (want, open, generation) = state.update(cx, |s, _| {
        if card {
            s.on_card = inside;
        } else {
            s.on_trigger = inside;
        }
        s.generation += 1;
        (s.on_trigger || s.on_card, s.open, s.generation)
    });
    if want == open {
        return;
    }
    let delay = Duration::from_millis(if want { delays.0 } else { delays.1 });
    let weak = state.downgrade();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(delay).await;
            cx.update(|_, cx| {
                weak.update(cx, |s, cx| {
                    if s.generation == generation {
                        s.open = want;
                        cx.notify();
                    }
                })
                .ok();
            })
            .ok();
        })
        .detach();
}

/// A short label that appears while the pointer rests on its child.
#[derive(IntoElement)]
pub struct Tooltip {
    id: ElementId,
    text: SharedString,
    shortcut: Option<SharedString>,
    placement: Placement,
    children: Vec<AnyElement>,
}

impl Tooltip {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Tooltip {
            id: id.into(),
            text: text.into(),
            shortcut: None,
            placement: Placement::Top,
            children: Vec::new(),
        }
    }

    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }
}

impl ParentElement for Tooltip {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = keyed(sub_id(&self.id, "hover"), window, cx, HoverState::default);
        let bounds = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let open = state.read(cx).open;
        let phase = presence(sub_id(&self.id, "presence"), open, EXIT, window, cx);
        let t = cx.theme().clone();
        let popup = phase.map(|phase| {
            let bubble = div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .px(px(9.0))
                .py(px(5.0))
                .rounded(px(6.0))
                .bg(t.fg)
                .text_color(t.bg)
                .text_size(px(12.0))
                .shadow(t.shadow_md())
                .child(self.text)
                .when_some(self.shortcut, |d, keys| {
                    d.child(div().opacity(0.6).text_size(px(11.0)).child(keys))
                });
            let (own, on, offset, from) = self.placement.geometry();
            attach(
                bounds.read(cx).0,
                own,
                on,
                offset,
                false,
                reveal(sub_id(&self.id, "bubble"), phase, from, bubble),
            )
        });
        div()
            .relative()
            .flex()
            .flex_none()
            .child(measure(&bounds))
            .child(
                div()
                    .id(sub_id(&self.id, "trigger"))
                    .children(self.children)
                    .on_hover(move |inside, window, cx| {
                        hover_intent(&state, false, *inside, (350, 60), window, cx)
                    }),
            )
            .children(popup)
    }
}

/// A rich preview card on hover; it stays open while the pointer is over it.
#[derive(IntoElement)]
pub struct HoverCard {
    id: ElementId,
    trigger: Option<AnyElement>,
    placement: Placement,
    width: f32,
    children: Vec<AnyElement>,
}

impl HoverCard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        HoverCard {
            id: id.into(),
            trigger: None,
            placement: Placement::Bottom,
            width: 280.0,
            children: Vec::new(),
        }
    }

    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

impl ParentElement for HoverCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for HoverCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = keyed(sub_id(&self.id, "hover"), window, cx, HoverState::default);
        let bounds = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let open = state.read(cx).open;
        let phase = presence(sub_id(&self.id, "presence"), open, EXIT, window, cx);
        let t = cx.theme().clone();
        let popup = phase.map(|phase| {
            let on_card = state.clone();
            let card = surface(&t)
                .id(sub_id(&self.id, "card"))
                .w(px(self.width))
                .p(px(14.0))
                .children(self.children)
                .on_hover(move |inside, window, cx| {
                    hover_intent(&on_card, true, *inside, (300, 160), window, cx)
                });
            let (own, on, offset, from) = self.placement.geometry();
            attach(
                bounds.read(cx).0,
                own,
                on,
                offset,
                true,
                reveal(sub_id(&self.id, "reveal"), phase, from, card),
            )
        });
        div()
            .relative()
            .flex()
            .flex_none()
            .child(measure(&bounds))
            .child(
                div()
                    .id(sub_id(&self.id, "trigger"))
                    .children(self.trigger)
                    .on_hover(move |inside, window, cx| {
                        hover_intent(&state, false, *inside, (300, 160), window, cx)
                    }),
            )
            .children(popup)
    }
}

// ---------------------------------------------------------------------------------------------
// Menus: DropdownMenu, ContextMenu (and Menubar, in navigation)
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum ItemKind {
    Action,
    Separator,
    Header,
}

/// One row of a menu.
#[derive(Clone)]
pub struct MenuItem {
    kind: ItemKind,
    label: SharedString,
    icon: Option<SharedString>,
    shortcut: Option<SharedString>,
    danger: bool,
    disabled: bool,
    selected: bool,
    submenu: Vec<MenuItem>,
    on_select: Option<Handler>,
    link: bool,
    content: Option<Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>>,
}

impl MenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        MenuItem {
            kind: ItemKind::Action,
            label: label.into(),
            icon: None,
            shortcut: None,
            danger: false,
            disabled: false,
            selected: false,
            submenu: Vec::new(),
            on_select: None,
            link: false,
            content: None,
        }
    }

    pub fn separator() -> Self {
        MenuItem {
            kind: ItemKind::Separator,
            ..MenuItem::new("")
        }
    }

    pub fn header(label: impl Into<SharedString>) -> Self {
        MenuItem {
            kind: ItemKind::Header,
            ..MenuItem::new(label)
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Tint the row as the current choice.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn submenu(mut self, items: Vec<MenuItem>) -> Self {
        self.submenu = items;
        self
    }

    pub fn on_select(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    /// Open a web page when chosen.
    pub fn link(mut self, url: impl Into<SharedString>) -> Self {
        let url = url.into();
        self.link = true;
        self.on_select = Some(Rc::new(move |_, cx| cx.open_url(&url)));
        self
    }

    /// Draw your own row in place of the label.
    pub fn content(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.content = Some(Rc::new(f));
        self
    }

    fn selectable(&self) -> bool {
        self.kind == ItemKind::Action && !self.disabled
    }
}

#[derive(Default)]
struct MenuState {
    was_open: bool,
    /// The row whose submenu is open, per depth.
    path: Vec<usize>,
    /// Highlighted row: (depth, index).
    active: Option<(usize, usize)>,
}

pub(crate) enum MenuAnchor {
    Below(Bounds<Pixels>, Placement),
    At(Point<Pixels>),
}

/// -1 for the left arrow, 1 for the right arrow, when the menu itself has no use for it.
pub(crate) type SideHandler = Rc<dyn Fn(i32, &mut Window, &mut App)>;

fn items_at<'a>(items: &'a [MenuItem], path: &[usize]) -> &'a [MenuItem] {
    let mut level = items;
    for &ix in path {
        match level.get(ix) {
            Some(item) => level = &item.submenu,
            None => return &[],
        }
    }
    level
}

/// The next selectable row from `from`, wrapping round.
fn step_item(items: &[MenuItem], from: Option<usize>, delta: i32) -> Option<usize> {
    let len = items.len() as i32;
    if len == 0 {
        return None;
    }
    let mut ix = match from {
        Some(ix) => ix as i32,
        None if delta > 0 => -1,
        None => len,
    };
    for _ in 0..len {
        ix = (ix + delta).rem_euclid(len);
        if items[ix as usize].selectable() {
            return Some(ix as usize);
        }
    }
    None
}

fn menu_key(
    key: &str,
    items: &[MenuItem],
    state: &Entity<MenuState>,
    close: &Handler,
    side: &Option<SideHandler>,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let (path, active) = {
        let s = state.read(cx);
        (s.path.clone(), s.active)
    };
    let depth = active.map_or(path.len(), |a| a.0).min(path.len());
    let level = items_at(items, &path[..depth]);
    let current = active.map(|a| a.1);
    let item = current.and_then(|ix| level.get(ix));
    match key {
        "escape" => close(window, cx),
        "up" | "down" => {
            let delta = if key == "up" { -1 } else { 1 };
            if let Some(next) = step_item(level, current, delta) {
                update(state, cx, |s| {
                    s.path.truncate(depth);
                    s.active = Some((depth, next));
                });
            }
        }
        "right" => match (current, item) {
            (Some(ix), Some(item)) if !item.submenu.is_empty() => {
                let first = step_item(&item.submenu, None, 1).unwrap_or(0);
                update(state, cx, |s| {
                    s.path.truncate(depth);
                    s.path.push(ix);
                    s.active = Some((depth + 1, first));
                });
            }
            _ => match side {
                Some(side) => side(1, window, cx),
                None => return false,
            },
        },
        "left" => {
            if depth > 0 {
                update(state, cx, |s| {
                    s.path.truncate(depth);
                    let parent = s.path.pop().unwrap_or(0);
                    s.active = Some((depth - 1, parent));
                });
            } else {
                match side {
                    Some(side) => side(-1, window, cx),
                    None => return false,
                }
            }
        }
        "enter" => {
            if let Some(item) = item.filter(|i| i.selectable() && i.submenu.is_empty()) {
                close(window, cx);
                if let Some(run) = &item.on_select {
                    run(window, cx);
                }
            }
        }
        _ => return false,
    }
    true
}

/// Draw a menu and its submenus. `keep_out` is the trigger: clicks there do not close it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn menu(
    id: &ElementId,
    open: bool,
    anchor: MenuAnchor,
    keep_out: Bounds<Pixels>,
    items: Rc<Vec<MenuItem>>,
    close: Handler,
    side: Option<SideHandler>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    menu_with(id, open, anchor, keep_out, items, close, side, None, window, cx)
}

/// [`menu`] with a chosen entrance.
#[allow(clippy::too_many_arguments)]
fn menu_with(
    id: &ElementId,
    open: bool,
    anchor: MenuAnchor,
    keep_out: Bounds<Pixels>,
    items: Rc<Vec<MenuItem>>,
    close: Handler,
    side: Option<SideHandler>,
    motion: Option<Motion>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let state = keyed(sub_id(id, "menu"), window, cx, MenuState::default);
    if state.read(cx).was_open != open {
        state.update(cx, |s, _| {
            s.was_open = open;
            if open {
                s.path.clear();
                s.active = None;
            }
        });
    }
    let keys: KeyHandler = {
        let (items, state, close) = (items.clone(), state.clone(), close.clone());
        Rc::new(move |key, window, cx| menu_key(key, &items, &state, &close, &side, window, cx))
    };
    let top = layer(sub_id(id, "layer"), open, keys, window, cx);
    let phase = presence(sub_id(id, "presence"), open, leave_time(motion), window, cx)?;
    let t = cx.theme().clone();
    let (path, active) = {
        let s = state.read(cx);
        (s.path.clone(), s.active)
    };

    let panels: Vec<Entity<TriggerBounds>> = (0..=path.len())
        .map(|d| trigger_bounds(sub_id(id, format!("panel-{d}")), window, cx))
        .collect();
    let mut inside = vec![keep_out];
    inside.extend(panels.iter().map(|p| p.read(cx).0));
    let inside = Rc::new(inside);

    let mut layers = Vec::new();
    for depth in 0..=path.len() {
        let level = items_at(&items, &path[..depth]);
        if level.is_empty() {
            break;
        }
        let mut panel = surface(&t)
            .relative()
            .min_w(px(if motion.is_some_and(|m| m.entrance == Entrance::Grow) {
                0.0
            } else {
                210.0
            }))
            .p(px(4.0))
            .flex()
            .flex_col()
            .id(sub_id(id, format!("list-{depth}")))
            // A menu longer than the window scrolls.
            .max_h(window.viewport_size().height - px(32.0))
            .overflow_y_scroll()
            .child(measure(&panels[depth]));
        for (ix, item) in level.iter().enumerate() {
            panel = panel.child(match item.kind {
                ItemKind::Separator => div()
                    .h(px(1.0))
                    .my(px(4.0))
                    .mx(px(-4.0))
                    .bg(t.border)
                    .into_any_element(),
                ItemKind::Header => div()
                    .px(px(8.0))
                    .py(px(4.0))
                    .text_size(px(11.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.fg_subtle)
                    .child(item.label.clone())
                    .into_any_element(),
                ItemKind::Action => {
                    let row_id = sub_id(id, format!("row-{depth}-{ix}"));
                    let has_sub = !item.submenu.is_empty();
                    let lit = active == Some((depth, ix)) || path.get(depth) == Some(&ix);
                    let ink = if item.danger { t.danger } else { t.fg };
                    let tint = if item.danger {
                        t.soft(Tone::Danger)
                    } else {
                        t.surface_raised
                    };
                    let bounds = has_sub.then(|| trigger_bounds(sub_id(&row_id, "bounds"), window, cx));
                    let hover_state = state.clone();
                    let select = item.on_select.clone();
                    let click_close = close.clone();
                    let selectable = item.selectable();
                    div()
                        .id(row_id)
                        .relative()
                        .flex_none()
                        .min_h(px(30.0))
                        .py(px(4.0))
                        .px(px(8.0))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .rounded(px(6.0))
                        .text_color(ink)
                        .when(item.selected, |d| d.bg(t.soft(Tone::Accent)))
                        .when(lit && selectable, |d| d.bg(tint))
                        .when(item.disabled, |d| d.opacity(0.45))
                        .when(selectable, |d| d.cursor_pointer())
                        .when_some(bounds.as_ref(), |d, b| d.child(measure(b)))
                        .when_some(item.icon.clone(), |d, name| {
                            d.child(Icon::new(name).size(15.0).color(ink))
                        })
                        .child(match &item.content {
                            Some(content) => div().flex_1().child(content(window, cx)),
                            None => div().flex_1().whitespace_nowrap().child(item.label.clone()),
                        })
                        .when(item.link, |d| {
                            d.child(Icon::new("external-link").size(13.0).color(t.fg_subtle))
                        })
                        .when_some(item.shortcut.clone(), |d, keys| {
                            d.child(
                                div()
                                    .pl(px(16.0))
                                    .text_size(px(11.0))
                                    .text_color(t.fg_subtle)
                                    .child(keys),
                            )
                        })
                        .when(has_sub, |d| {
                            d.child(Icon::new("chevron-right").size(14.0).color(t.fg_subtle))
                        })
                        .on_hover(move |over, _, cx| {
                            if *over {
                                update(&hover_state, cx, |s| {
                                    s.path.truncate(depth);
                                    if has_sub && selectable {
                                        s.path.push(ix);
                                    }
                                    s.active = Some((depth, ix));
                                });
                            }
                        })
                        .when(selectable && !has_sub, |d| {
                            d.on_click(move |_, window, cx| {
                                click_close(window, cx);
                                if let Some(run) = &select {
                                    run(window, cx);
                                }
                            })
                        })
                        .into_any_element()
                }
            });
        }
        if depth == 0 && phase == Phase::Entering {
            let (inside, close, top) = (inside.clone(), close.clone(), top.clone());
            panel = panel.on_mouse_down_out(move |e, window, cx| {
                if is_top(&top, cx) && !inside.iter().any(|b| b.contains(&e.position)) {
                    close(window, cx);
                }
            });
        }
        let panel_id = sub_id(id, format!("reveal-{depth}"));
        layers.push(if depth == 0 {
            match &anchor {
                MenuAnchor::Below(bounds, placement) => {
                    let (own, on, offset, from) = placement.geometry();
                    attach(
                        *bounds,
                        own,
                        on,
                        offset,
                        true,
                        panel_in(panel_id, phase, motion, from, Some(210.0), panel),
                    )
                }
                MenuAnchor::At(position) => deferred(
                    anchored()
                        .position(*position)
                        .snap_to_window_with_margin(px(8.0))
                        .child(div().occlude().child(panel_in(
                            panel_id,
                            phase,
                            motion,
                            (0.0, -8.0),
                            Some(210.0),
                            panel,
                        ))),
                )
                .with_priority(POPUP_LAYER)
                .into_any_element(),
            }
        } else {
            let row_id = sub_id(id, format!("row-{}-{}", depth - 1, path[depth - 1]));
            let row = trigger_bounds(sub_id(&row_id, "bounds"), window, cx);
            attach(
                row.read(cx).0,
                Anchor::TopLeft,
                Anchor::TopRight,
                (6.0, -5.0),
                true,
                panel_in(panel_id, phase, motion, (-8.0, 0.0), Some(210.0), panel),
            )
        });
    }
    Some(div().absolute().children(layers).into_any_element())
}

/// A menu that opens from a trigger, with icons, shortcuts, submenus and arrow keys.
#[derive(IntoElement)]
pub struct DropdownMenu {
    id: ElementId,
    trigger: Option<AnyElement>,
    items: Vec<MenuItem>,
    placement: Placement,
    motion: Option<Motion>,
}

impl DropdownMenu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        DropdownMenu {
            id: id.into(),
            trigger: None,
            items: Vec::new(),
            placement: Placement::BottomStart,
            motion: None,
        }
    }

    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn items(mut self, items: Vec<MenuItem>) -> Self {
        self.items = items;
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }
}

impl RenderOnce for DropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open_state = keyed(sub_id(&self.id, "open"), window, cx, || false);
        let open = *open_state.read(cx);
        let bounds = trigger_bounds(sub_id(&self.id, "bounds"), window, cx);
        let close: Handler = {
            let open_state = open_state.clone();
            Rc::new(move |_, cx| update(&open_state, cx, |o| *o = false))
        };
        let at = bounds.read(cx).0;
        let popup = menu_with(
            &self.id,
            open,
            MenuAnchor::Below(at, self.placement),
            at,
            Rc::new(self.items),
            close,
            None,
            self.motion,
            window,
            cx,
        );
        div()
            .relative()
            .flex()
            .flex_none()
            .child(measure(&bounds))
            .child(
                div()
                    .id(sub_id(&self.id, "trigger"))
                    .children(self.trigger)
                    .on_click(move |_, _, cx| update(&open_state, cx, |o| *o = !*o)),
            )
            .children(popup)
    }
}

/// Right-click its children to open a menu at the pointer.
#[derive(IntoElement)]
pub struct ContextMenu {
    motion: Option<Motion>,
    id: ElementId,
    items: Vec<MenuItem>,
    children: Vec<AnyElement>,
}

impl ContextMenu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ContextMenu {
            motion: None,
            id: id.into(),
            items: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn items(mut self, items: Vec<MenuItem>) -> Self {
        self.items = items;
        self
    }
}

impl ParentElement for ContextMenu {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = keyed(sub_id(&self.id, "at"), window, cx, || {
            (false, Point::<Pixels>::default())
        });
        let (open, position) = *state.read(cx);
        let close: Handler = {
            let state = state.clone();
            Rc::new(move |_, cx| update(&state, cx, |s| s.0 = false))
        };
        let popup = menu_with(
            &self.id,
            open,
            MenuAnchor::At(position),
            Bounds::default(),
            Rc::new(self.items),
            close,
            None,
            self.motion,
            window,
            cx,
        );
        div()
            .id(sub_id(&self.id, "area"))
            .children(self.children)
            .on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, _, cx| {
                let at = e.position;
                update(&state, cx, |s| *s = (true, at));
            })
            .children(popup)
    }
}

// ---------------------------------------------------------------------------------------------
// CommandPalette
// ---------------------------------------------------------------------------------------------

/// An entry of the command palette.
#[derive(Clone)]
pub struct Command {
    label: SharedString,
    group: Option<SharedString>,
    icon: Option<SharedString>,
    shortcut: Option<SharedString>,
    on_run: Option<Handler>,
}

impl Command {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Command {
            label: label.into(),
            group: None,
            icon: None,
            shortcut: None,
            on_run: None,
        }
    }

    /// Commands of one group should be next to each other.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    pub fn on_run(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_run = Some(Rc::new(f));
        self
    }

    /// Every typed word must appear, in any order.
    fn matches(&self, query: &str) -> bool {
        let text = format!("{} {}", self.group.as_deref().unwrap_or(""), self.label).to_lowercase();
        query
            .to_lowercase()
            .split_whitespace()
            .all(|word| text.contains(word))
    }
}

#[derive(Default)]
struct PaletteState {
    was_open: bool,
    selected: usize,
    query: SharedString,
}

/// Search and run anything from the keyboard.
#[derive(IntoElement)]
pub struct CommandPalette {
    id: ElementId,
    open: bool,
    placeholder: SharedString,
    commands: Vec<Command>,
    on_close: Option<Handler>,
}

impl CommandPalette {
    pub fn new(id: impl Into<ElementId>) -> Self {
        CommandPalette {
            id: id.into(),
            open: false,
            placeholder: "Type a command...".into(),
            commands: Vec::new(),
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    pub fn commands(mut self, commands: Vec<Command>) -> Self {
        self.commands = commands;
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for CommandPalette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let close: Handler = self.on_close.unwrap_or_else(noop);
        let state = keyed(sub_id(&self.id, "state"), window, cx, PaletteState::default);
        let input = text_state(sub_id(&self.id, "input"), self.placeholder, window, cx);
        let scroll = keyed(sub_id(&self.id, "scroll"), window, cx, ScrollHandle::new)
            .read(cx)
            .clone();

        if state.read(cx).was_open != self.open {
            let open = self.open;
            state.update(cx, |s, _| {
                s.was_open = open;
                if open {
                    s.selected = 0;
                }
            });
            if open {
                let input = input.clone();
                window.defer(cx, move |window, cx| {
                    input.update(cx, |s, cx| {
                        s.set_value(SharedString::default(), window, cx);
                        s.focus(window, cx);
                    });
                });
            }
        }

        let query = input.read(cx).value();
        if state.read(cx).query != query {
            let query = query.clone();
            state.update(cx, |s, _| {
                s.query = query;
                s.selected = 0;
            });
        }

        let found: Rc<Vec<Command>> =
            Rc::new(self.commands.into_iter().filter(|c| c.matches(&query)).collect());
        // Which child of the list each command is, counting the group headings.
        let mut children_of = Vec::with_capacity(found.len());
        let (mut child, mut last_group) = (0usize, None);
        for command in found.iter() {
            if command.group.is_some() && command.group != last_group {
                child += 1;
            }
            last_group = command.group.clone();
            children_of.push(child);
            child += 1;
        }

        let run: Rc<dyn Fn(usize, &mut Window, &mut App)> = {
            let (found, close) = (found.clone(), close.clone());
            Rc::new(move |ix, window, cx| {
                if let Some(command) = found.get(ix) {
                    close(window, cx);
                    if let Some(on_run) = &command.on_run {
                        on_run(window, cx);
                    }
                }
            })
        };
        let keys: KeyHandler = {
            let (state, close, run, scroll) = (state.clone(), close.clone(), run.clone(), scroll.clone());
            let count = found.len();
            Rc::new(move |key, window, cx| {
                let selected = state.read(cx).selected;
                match key {
                    "escape" => close(window, cx),
                    "enter" => run(selected, window, cx),
                    "up" | "down" if count > 0 => {
                        let delta = if key == "up" { count - 1 } else { 1 };
                        let next = (selected + delta) % count;
                        if let Some(&child) = children_of.get(next) {
                            scroll.scroll_to_item(child);
                        }
                        update(&state, cx, |s| s.selected = next);
                    }
                    _ => return false,
                }
                true
            })
        };
        let top = layer(sub_id(&self.id, "layer"), self.open, keys, window, cx);
        let Some(phase) = presence(sub_id(&self.id, "presence"), self.open, EXIT, window, cx) else {
            return nothing();
        };

        let t = cx.theme().clone();
        let selected = state.read(cx).selected;
        let mut list = div()
            .id(sub_id(&self.id, "list"))
            .flex()
            .flex_col()
            .max_h(px(320.0))
            .p(px(6.0))
            .overflow_y_scroll()
            .track_scroll(&scroll);
        let mut last_group = None;
        for (ix, command) in found.iter().enumerate() {
            if let Some(group) = command.group.clone()
                && command.group != last_group
            {
                list = list.child(
                    div()
                        .flex_none()
                        .px(px(10.0))
                        .pt(px(8.0))
                        .pb(px(4.0))
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.fg_subtle)
                        .child(group),
                );
            }
            last_group = command.group.clone();
            let on = ix == selected;
            let ink = if on { t.fg } else { t.fg_muted };
            let (run, state) = (run.clone(), state.clone());
            list = list.child(
                div()
                    .id(sub_id(&self.id, format!("command-{ix}")))
                    .flex_none()
                    .h(px(36.0))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .text_color(ink)
                    .when(on, |d| d.bg(t.soft(Tone::Accent)))
                    .when_some(command.icon.clone(), |d, name| {
                        d.child(Icon::new(name).size(16.0).color(ink))
                    })
                    .child(div().flex_1().child(command.label.clone()))
                    .when_some(command.shortcut.clone(), |d, keys| {
                        d.child(div().text_size(px(11.0)).text_color(t.fg_subtle).child(keys))
                    })
                    .on_hover(move |over, _, cx| {
                        if *over {
                            update(&state, cx, |s| s.selected = ix);
                        }
                    })
                    .on_click(move |_, window, cx| run(ix, window, cx)),
            );
        }
        if found.is_empty() {
            list = list.child(
                div()
                    .py(px(24.0))
                    .flex()
                    .justify_center()
                    .text_color(t.fg_subtle)
                    .child("Nothing matches"),
            );
        }

        let panel = surface(&t)
            .occlude()
            .w(px(560.0))
            .rounded(px(t.radius + 4.0))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(14.0))
                    .py(px(8.0))
                    .border_b_1()
                    .border_color(t.border)
                    .child(Icon::new("search").size(16.0).color(t.fg_subtle))
                    .child(
                        div()
                            .flex_1()
                            .child(Input::new(&input).appearance(false).bordered(false)),
                    ),
            )
            .child(list);
        let inside = stage()
            .justify_start()
            .flex_col()
            .pt(px(110.0))
            .child(reveal(sub_id(&self.id, "panel"), phase, (0.0, -16.0), panel))
            .into_any_element();
        modal(&self.id, phase, top, Some(close), inside, window, cx)
    }
}

// ---------------------------------------------------------------------------------------------
// ToastStack
// ---------------------------------------------------------------------------------------------

/// A short message that leaves by itself. Show it with [`toast`].
#[derive(Clone)]
pub struct Toast {
    title: SharedString,
    description: Option<SharedString>,
    tone: Tone,
    icon: Option<SharedString>,
    action: Option<(SharedString, Handler)>,
    duration: Duration,
}

impl Toast {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Toast {
            title: title.into(),
            description: None,
            tone: Tone::Neutral,
            icon: None,
            action: None,
            duration: Duration::from_millis(4000),
        }
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }

    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }
}

struct ToastEntry {
    key: usize,
    toast: Toast,
    leaving: bool,
}

#[derive(Default)]
struct Toasts {
    list: Vec<ToastEntry>,
    next: usize,
    hovered: bool,
    /// How long a leaving toast takes, as the stack drawing it says.
    exit: Option<Duration>,
}

impl Global for Toasts {}

/// Queue a toast; a [`ToastStack`] somewhere in the window draws it.
pub fn toast(toast: Toast, window: &mut Window, cx: &mut App) {
    let duration = toast.duration;
    let toasts = cx.default_global::<Toasts>();
    toasts.next += 1;
    let key = toasts.next;
    toasts.list.push(ToastEntry {
        key,
        toast,
        leaving: false,
    });
    cx.refresh_windows();
    window
        .spawn(cx, async move |cx| {
            // Wait again while the pointer rests on the stack.
            loop {
                cx.background_executor().timer(duration).await;
                let held = cx.update(|_, cx| cx.try_global::<Toasts>().is_some_and(|t| t.hovered));
                match held {
                    Ok(true) => continue,
                    Ok(false) => break,
                    Err(_) => return,
                }
            }
            cx.update(|window, cx| dismiss_toast(key, window, cx)).ok();
        })
        .detach();
}

fn dismiss_toast(key: usize, window: &mut Window, cx: &mut App) {
    let toasts = cx.default_global::<Toasts>();
    let Some(entry) = toasts.list.iter_mut().find(|e| e.key == key && !e.leaving) else {
        return;
    };
    entry.leaving = true;
    let exit = toasts.exit.unwrap_or(EXIT);
    cx.refresh_windows();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(exit).await;
            cx.update(|_, cx| {
                let toasts = cx.default_global::<Toasts>();
                toasts.list.retain(|e| e.key != key);
                if toasts.list.is_empty() {
                    toasts.hovered = false;
                }
                cx.refresh_windows();
            })
            .ok();
        })
        .detach();
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ToastCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ToastVariant {
    #[default]
    Surface,
    /// Tinted with the toast's tone.
    Soft,
    /// A spine of the tone down the left side.
    Accent,
}

/// Draws the queued toasts in a corner. Put one in the window.
#[derive(IntoElement)]
pub struct ToastStack {
    id: ElementId,
    corner: ToastCorner,
    motion: Option<Motion>,
    width: f32,
    variant: ToastVariant,
}

impl ToastStack {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ToastStack {
            id: id.into(),
            corner: ToastCorner::BottomRight,
            motion: None,
            width: 340.0,
            variant: ToastVariant::Surface,
        }
    }

    /// How toasts arrive and leave; without one they slide in from the nearer side.
    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn variant(mut self, variant: ToastVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn corner(mut self, corner: ToastCorner) -> Self {
        self.corner = corner;
        self
    }
}

impl RenderOnce for ToastStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let entries: Vec<(usize, Toast, bool)> = cx
            .try_global::<Toasts>()
            .map(|t| {
                t.list
                    .iter()
                    .map(|e| (e.key, e.toast.clone(), e.leaving))
                    .collect()
            })
            .unwrap_or_default();
        if entries.is_empty() {
            return nothing();
        }
        cx.default_global::<Toasts>().exit = Some(leave_time(self.motion));
        let t = cx.theme().clone();
        let view = window.viewport_size();
        const PAD: f32 = 16.0;
        let (right, bottom) = (view.width - px(PAD), view.height - px(PAD));
        let (position, own, from) = match self.corner {
            ToastCorner::TopLeft => (point(px(PAD), px(PAD)), Anchor::TopLeft, -60.0),
            ToastCorner::TopRight => (point(right, px(PAD)), Anchor::TopRight, 60.0),
            ToastCorner::BottomLeft => (point(px(PAD), bottom), Anchor::BottomLeft, -60.0),
            ToastCorner::BottomRight => (point(right, bottom), Anchor::BottomRight, 60.0),
        };
        let cards: Vec<AnyElement> = entries
            .into_iter()
            .map(|(key, item, leaving)| {
                let ink = t.tone(item.tone);
                let icon = item.icon.clone().unwrap_or_else(|| {
                    match item.tone {
                        Tone::Success => "circle-check",
                        Tone::Warning => "triangle-alert",
                        Tone::Danger => "circle-alert",
                        _ => "info",
                    }
                    .into()
                });
                let card = surface(&t)
                    .occlude()
                    .w(px(self.width))
                    .map(|d| match self.variant {
                        ToastVariant::Surface => d,
                        ToastVariant::Soft => d
                            .bg(motion::mix(t.surface, ink, 0.14))
                            .border_color(ink.opacity(0.4)),
                        ToastVariant::Accent => d.border_l(px(4.0)).border_color(ink),
                    })
                    .p(px(12.0))
                    .flex()
                    .items_start()
                    .gap(px(10.0))
                    .child(Icon::new(icon).size(18.0).color(ink))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(item.title))
                            .when_some(item.description, |d, text| {
                                d.child(div().text_color(t.fg_muted).child(text))
                            }),
                    )
                    .when_some(item.action, |d, (label, run)| {
                        d.child(
                            Button::new(sub_id(&self.id, format!("action-{key}")))
                                .label(label)
                                .size(Size::Sm)
                                .variant(ButtonVariant::Soft)
                                .on_click(move |_, window, cx| {
                                    run(window, cx);
                                    dismiss_toast(key, window, cx);
                                }),
                        )
                    })
                    .child(close_button(
                        sub_id(&self.id, format!("close-{key}")),
                        Rc::new(move |window, cx| dismiss_toast(key, window, cx)),
                    ));
                let phase = if leaving { Phase::Exiting } else { Phase::Entering };
                panel_in(
                    sub_id(&self.id, format!("toast-{key}")),
                    phase,
                    self.motion,
                    (from, 0.0),
                    Some(self.width),
                    card,
                )
            })
            .collect();
        let column = div()
            .id(sub_id(&self.id, "column"))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .children(cards)
            .on_hover(|over, _, cx| cx.default_global::<Toasts>().hovered = *over);
        deferred(anchored().position(position).anchor(own).child(column))
            .with_priority(TOAST)
            .into_any_element()
    }
}

// ---------------------------------------------------------------------------------------------
// NotificationBanner
// ---------------------------------------------------------------------------------------------

/// A full-width notice inside the page that folds away when closed.
#[derive(IntoElement)]
pub struct NotificationBanner {
    id: ElementId,
    text: SharedString,
    open: bool,
    tone: Tone,
    icon: SharedString,
    action: Option<(SharedString, Handler)>,
    on_close: Option<Handler>,
}

impl NotificationBanner {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        NotificationBanner {
            id: id.into(),
            text: text.into(),
            open: true,
            tone: Tone::Accent,
            icon: "info".into(),
            action: None,
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }

    /// Shows the close button.
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for NotificationBanner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(phase) = presence(sub_id(&self.id, "presence"), self.open, EXIT, window, cx) else {
            return nothing();
        };
        let t = cx.theme().clone();
        let ink = t.tone(self.tone);
        let bar = div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(10.0))
            .px(px(14.0))
            .py(px(8.0))
            .rounded(px(t.radius))
            .bg(t.soft(self.tone))
            .border_1()
            .border_color(ink.opacity(0.35))
            .text_size(px(13.0))
            .text_color(t.fg)
            .child(Icon::new(self.icon).size(16.0).color(ink))
            .child(div().flex_1().child(self.text))
            .when_some(self.action, |d, (label, run)| {
                d.child(
                    Button::new(sub_id(&self.id, "action"))
                        .label(label)
                        .size(Size::Sm)
                        .variant(ButtonVariant::Soft)
                        .tone(self.tone)
                        .on_click(move |_, window, cx| run(window, cx)),
                )
            })
            .when_some(self.on_close, |d, close| {
                d.child(close_button(sub_id(&self.id, "x"), close))
            });
        let target = if phase == Phase::Entering { 1.0 } else { 0.0 };
        div()
            .w_full()
            .overflow_hidden()
            .child(bar)
            .with_spring(
                sub_id(&self.id, "fold"),
                motion::spring(motion::SMOOTH, target).from(0.0),
                |d, v| {
                    let v = v.clamp(0.0, 1.0);
                    d.max_h(px(96.0 * v)).opacity(v)
                },
            )
            .into_any_element()
    }
}

// ---------------------------------------------------------------------------------------------
// Tour
// ---------------------------------------------------------------------------------------------

/// One stop of a tour. Fill `target` by putting [`measure`]`(&target)` inside the element.
#[derive(Clone)]
pub struct TourStep {
    target: Entity<TriggerBounds>,
    title: SharedString,
    body: SharedString,
}

impl TourStep {
    pub fn new(
        target: &Entity<TriggerBounds>,
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
    ) -> Self {
        TourStep {
            target: target.clone(),
            title: title.into(),
            body: body.into(),
        }
    }
}

struct Glide {
    from: [f32; 4],
    to: [f32; 4],
    since: Instant,
}

impl Glide {
    fn at(&self) -> ([f32; 4], bool) {
        let t = (self.since.elapsed().as_secs_f32() / 0.32).min(1.0);
        let e = motion::ease_out_cubic(t);
        let mut now = [0.0; 4];
        for (i, v) in now.iter_mut().enumerate() {
            *v = lerp(self.from[i], self.to[i], e);
        }
        (now, t >= 1.0)
    }
}

/// A guided walk: the page dims except for a hole that moves from target to target.
#[derive(IntoElement)]
pub struct Tour {
    id: ElementId,
    open: bool,
    step: usize,
    steps: Vec<TourStep>,
    on_step: Option<ValueHandler<usize>>,
    on_close: Option<Handler>,
}

impl Tour {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Tour {
            id: id.into(),
            open: false,
            step: 0,
            steps: Vec::new(),
            on_step: None,
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn step(mut self, step: usize) -> Self {
        self.step = step;
        self
    }

    pub fn steps(mut self, steps: Vec<TourStep>) -> Self {
        self.steps = steps;
        self
    }

    pub fn on_step(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_step = Some(Rc::new(f));
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Tour {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let close: Handler = self.on_close.unwrap_or_else(noop);
        let count = self.steps.len();
        let ix = self.step.min(count.saturating_sub(1));
        let go: Rc<dyn Fn(i32, &mut Window, &mut App)> = {
            let (on_step, close) = (self.on_step.clone(), close.clone());
            Rc::new(move |delta, window, cx| {
                let next = ix as i32 + delta;
                if next >= count as i32 {
                    close(window, cx);
                } else if let Some(on_step) = &on_step {
                    on_step(&(next.max(0) as usize), window, cx);
                }
            })
        };
        let keys: KeyHandler = {
            let (go, close) = (go.clone(), close.clone());
            Rc::new(move |key, window, cx| {
                match key {
                    "escape" => close(window, cx),
                    "right" | "enter" => go(1, window, cx),
                    "left" => go(-1, window, cx),
                    _ => return false,
                }
                true
            })
        };
        layer(sub_id(&self.id, "layer"), self.open, keys, window, cx);
        let phase = presence(sub_id(&self.id, "presence"), self.open, EXIT, window, cx);
        let (Some(phase), Some(step)) = (phase, self.steps.get(ix).cloned()) else {
            return nothing();
        };

        let t = cx.theme().clone();
        let b = step.target.read(cx).0;
        const PAD: f32 = 6.0;
        let goal = [
            f32::from(b.origin.x) - PAD,
            f32::from(b.origin.y) - PAD,
            f32::from(b.size.width) + PAD * 2.0,
            f32::from(b.size.height) + PAD * 2.0,
        ];
        let glide = keyed(sub_id(&self.id, "glide"), window, cx, || Glide {
            from: goal,
            to: goal,
            since: Instant::now(),
        });
        if glide.read(cx).to != goal {
            glide.update(cx, |g, _| {
                g.from = g.at().0;
                g.to = goal;
                g.since = Instant::now();
            });
        }
        let ([x, y, w, h], settled) = glide.read(cx).at();
        if !settled {
            window.request_animation_frame();
        }

        let view = window.viewport_size();
        let (vw, vh) = (f32::from(view.width), f32::from(view.height));
        let dim = |left: f32, top: f32, width: f32, height: f32| {
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(width.max(0.0)))
                .h(px(height.max(0.0)))
                .bg(t.scrim)
        };
        let shade = div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(dim(0.0, 0.0, vw, y))
            .child(dim(0.0, y + h, vw, vh - y - h))
            .child(dim(0.0, y, x, h))
            .child(dim(x + w, y, vw - x - w, h))
            .child(
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(w))
                    .h(px(h))
                    .rounded(px(t.radius))
                    .border_2()
                    .border_color(t.accent),
            );
        let target = if phase == Phase::Entering { 1.0 } else { 0.0 };
        let shade = shade.with_spring(
            sub_id(&self.id, "shade"),
            motion::spring(motion::SMOOTH, target).from(0.0),
            |d, v| d.opacity(v.clamp(0.0, 1.0)),
        );

        const CARD: f32 = 300.0;
        let below = y + h + 180.0 < vh;
        let card_x = (x + w / 2.0 - CARD / 2.0).clamp(12.0, (vw - CARD - 12.0).max(12.0));
        let back = go.clone();
        let next = go.clone();
        let card = surface(&t)
            .occlude()
            .w(px(CARD))
            .p(px(14.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(title_block(&t, Some(step.title), Some(step.body)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(11.0))
                            .text_color(t.fg_subtle)
                            .child(format!("{} of {count}", ix + 1)),
                    )
                    .when(ix > 0, |d| {
                        d.child(
                            Button::new(sub_id(&self.id, "back"))
                                .label("Back")
                                .size(Size::Sm)
                                .variant(ButtonVariant::Ghost)
                                .tone(Tone::Neutral)
                                .on_click(move |_, window, cx| back(-1, window, cx)),
                        )
                    })
                    .child(
                        Button::new(sub_id(&self.id, "next"))
                            .label(if ix + 1 == count { "Done" } else { "Next" })
                            .size(Size::Sm)
                            .on_click(move |_, window, cx| next(1, window, cx)),
                    ),
            );
        let card = div()
            .absolute()
            .left(px(card_x))
            .map(|d| {
                if below {
                    d.top(px(y + h + 12.0))
                } else {
                    d.bottom(px(vh - y + 12.0))
                }
            })
            .child(reveal(sub_id(&self.id, "card"), phase, (0.0, 10.0), card));
        let root = div().relative().size_full().child(shade).child(card);
        window_layer(MODAL, window, root)
    }
}

// ---------------------------------------------------------------------------------------------
// Lightbox
// ---------------------------------------------------------------------------------------------

type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// One picture (or any element) shown by the lightbox.
#[derive(Clone)]
pub struct LightboxItem {
    draw: Draw,
    caption: Option<SharedString>,
}

impl LightboxItem {
    pub fn new(draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        LightboxItem {
            draw: Rc::new(draw),
            caption: None,
        }
    }

    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }
}

/// A full-window viewer with previous and next.
#[derive(IntoElement)]
pub struct Lightbox {
    id: ElementId,
    open: bool,
    index: usize,
    items: Vec<LightboxItem>,
    on_change: Option<ValueHandler<usize>>,
    on_close: Option<Handler>,
}

impl Lightbox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Lightbox {
            id: id.into(),
            open: false,
            index: 0,
            items: Vec::new(),
            on_change: None,
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn items(mut self, items: Vec<LightboxItem>) -> Self {
        self.items = items;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Lightbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let close: Handler = self.on_close.unwrap_or_else(noop);
        let count = self.items.len();
        let ix = self.index.min(count.saturating_sub(1));
        let go: Rc<dyn Fn(usize, &mut Window, &mut App)> = {
            let on_change = self.on_change.clone();
            Rc::new(move |delta, window, cx| {
                if let Some(on_change) = &on_change
                    && count > 0
                {
                    on_change(&((ix + delta) % count), window, cx);
                }
            })
        };
        let keys: KeyHandler = {
            let (go, close) = (go.clone(), close.clone());
            Rc::new(move |key, window, cx| {
                match key {
                    "escape" => close(window, cx),
                    "right" => go(1, window, cx),
                    "left" => go(count.saturating_sub(1), window, cx),
                    _ => return false,
                }
                true
            })
        };
        let top = layer(sub_id(&self.id, "layer"), self.open, keys, window, cx);
        let phase = presence(sub_id(&self.id, "presence"), self.open, EXIT, window, cx);
        let (Some(phase), Some(item)) = (phase, self.items.get(ix).cloned()) else {
            return nothing();
        };
        let t = cx.theme().clone();
        let picture = (item.draw)(window, cx);
        let previous = go.clone();
        let next = go.clone();
        let arrow = |name: &'static str, icon: &'static str| {
            Button::new(sub_id(&self.id, name))
                .icon(icon)
                .size(Size::Lg)
                .pill()
                .variant(ButtonVariant::Secondary)
                .tone(Tone::Neutral)
        };
        let body = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(16.0))
                    .child(
                        arrow("previous", "chevron-left")
                            .on_click(move |_, window, cx| previous(count.saturating_sub(1), window, cx)),
                    )
                    .child(div().occlude().child(motion::enter(
                        sub_id(&self.id, format!("picture-{ix}")),
                        (0.0, 14.0),
                        motion::BASE,
                        picture,
                    )))
                    .child(arrow("next", "chevron-right").on_click(move |_, window, cx| next(1, window, cx))),
            )
            .child(
                surface(&t)
                    .occlude()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(12.0))
                    .py(px(6.0))
                    .child(
                        div()
                            .text_color(t.fg_subtle)
                            .child(format!("{} / {count}", ix + 1)),
                    )
                    .when_some(item.caption, |d, caption| d.child(caption))
                    .child(close_button(sub_id(&self.id, "x"), close.clone())),
            );
        let inside = stage()
            .child(reveal(sub_id(&self.id, "body"), phase, (0.0, 30.0), body))
            .into_any_element();
        modal(&self.id, phase, top, Some(close), inside, window, cx)
    }
}
