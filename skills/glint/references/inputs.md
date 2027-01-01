# `glint::components::inputs`

## API

### TextField

A single line field. The label floats up when the field is focused or filled.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(mut self, value: impl Into<SharedString>) -> Self
pub fn readonly(mut self, readonly: bool) -> Self
pub fn validate(mut self, f: impl Fn(&str, &mut App) -> bool + 'static) -> Self
pub fn number_mask(mut self, separator: char, fraction: usize) -> Self
pub fn prefix(mut self, prefix: impl IntoElement) -> Self
pub fn suffix(mut self, suffix: impl IntoElement) -> Self
pub fn on_paste( mut self, f: impl Fn(&gpui::ClipboardItem, &mut Window, &mut App) -> bool + 'static, ) -> Self
pub fn on_unmasked_change( mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self
pub fn default_value(mut self, value: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn hint(mut self, hint: impl Into<SharedString>) -> Self
pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self
pub fn clearable(mut self) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
pub fn on_submit(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### MaskedInput

A field that only accepts text shaped like its pattern: `9` digit, `A` letter, `#` either, `*` anything; other characters are inserted for you.

```rust
pub fn new(id: impl Into<ElementId>, pattern: impl Into<SharedString>) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn icon(mut self, icon: impl Into<SharedString>) -> Self
pub fn hint(mut self, hint: impl Into<SharedString>) -> Self
pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### TextareaField

A growing multi line field with an optional character counter.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self
pub fn value(mut self, value: impl Into<SharedString>) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn readonly(mut self, readonly: bool) -> Self
pub fn rows(mut self, min: usize, max: usize) -> Self
pub fn max_chars(mut self, max: usize) -> Self
pub fn hint(mut self, hint: impl Into<SharedString>) -> Self
pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self
pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### PasswordField

A hidden text field with a reveal button and an optional strength bar.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn strength_bar(mut self) -> Self
pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self
pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### SearchField

A pill shaped search box. Escape clears it.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self
pub fn loading(mut self, loading: bool) -> Self
pub fn clear_when(mut self, token: u64) -> Self
pub fn focus_when(mut self, token: u64) -> Self
pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self
pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
pub fn on_submit(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### NumberField

A number you can type, or step with the buttons and the arrow keys.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self
pub fn default_value(mut self, value: f64) -> Self
pub fn value(mut self, value: f64) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn readonly(mut self, readonly: bool) -> Self
pub fn separator(mut self, separator: char) -> Self
pub fn min(mut self, min: f64) -> Self
pub fn max(mut self, max: f64) -> Self
pub fn step(mut self, step: f64) -> Self
pub fn precision(mut self, precision: usize) -> Self
pub fn on_change(mut self, f: impl Fn(&f64, &mut Window, &mut App) + 'static) -> Self
```

### PinInput

Boxes for a one time code. Type or paste; backspace removes.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn length(mut self, length: usize) -> Self
pub fn masked(mut self) -> Self
pub fn alphanumeric(mut self) -> Self
pub fn error(mut self, error: bool) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn default_value(mut self, value: impl Into<SharedString>) -> Self
pub fn value(mut self, value: impl Into<SharedString>) -> Self
pub fn group(mut self, size: usize) -> Self
pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
pub fn on_complete(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### TagsInput

Type and press enter or comma to make a chip; backspace on empty removes one.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(mut self, label: impl Into<SharedString>) -> Self
pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self
pub fn default_tags<S: Into<SharedString>>(mut self, tags: impl IntoIterator<Item = S>) -> Self
pub fn max(mut self, max: usize) -> Self
pub fn on_change(mut self, f: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static) -> Self
```

### InputGroup

A field with text or a button joined to its sides.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn default_value(mut self, value: impl Into<SharedString>) -> Self
pub fn value(mut self, value: impl Into<SharedString>) -> Self
pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self
pub fn leading(mut self, text: impl Into<SharedString>) -> Self
pub fn trailing(mut self, text: impl Into<SharedString>) -> Self
pub fn action( mut self, label: impl Into<SharedString>, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```

### VanishingPlaceholderInput

A prompt box whose placeholders take turns; sent text floats away.

```rust
pub fn new<S: Into<SharedString>>( id: impl Into<ElementId>, placeholders: impl IntoIterator<Item = S>, ) -> Self
pub fn on_submit(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self
```

### Field

Label, required mark, hint and error around any control.

```rust
pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self
pub fn horizontal(mut self) -> Self
pub fn label_width(mut self, width: f32) -> Self
pub fn required(mut self) -> Self
pub fn hint(mut self, hint: impl Into<SharedString>) -> Self
pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self
```

### Fieldset

A titled box around related fields.

```rust
pub fn new(legend: impl Into<SharedString>) -> Self
pub fn description(mut self, description: impl Into<SharedString>) -> Self
```

### Form

Stacks fields in one or more columns, with the actions at the bottom right.

```rust
pub fn new() -> Self
pub fn columns(mut self, columns: usize) -> Self
pub fn action(mut self, action: impl IntoElement) -> Self
pub fn horizontal(mut self, label_width: f32) -> Self
pub fn field(mut self, field: Field) -> Self
```

### FileDropzone

Drop files on it, or click to choose them.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn title(mut self, title: impl Into<SharedString>) -> Self
pub fn accept<S: Into<SharedString>>(mut self, extensions: impl IntoIterator<Item = S>) -> Self
pub fn single(mut self) -> Self
pub fn on_files(mut self, f: impl Fn(&Vec<PathBuf>, &mut Window, &mut App) + 'static) -> Self
```

### FileItem

One row of a [`FileList`].

```rust
pub fn new(name: impl Into<SharedString>, size: u64) -> Self
pub fn progress(mut self, progress: f32) -> Self
pub fn failed(mut self) -> Self
```

### FileList

Chosen or uploading files with a progress bar each.

```rust
pub fn new(id: impl Into<ElementId>, items: Vec<FileItem>) -> Self
pub fn on_remove(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
```

### SignaturePad

Sign with the mouse. Undo removes the last stroke.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn height(mut self, height: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&Strokes, &mut Window, &mut App) + 'static) -> Self
```

### ColorPicker

A saturation square, a hue bar, an optional opacity bar, a hex field and presets.

```rust
pub fn new(id: impl Into<ElementId>) -> Self
pub fn default_color(mut self, color: Hsla) -> Self
pub fn value(mut self, color: Hsla) -> Self
pub fn alpha(mut self) -> Self
pub fn popover(mut self) -> Self
pub fn disabled(mut self, disabled: bool) -> Self
pub fn presets(mut self, presets: impl IntoIterator<Item = Hsla>) -> Self
pub fn on_change(mut self, f: impl Fn(&Hsla, &mut Window, &mut App) + 'static) -> Self
```

### ColorSwatches

A row of colour dots; the chosen one gets a ring.

```rust
pub fn new(id: impl Into<ElementId>, colors: impl IntoIterator<Item = Hsla>) -> Self
pub fn selected(mut self, selected: Option<usize>) -> Self
pub fn size(mut self, size: f32) -> Self
pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self
pub fn on_change_color(mut self, f: impl Fn(&Hsla, &mut Window, &mut App) + 'static) -> Self
```

## Examples

From the gallery. `column`, `row`, `choice` and the like are gallery helpers, not part of
Glint; `keyed` and `update` are in `glint::state`.

### TextField

```rust
fn text_field(window: &mut Window, cx: &mut App) -> AnyElement {
    let failed = keyed("failed", window, cx, || false);
    let is_failed = *failed.read(cx);
    narrow()
        .child(TextField::new("name").label("Full name").icon("user").clearable())
        .child(
            TextField::new("email")
                .label("Email")
                .default_value("ada@example")
                .hint("We never share it")
                .error(is_failed.then_some("That address has no domain ending")),
        )
        .child(TextField::new("plain").placeholder("No label, just a placeholder"))
        .child(TextField::new("off").label("Disabled").disabled(true))
        .child(
            Button::new("fail")
                .label(if is_failed { "Clear error" } else { "Show error" })
                .on_click(move |_, _, cx| update(&failed, cx, |f| *f = !*f)),
        )
        .into_any_element()
}
```

### Textarea

```rust
fn textarea(_: &mut Window, _: &mut App) -> AnyElement {
    narrow()
        .child(
            TextareaField::new("bio")
                .label("About you")
                .placeholder("A few lines...")
                .max_chars(120),
        )
        .into_any_element()
}
```

### PasswordField

```rust
fn password(_: &mut Window, _: &mut App) -> AnyElement {
    narrow()
        .child(PasswordField::new("pw").label("New password").strength_bar())
        .into_any_element()
}
```

### SearchField

```rust
fn search(_: &mut Window, _: &mut App) -> AnyElement {
    narrow()
        .child(SearchField::new("plain").shortcut("Ctrl K"))
        .child(SearchField::new("busy").placeholder("Searching...").loading(true))
        .into_any_element()
}
```

### NumberField

```rust
fn number(window: &mut Window, cx: &mut App) -> AnyElement {
    let total = keyed("qty", window, cx, || 2.0_f64);
    let shown = *total.read(cx);
    narrow()
        .child(
            NumberField::new("qty")
                .label("Quantity")
                .default_value(2.0)
                .min(0.0)
                .max(20.0)
                .on_change(move |v, _, cx| update(&total, cx, |s| *s = *v)),
        )
        .child(label(format!("Value: {shown}"), cx))
        .child(
            NumberField::new("weight")
                .label("Weight")
                .suffix("kg")
                .default_value(1.5)
                .step(0.25)
                .precision(2),
        )
        .into_any_element()
}
```

### PinInput

```rust
fn pin(window: &mut Window, cx: &mut App) -> AnyElement {
    let code = keyed("code", window, cx, SharedString::default);
    let value = code.read(cx).clone();
    let wrong = value.len() == 4 && value != "1234";
    column()
        .child(label("The code is 1234", cx))
        .child(
            PinInput::new("check")
                .length(4)
                .error(wrong)
                .on_change(move |v, _, cx| update(&code, cx, |s| *s = v.clone())),
        )
        .child(label("Masked, six characters", cx))
        .child(PinInput::new("secret").masked().alphanumeric())
        .into_any_element()
}
```

### TagsInput

```rust
fn tags(_: &mut Window, _: &mut App) -> AnyElement {
    narrow()
        .child(
            TagsInput::new("tags")
                .label("Topics")
                .default_tags(["rust", "gpui"])
                .max(6),
        )
        .into_any_element()
}
```

### MaskedInput

```rust
fn masked(_: &mut Window, _: &mut App) -> AnyElement {
    narrow()
        .child(
            MaskedInput::new("phone", "(999) 999-9999")
                .label("Phone")
                .icon("phone"),
        )
        .child(MaskedInput::new("card", "9999 9999 9999 9999").label("Card number"))
        .child(MaskedInput::new("plate", "AA-999-AA").label("Plate"))
        .into_any_element()
}
```

### InputGroup

```rust
fn group(window: &mut Window, cx: &mut App) -> AnyElement {
    let went = keyed("went", window, cx, SharedString::default);
    let value = went.read(cx).clone();
    narrow()
        .child(
            InputGroup::new("site")
                .placeholder("example")
                .leading("https://")
                .trailing(".com"),
        )
        .child(
            InputGroup::new("join")
                .placeholder("Invite by email")
                .action("Send", move |v, _, cx| update(&went, cx, |s| *s = v.clone())),
        )
        .child(label(format!("Sent: {value}"), cx))
        .into_any_element()
}
```

### VanishingPlaceholderInput

```rust
fn vanishing(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .w(px(420.0))
        .child(VanishingPlaceholderInput::new(
            "ask",
            [
                "Ask me anything",
                "How do springs work?",
                "Draft a release note",
                "Explain this error",
            ],
        ))
        .into_any_element()
}
```

### Field

```rust
fn field(_: &mut Window, _: &mut App) -> AnyElement {
    narrow()
        .child(
            Field::new("user", "Username")
                .required()
                .hint("Letters and numbers")
                .child(TextField::new("user-in").placeholder("ada")),
        )
        .child(
            Field::new("code", "Invite code")
                .error(Some("This code has expired"))
                .child(TextField::new("code-in").placeholder("XXXX")),
        )
        .into_any_element()
}
```

### Fieldset

```rust
fn fieldset(_: &mut Window, _: &mut App) -> AnyElement {
    narrow()
        .child(
            Fieldset::new("Shipping address")
                .description("Where the parcel goes")
                .child(TextField::new("street").label("Street"))
                .child(TextField::new("city").label("City")),
        )
        .into_any_element()
}
```

### Form

```rust
fn form(window: &mut Window, cx: &mut App) -> AnyElement {
    let saved = keyed("saved", window, cx, || false);
    let is_saved = *saved.read(cx);
    let reset = saved.clone();
    column()
        .w(px(480.0))
        .child(
            Form::new()
                .columns(2)
                .child(TextField::new("first").label("First name"))
                .child(TextField::new("last").label("Last name"))
                .child(TextField::new("mail").label("Email"))
                .action(
                    Button::new("reset")
                        .label("Reset")
                        .on_click(move |_, _, cx| update(&reset, cx, |s| *s = false)),
                )
                .action(
                    Button::new("save")
                        .label("Save")
                        .on_click(move |_, _, cx| update(&saved, cx, |s| *s = true)),
                ),
        )
        .when(is_saved, |d| d.child(label("Saved", cx)))
        .into_any_element()
}
```

### FileDropzone

```rust
fn dropzone(window: &mut Window, cx: &mut App) -> AnyElement {
    let dropped = keyed("dropped", window, cx, Vec::<PathBuf>::new);
    let items: Vec<FileItem> = dropped
        .read(cx)
        .iter()
        .map(|path| {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            FileItem::new(name.to_string(), size)
        })
        .collect();
    let remove = dropped.clone();
    column()
        .w(px(420.0))
        .child(
            FileDropzone::new("any").on_files(move |paths, _, cx| {
                update(&dropped, cx, |list| list.extend(paths.iter().cloned()))
            }),
        )
        .child(FileList::new("chosen", items).on_remove(move |i, _, cx| {
            let i = *i;
            update(&remove, cx, |list| {
                if i < list.len() {
                    list.remove(i);
                }
            })
        }))
        .child(
            FileDropzone::new("images")
                .title("One picture")
                .accept(["png", "jpg"])
                .single(),
        )
        .into_any_element()
}
```

### FileList

```rust
fn file_list(window: &mut Window, cx: &mut App) -> AnyElement {
    let progress = keyed("progress", window, cx, || 0.3_f32);
    let value = *progress.read(cx);
    column()
        .w(px(420.0))
        .child(FileList::new(
            "list",
            vec![
                FileItem::new("report.pdf", 482_000),
                FileItem::new("holiday.mp4", 38_000_000).progress(value),
                FileItem::new("broken.zip", 1_200).failed(),
            ],
        ))
        .child(
            Button::new("more")
                .label("Advance upload")
                .on_click(move |_, _, cx| {
                    update(&progress, cx, |p| {
                        *p = if *p >= 1.0 { 0.0 } else { (*p + 0.25).min(1.0) }
                    })
                }),
        )
        .into_any_element()
}
```

### SignaturePad

```rust
fn signature(window: &mut Window, cx: &mut App) -> AnyElement {
    let count = keyed("strokes", window, cx, || 0_usize);
    let strokes = *count.read(cx);
    column()
        .w(px(420.0))
        .child(SignaturePad::new("sign").on_change(move |s, _, cx| {
            let n = s.len();
            update(&count, cx, |c| *c = n)
        }))
        .child(label(format!("{strokes} strokes"), cx))
        .into_any_element()
}
```

### ColorPicker

```rust
fn color_picker(window: &mut Window, cx: &mut App) -> AnyElement {
    let start = cx.theme().accent;
    let color = keyed("color", window, cx, move || start);
    let value = *color.read(cx);
    let presets: Vec<Hsla> = (0..8).map(|i| cx.theme().series(i)).collect();
    row()
        .items_start()
        .gap_6()
        .child(
            ColorPicker::new("pick")
                .presets(presets)
                .on_change(move |c, _, cx| update(&color, cx, |s| *s = *c)),
        )
        .child(
            column()
                .child(div().size(px(96.0)).rounded(px(14.0)).bg(value))
                .child(label(to_hex(value), cx)),
        )
        .into_any_element()
}
```

### ColorSwatches

```rust
fn swatches(window: &mut Window, cx: &mut App) -> AnyElement {
    let chosen = keyed("chosen", window, cx, || 0_usize);
    let selected = *chosen.read(cx);
    let colors: Vec<Hsla> = (0..8).map(|i| cx.theme().series(i)).collect();
    row()
        .child(
            ColorSwatches::new("dots", colors)
                .selected(Some(selected))
                .on_change(move |i, _, cx| {
                    let i = *i;
                    update(&chosen, cx, |s| *s = i)
                }),
        )
        .into_any_element()
}
```

### Label

```rust
fn labels(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(Label::new("Email").required())
        .child(Label::new("Company").note("optional"))
        .child(Label::new("Password").icon("lock"))
        .child(Label::new("Disabled").disabled())
        .into_any_element()
}
```

### CodeEditor

```rust
fn code_editor(_: &mut Window, _: &mut App) -> AnyElement {
    CodeEditor::new("editor")
        .title("main.rs")
        .language("rust")
        .default_value("fn main() {\n    let parts = vec![\"wing\", \"rib\"];\n    for part in &parts {\n        println!(\"{part}\");\n    }\n}\n")
        .into_any_element()
}
```

### Field options

```rust
fn field_options(window: &mut Window, cx: &mut App) -> AnyElement {
    let raw = keyed("opt-raw", window, cx, SharedString::default);
    let now = raw.read(cx).clone();
    let muted = cx.theme().fg_subtle;
    narrow()
        .child(
            TextField::new("opt-site")
                .label("Website")
                .prefix(div().text_color(muted).child("https://"))
                .suffix(div().text_color(muted).child(".com")),
        )
        .child(
            TextField::new("opt-letters")
                .label("Letters only")
                .validate(|text, _| text.chars().all(char::is_alphabetic)),
        )
        .child(
            TextField::new("opt-price")
                .label("Price")
                .number_mask(',', 2)
                .default_value("1234567.5")
                .on_unmasked_change(move |v, _, cx| update(&raw, cx, |s| *s = v.clone())),
        )
        .child(label(format!("Without separators: {now}"), cx))
        .child(TextField::new("opt-key").label("Readonly").default_value("sk-1234").readonly(true))
        .child(
            NumberField::new("opt-big")
                .label("Grouped number")
                .separator(',')
                .step(500.0)
                .default_value(12_000.0),
        )
        .into_any_element()
}
```

### Controlled values

```rust
fn controlled(window: &mut Window, cx: &mut App) -> AnyElement {
    let preset = keyed("opt-preset", window, cx, || 0_usize);
    let at = *preset.read(cx);
    let (name, amount, code) = [("Ada", 1.0, "1234"), ("Grace", 7.0, "9876")][at];
    narrow()
        .child(TextField::new("opt-name").label("Name").value(name))
        .child(TextareaField::new("opt-note").label("Note").value(format!("Hello, {name}.")))
        .child(NumberField::new("opt-amount").label("Amount").value(amount))
        .child(PinInput::new("opt-code").length(4).group(2).value(code))
        .child(Button::new("opt-other").label("Load the other record").on_click(
            move |_, _, cx| update(&preset, cx, |s| *s = 1 - *s),
        ))
        .into_any_element()
}
```

### Disabled and horizontal

```rust
fn disabled(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .w(px(420.0))
        .child(NumberField::new("opt-n").label("Number").disabled(true))
        .child(PinInput::new("opt-p").length(4).default_value("12").disabled(true))
        .child(InputGroup::new("opt-g").leading("https://").action("Go", |_, _, _| {}).disabled(true))
        .child(
            Form::new()
                .horizontal(110.0)
                .field(Field::new("host", "Host").required().child(TextField::new("opt-h")))
                .field(
                    Field::new("port", "Port")
                        .hint("Usually 22")
                        .child(TextField::new("opt-o").default_value("22")),
                ),
        )
        .into_any_element()
}
```

### ColorPicker popover

```rust
fn color_popover(window: &mut Window, cx: &mut App) -> AnyElement {
    let start = cx.theme().accent.opacity(0.7);
    let color = keyed("opt-color", window, cx, move || start);
    let value = *color.read(cx);
    column()
        .h(px(380.0))
        .child(
            ColorPicker::new("opt-pop")
                .popover()
                .alpha()
                .value(value)
                .on_change(move |c, _, cx| update(&color, cx, |s| *s = *c)),
        )
        .child(label(to_hex_alpha(value), cx))
        .into_any_element()
}
```

### CodeEditor options

```rust
fn editor_options(window: &mut Window, cx: &mut App) -> AnyElement {
    let length = keyed("opt-length", window, cx, || None::<usize>);
    let typed = *length.read(cx);
    column()
        .child(
            CodeEditor::new("opt-readonly")
                .title("readonly, no line numbers")
                .language("rust")
                .default_value("let answer = 42; // select and copy, but no edits\n")
                .readonly(true)
                .line_numbers(false)
                .height(70.0),
        )
        .child(
            CodeEditor::new("opt-watched")
                .title("on_change, no soft wrap")
                .soft_wrap(false)
                .height(90.0)
                .on_change(move |v, _, cx| {
                    let n = v.len();
                    update(&length, cx, |s| *s = Some(n))
                }),
        )
        .child(label(
            typed.map_or("Type above".into(), |n| format!("{n} bytes")),
            cx,
        ))
        .into_any_element()
}
```
