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
