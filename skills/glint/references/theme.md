# `glint::theme`

## API

### Mode

```rust
Mode::{Light, Dark}
```

### Accent

```rust
Accent::{Violet, Blue, Cyan, Emerald, Amber, Rose}
```

### Tone

The meaning of a colour, for buttons, badges, alerts and the like.

```rust
Tone::{Neutral, Accent, Success, Warning, Danger, Info}
```

### Theme

```rust
pub fn new(mode: Mode, accent: Accent) -> Self
pub fn is_dark(&self) -> bool
pub fn tone(&self, tone: Tone) -> Hsla
pub fn soft(&self, tone: Tone) -> Hsla
pub fn series(&self, ix: usize) -> Hsla
pub fn shadow_sm(&self) -> Vec<BoxShadow>
pub fn shadow_md(&self) -> Vec<BoxShadow>
pub fn shadow_lg(&self) -> Vec<BoxShadow>
pub fn glow(&self, color: Hsla, strength: f32) -> Vec<BoxShadow>
pub fn focus_ring(&self) -> Vec<BoxShadow>
```
