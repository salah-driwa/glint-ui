use glint::components::workbench::{CodeEditor, Label};
use std::path::PathBuf;

use glint::{
    components::{button::Button, inputs::*},
    prelude::*,
    state::{keyed, update},
};

use crate::demo::{Demo, column, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo(
            "TextField",
            "Floating label, clear button, error shake",
            text_field,
        ),
        demo("Textarea", "Grows with the text and counts characters", textarea),
        demo("PasswordField", "Reveal button and strength bar", password),
        demo("SearchField", "Escape clears it", search),
        demo("NumberField", "Type, click or use the arrow keys", number),
        demo("PinInput", "One box per character, paste works", pin),
        demo("TagsInput", "Enter or comma adds, backspace removes", tags),
        demo("MaskedInput", "The pattern fills in the punctuation", masked),
        demo("InputGroup", "Text and buttons joined to a field", group),
        demo(
            "VanishingPlaceholderInput",
            "Placeholders take turns, sent text floats away",
            vanishing,
        ),
        demo("Field", "Label, required mark, hint and error", field),
        demo("Fieldset", "A titled box of related fields", fieldset),
        demo("Form", "Columns with actions underneath", form),
        demo("FileDropzone", "Drop or browse", dropzone),
        demo("FileList", "Progress per file", file_list),
        demo("SignaturePad", "Sign with the mouse", signature),
        demo("ColorPicker", "Square, hue bar, hex and presets", color_picker),
        demo("ColorSwatches", "Dots with a spring ring", swatches),
        demo("Label", "Names a control; required or optional", labels),
        demo("CodeEditor", "Line numbers, indent guides and search", code_editor),
        demo(
            "Field options",
            "Prefix and suffix, validation, number mask, readonly",
            field_options,
        ),
        demo("Controlled values", "The app sets the text, number and code", controlled),
        demo("Disabled and horizontal", "Greyed out controls, labels on the left", disabled),
        demo("ColorPicker popover", "Opacity bar behind a swatch button", color_popover),
        demo("CodeEditor options", "Readonly, no gutter, no wrap, change events", editor_options),
    ]
}

/// A fixed width, since fields fill what they are given.
fn narrow() -> gpui::Div {
    column().w(px(320.0))
}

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

fn password(_: &mut Window, _: &mut App) -> AnyElement {
    narrow()
        .child(PasswordField::new("pw").label("New password").strength_bar())
        .into_any_element()
}

fn search(_: &mut Window, _: &mut App) -> AnyElement {
    narrow()
        .child(SearchField::new("plain").shortcut("Ctrl K"))
        .child(SearchField::new("busy").placeholder("Searching...").loading(true))
        .into_any_element()
}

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

fn labels(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(Label::new("Email").required())
        .child(Label::new("Company").note("optional"))
        .child(Label::new("Password").icon("lock"))
        .child(Label::new("Disabled").disabled())
        .into_any_element()
}

fn code_editor(_: &mut Window, _: &mut App) -> AnyElement {
    CodeEditor::new("editor")
        .title("main.rs")
        .language("rust")
        .default_value("fn main() {\n    let parts = vec![\"wing\", \"rib\"];\n    for part in &parts {\n        println!(\"{part}\");\n    }\n}\n")
        .into_any_element()
}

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
