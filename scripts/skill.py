"""Regenerates skills/glint/references from the library source and the gallery examples.

Run from the repo root after changing a component: python scripts/skill.py
"""

import pathlib
import re
import shutil

root = pathlib.Path(__file__).resolve().parent.parent
source = root / "crates/glint/src"
pages = root / "crates/gallery/src/pages"
out = root / "skills/glint/references"
out.mkdir(parents=True, exist_ok=True)


def docs_before(text, start):
    """The `///` lines right above the item at `start`, skipping attributes."""
    lines = text[:start].rstrip().split("\n")
    found = []
    for line in reversed(lines):
        line = line.strip()
        if line.startswith("///"):
            found.append(line[3:].strip())
        elif not line.startswith("#["):
            break
    return " ".join(reversed(found))


def signatures(text, name):
    result = []
    for block in re.finditer(rf"^impl {name}(?:<[^>]*>)? \{{\n(.*?)^\}}", text, re.M | re.S):
        for found in re.finditer(r"^    pub fn [^{;]+", block.group(1), re.M):
            result.append(" ".join(found.group(0).split()))
    return result


def types(text):
    """Public structs with their constructors and builders, and public enums with their variants."""
    for found in re.finditer(r"^pub (struct|enum) (\w+)", text, re.M):
        kind, name = found.groups()
        lines = []
        if kind == "enum":
            body = re.search(r"\{\n(.*?)^\}", text[found.end() :], re.M | re.S)
            variants = re.findall(r"^    (\w+)", body.group(1), re.M) if body else []
            lines = [f"{name}::{{{', '.join(variants)}}}"]
        else:
            lines = signatures(text, name)
        if lines:
            yield name, docs_before(text, found.start()), lines


def examples(page):
    """Gallery functions by demo name, so every component has code that compiles."""
    path = pages / f"{page}.rs"
    if not path.exists():
        return []
    text = path.read_text(encoding="utf-8")
    result = []
    for demo, function in re.findall(r'demo\(\s*"([^"]+)",\s*"[^"]*",\s*(\w+),?\s*\)', text):
        body = re.search(rf"^(?:pub )?fn {function}\b.*?^\}}", text, re.M | re.S)
        if body:
            result.append((demo, body.group(0)))
    return result


files = sorted((source / "components").glob("*.rs"))
files = [f for f in files if f.stem != "mod"] + [source / f for f in ("reveal.rs", "scroll.rs", "theme.rs")]
index = ["# Every public type, by file", ""]
for path in files:
    name = path.stem
    module = f"glint::components::{name}" if path.parent.name == "components" else f"glint::{name}"
    text = path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
    api = [f"# `{module}`", "", "## API", ""]
    names = []
    for kind, doc, lines in types(text):
        names.append(kind)
        api += [f"### {kind}", ""] + ([doc, ""] if doc else []) + ["```rust", *lines, "```", ""]
    shown = examples(name)
    if shown:
        api += [
            "## Examples",
            "",
            "From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of",
            "Glint; `keyed` and `update` are in `glint::state`.",
            "",
        ]
        for demo, body in shown:
            api += [f"### {demo}", "", "```rust", body, "```", ""]
    (out / f"{name}.md").write_text("\n".join(api), encoding="utf-8", newline="\n")
    index.append(f"- [{name}.md]({name}.md) (`{module}`): {', '.join(names)}")

(out / "index.md").write_text("\n".join(index) + "\n", encoding="utf-8", newline="\n")
shutil.copy(root / "crates/gallery/examples/dashboard.rs", out.parent / "dashboard.rs")
print(f"{len(files)} reference files")
