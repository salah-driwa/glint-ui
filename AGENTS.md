# Working on Glint

Read this first. It is for changing the library itself; to *use* Glint in an app, read
`skills/glint/SKILL.md`.

## Where things are

- `crates/glint/src/components/`: the components, one module per category; shared core beside it, backgrounds in `fx/`.
- `crates/gallery/src/pages/`: the demos. `crates/glint/tests/`: behaviour tests.
- `skills/glint/`: the skill shipped to users. `docs/CATALOG.md`: what exists. `docs/API-NOTES.md`: how a component is written.
- `docs/PLAN.md`, `docs/WEBSITE.md`, `docs/status.html`: early plans, not current state.

To find a component: `skills/glint/references/index.md` lists every type and its file.

The website is a separate repository, `salah-driwa/glint-site`, checked out beside this one.

## Commands

```
cargo run -p gallery                      # native gallery
cargo test -p glint                       # library tests, about a minute once built
cargo test -p gallery                     # the sweep, several minutes; SWEEP_ONLY=Card for one demo
python scripts/skill.py                   # regenerate the skill reference
```

A first build compiles GPUI and takes several minutes and tens of gigabytes across native and web.

## Adding or changing a component

1. Code in the matching module, with `///` docs on public items (the skill reference is built from them).
2. A demo in the matching gallery page: `demo("Name", "summary", function)`. Keep that exact shape:
   the website reads it to show the code.
3. A test in `crates/glint/tests/` for anything that reacts to input.
4. Update `docs/CATALOG.md`, run `python scripts/skill.py`, and add to `SKILL.md` if an agent
   choosing components should know about it.
5. Rebuild and publish the website (see glint-site's `AGENTS.md`).

## Traps

- **The browser has no clock or threads.** Use `web_time::Instant` and `web_time::SystemTime`; the
  `std` ones panic and take the whole web app down, so every later demo is blank. Native tests pass
  anyway, so `tests/web_safe.rs` checks the source.
- **Versions are pinned** (`gpui =0.3.0`, `gpui-kit =1.0.0`). GPUI changes its API between releases.
  Verify calls against the sources in the cargo registry.
- **The kit's code editor repaints for ever in a headless window** and can use gigabytes. The sweep
  skips `CodeEditor`; keep it skipped and do not type into it in tests. Give test runs a time limit.
- **Docking:** wrap panels with `panel_handle`, and build the area with `DockSkin::dock_area`.
- **Backgrounds** adapt their resolution to the time a frame takes to paint (`fx/mod.rs`).
- **Code taken from `gpui-component`** (Apache-2.0) keeps a comment saying so.
