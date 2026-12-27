# Glint

Animated components for [GPUI](https://github.com/zed-industries/gpui), with a native gallery to browse them.

**Status: builds and runs on Windows.** All 230 catalog entries have code; interactions are not yet reviewed one by one.

- `docs/CATALOG.md`: every component by category, and what is left out.
- `docs/status.html`: what is written, at a glance.
- `docs/PLAN.md`: decisions and phases.

Run the gallery (Rust 1.100+):

```
cargo run -p gallery
# open on one page:  $env:GLINT_PAGE=3; cargo run -p gallery
```

## Website and agent skill

- [The website](https://salah-driwa.github.io/glint-site/) ([source](https://github.com/salah-driwa/glint-site)): every component live in the browser, with its code.
- [skills/glint](skills/glint/SKILL.md): teaches a coding agent to build with Glint. Regenerate its
  reference with `python scripts/skill.py` after changing a component.

## Tests

`cargo test` runs the unit tests, the click and drag tests of the controls
(`crates/glint/tests/events.rs`), and a sweep that opens every gallery demo in a headless window and
pokes it (`crates/gallery/src/sweep.rs`, a few minutes; `SWEEP_ONLY=Card` for one demo). A sweep that
stops at one demo means something there repaints for ever.
