# Writing Glint code (read before adding components)

Nothing has been compiled yet. **Do not run cargo build, check, test or run.** `rustfmt <your files>` is allowed.
Verify every GPUI call in the registry source before using it:
`C:/Users/SKYMIL/.cargo/registry/src/*/gpui-0.3.0/src` (and `examples/`), `gpui-component-1.0.0`, `gpui-base-1.0.0`.
BoardLocal (`C:/Users/SKYMIL/Desktop/boardlocal/app/src`) compiles against these exact versions; copy its patterns.

## Start of a component file

```rust
use std::rc::Rc;
use glint::prelude::*;            // inside the crate: use crate::prelude::*;
```

## Shape of a component

```rust
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    on_change: Option<ValueHandler<bool>>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>) -> Self { .. }
    pub fn checked(mut self, checked: bool) -> Self { .. }
    pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();      // clone once, so `cx` stays free to borrow mutably
        ..
    }
}
```

## Core helpers (read their source, they are short)

- `crate::state::{keyed, update, sub_id}`: `keyed(id, window, cx, || init) -> Entity<S>`; `update(&state, cx, |s| ..)` notifies.
- `crate::motion`: `spring(SNAPPY|SMOOTH|BOUNCY|GENTLE, target)`, `once(ms)`, `linear(ms)`, `looping(ms)`,
  `enter(id, (dx, dy), ms, child)`, `lerp`, `mix`, `stagger`, easings.
- `crate::presence::presence(id, open, exit_duration, window, cx) -> Option<Phase>`; `phase.visibility(t)`, `phase.key()`.
- `crate::overlay`: `trigger_bounds`, `probe`, `floating(bounds, own_corner, trigger_corner, gap, content)`,
  `at_point`, `window_layer(MODAL|TOAST, window, content)`.
- `crate::icon::Icon::new("lucide-name").size(14.).color(c).rotate(turns).spin()`.
  Names must exist in `gpui-kit-assets-1.0.0/assets/icons/`.
- `crate::input::{text_state, masked_state, textarea_state, Input, Textarea}`.
- `cx.theme()`: see `theme.rs` for fields, `tone(Tone)`, `soft(Tone)`, `series(ix)`, `shadow_sm/md/lg()`, `glow`, `focus_ring`.

## GPUI facts

- `.id(..)` is required before `on_click`, `on_drag`, `on_hover`, `overflow_*_scroll`, `active`, `tooltip`.
- `ElementId` from `&'static str`, `SharedString`, `(&'static str, usize)`; build others with `sub_id`.
- Spring a property: `el.with_spring(id, motion::spring(SMOOTH, target), |el, v| el.left(px(v)))`.
  `with_spring` needs `use gpui::AnimationExt as _;`. A newly mounted spring starts AT its target;
  add `.from(0.0)` for an entrance. The result is not `Styled`: apply styles inside the closure or before.
- `with_animation(id, motion::once(200), |el, t| ..)`: replays only when the id changes.
- Click: `.on_click(move |event, window, cx| ..)`, `event.click_count()`. Hover: `.on_hover(|hovered: &bool, window, cx|)`.
- Mouse: `.on_mouse_down(MouseButton::Left, ..)`, `.on_mouse_move`, `.on_mouse_up_out`, `.on_mouse_down_out`.
  Event positions are window coordinates.
- Dragging a value (slider): make an empty view type implementing `gpui::Render`, then
  `.on_drag(Marker(id), |m, _, _, cx| cx.new(|_| m.clone()))` and
  `.on_drag_move::<Marker>(|e: &DragMoveEvent<Marker>, window, cx|)` with `e.event.position` and `e.bounds`;
  compare `e.drag(cx)` with your id so other instances ignore it.
- Keys: `.track_focus(&focus_handle).on_key_down(|e: &KeyDownEvent, window, cx|)`, `e.keystroke.key.as_str()`
  is "escape", "enter", "up", "down", "left", "right", "backspace". `window.focus(&handle, cx)`.
- Stop a click reaching a parent: `cx.stop_propagation()`.
- Custom drawing: `canvas(|bounds, window, cx| state, |bounds, state, window, cx| ..)`,
  `PathBuilder::fill()` / `PathBuilder::stroke(px(2.))`, `move_to`, `line_to`, `build()`,
  `window.paint_path(path, color)`, `window.paint_quad(gpui::fill(bounds, color))`.
- Gradient: `.bg(linear_gradient(90., linear_color_stop(a, 0.), linear_color_stop(b, 1.)))` (two stops only).
- Shadow: `.shadow(t.shadow_md())`. No transforms on divs, no blur filter, no rounded clipping of children.
- Timers: `window.spawn(cx, async move |cx| { cx.background_executor().timer(d).await; cx.update(|window, cx| ..).ok(); }).detach();`
  or for ongoing motion compute from an `Instant` and call `window.request_animation_frame()`.
- `.when(..)`, `.when_some(..)`, `.map(..)` need `gpui::prelude::*`.
- `cx.listener` only exists on `Context<V>`; `RenderOnce` code uses plain closures that capture entities.

## Gallery page

Your page file in `crates/gallery/src/pages/` defines `pub fn demos() -> Vec<Demo>`:

```rust
use glint::{components::controls::*, prelude::*, state::{keyed, update}};
use crate::demo::{Demo, demo, row, column, label};

pub fn demos() -> Vec<Demo> {
    vec![demo("Switch", "On and off with a spring knob", switch)]
}

fn switch(window: &mut Window, cx: &mut App) -> AnyElement {
    let on = keyed("on", window, cx, || false);
    let value = *on.read(cx);
    row()
        .child(Switch::new("s").checked(value).on_change(move |v, _, cx| update(&on, cx, |s| *s = *v)))
        .into_any_element()
}
```
Every component in your catalog section gets a demo.

## Already written: use it, do not remake it

`crate::components::button::{Button, ButtonVariant, Size}`:
`Button::new(id).label("Save").icon("check").variant(ButtonVariant::Outline).tone(Tone::Danger).size(Size::Sm)
.pill().loading(b).disabled(b).on_click(|event, window, cx| ..)`. Icon only when there is no label.
Use `Size` for your own sized components. Do not edit button.rs, or any core file: report what you need.

## Ownership

Write only your category files in `crates/glint/src/components/` (or `src/fx/`) and your gallery pages.
Do not depend on another category's components (only `button`), since they are being written at the same time.

## Motion and scrolling (added after the first build: use these)

The library now compiles. Check with `CARGO_TARGET_DIR='D:\glint-build' cargo check -p glint --message-format short`
(and `-p gallery`). Others edit other files at the same time: fix only errors in your own files.

- `crate::reveal`: `Motion { entrance, easing, duration_ms, delay_ms, stagger_ms }`, `Entrance`, `Easing`,
  `Appear::new(id).motion(m).index(i, n).child(el)`, `defaults(cx)`, `on_view(&id, window, cx) -> OnView`.
- A component with an entrance takes `.motion(Motion)` (default `reveal::defaults(cx)`) and starts when it
  scrolls into view:
  `let how = self.motion.unwrap_or_else(|| defaults(cx)); let view = on_view(&self.id, window, cx);`
  then a `.relative()` parent with `.child(view.probe())`, and
  `drawing.with_animation(view.key.clone(), how.animation(count), move |d, t| { let v = if view_shown { how.progress(t, ix, count) } else { 0.0 }; .. })`
  (copy `view.shown` out first). `Entrance::None` must show the finished state.
- `crate::scroll::{ScrollView, Scrollbar, ScrollbarStyle}`: use these for scrolling areas.
- `crate::reveal::bezier` and `Easing::apply` for curves.
