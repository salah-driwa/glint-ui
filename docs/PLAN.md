# Glint: plan

A GPUI component library with the motion and finish of the good React libraries, plus a native gallery to browse it.

## Decisions

| Topic | Choice | Why |
|---|---|---|
| Framework | `gpui =0.3.0`, `gpui_platform =0.3.0` | Same pinned versions BoardLocal compiles with |
| Text editing | `gpui-kit =1.0.0` input state, inside Glint's own frame | IME, selection, clipboard and undo are not worth rewriting |
| Icons | Lucide, from `gpui-kit` assets | 1800+ icons already bundled |
| Everything else | Glint's own components on raw GPUI | One look, one motion system |
| Shaders | Per-pixel Rust functions rendered to an image (`fx`) | GPUI 0.3.0 has no custom shader API |
| Preview | Native gallery app, grouped sidebar, search, theme and accent switch | No webview |

## Layout

```
crates/glint/            the library
  theme.rs motion.rs presence.rs overlay.rs icon.rs state.rs input.rs
  components/            one folder or file per category
crates/gallery/          preview app: one page file per category
docs/                    PLAN.md, CATALOG.md, API-NOTES.md
```

## Component rules

- `#[derive(IntoElement)]` + `RenderOnce`, built with `Thing::new(id).option(..)`.
- Controlled values: `.checked(v).on_change(|v, window, cx|)`. Internal state (hover, open) via `window.use_keyed_state`.
- Colours, radius and shadows come from the theme only. No hex in components.
- Value changes move with springs; entrances and exits use `presence`.

## Phases

1. Core: theme, motion, presence, overlay, icon, input wrapper.
2. Components by category (see CATALOG.md) with a gallery demo for each.
3. Source review against the GPUI registry source, `cargo fmt` only. No compiling.
4. Private GitHub repo, commit, push.
5. After the owner allows it: `cargo check`, fix errors, run the gallery, fix looks and motion.

## What GPUI 0.3.0 cannot do

These shape the catalog: no scale/rotate on ordinary elements (SVG only), no per-element backdrop blur,
no CSS filters or clip-path, rectangular content clipping only, two-stop linear gradients,
no custom shaders. Effects that need these are faked in `fx` or left out (listed in CATALOG.md).
