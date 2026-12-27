# Showcase website: plan (built: see the glint-site repository)

Goal: a site like the React and Tailwind component libraries, in its own repo (`glint-site`), where each
component shows how it looks and moves, with its code.

## How components appear

1. **Live (first choice).** Compile the gallery to WebAssembly with GPUI's web backend
   (`gpui_platform_web`). One wasm app; each component page embeds it and asks for a single demo
   (`?demo=Switch`). Same Rust code, same animations.
2. **Recorded (fallback).** Screenshots and short loops captured from the native gallery, for anything
   that does not run in the browser.

## Steps

1. **Spike:** build a page with a Button, a text field and one shader for `wasm32-unknown-unknown`.
   Check: does it compile, do fonts and icons load, does typing work, how big is the download,
   is the CPU shader engine usable (browsers have one thread here by default).
2. Decide live or recorded from the spike.
3. Gallery: add a single-demo mode (no sidebar) chosen by name.
4. Site: static, sidebar with the same groups as the gallery, search, one page per component with
   preview, code sample and options; light and dark.
5. Generate the page list from the gallery's demos so the two cannot drift apart.
6. Deploy to GitHub Pages: <https://salah-driwa.github.io/glint-site/>.

## Unknown until the spike

Whether `gpui-kit` text input builds for the web, the wasm size (likely several MB, so load once and reuse),
and how many live previews one page can hold.
