# `glint::reveal`

## API

### Entrance

How something arrives.

```rust
Entrance::{None, Fade, Rise, Drop, SlideLeft, SlideRight, Wipe, Grow}
```

### Easing

```rust
Easing::{Smooth, Expo, InOut, Back, Elastic, Linear}
```

### Motion

```rust
pub fn new(entrance: Entrance) -> Self
pub fn entrance(mut self, entrance: Entrance) -> Self
pub fn easing(mut self, easing: Easing) -> Self
pub fn duration(mut self, ms: u64) -> Self
pub fn delay(mut self, ms: u64) -> Self
pub fn stagger(mut self, ms: u64) -> Self
pub fn animation(&self, count: usize) -> Animation
pub fn progress(&self, t: f32, ix: usize, count: usize) -> f32
pub fn style<E: Styled>(&self, el: E, v: f32) -> E
```

### OnView

Whether a component has been on screen, and the id its entrance should use.

```rust
pub fn replayed(mut self, replay: &Option<gpui::SharedString>) -> Self
pub fn probe(&self) -> impl IntoElement + use<>
```

### Appear

`Appear::new("stats").child(card)`, or with `.motion(..)` to choose the entrance. `.index(2, 4)` staggers it as the third of four.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn motion(mut self, motion: Motion) -> Self
pub fn index(mut self, index: usize, count: usize) -> Self
```
