use glint::components::workbench::Autocomplete;
use glint::{
    components::pickers::*,
    prelude::*,
    state::{keyed, update},
};

use crate::demo::{Demo, column, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("Select", "Slides open, arrows and enter work", select),
        demo("MultiSelect", "Choices become chips", multi_select),
        demo("Combobox", "Filters while you type (autocomplete)", combobox),
        demo("ListBox", "An open list, single or multiple", list_box),
        demo("Cascader", "One column per level", cascader),
        demo("TreeSelect", "A collapsible tree in a dropdown", tree_select),
        demo("Transfer", "Move items between two lists", transfer),
        demo("Mentions", "Type @ for names", mentions),
        demo("IconPicker", "Groups and search over every icon", icon_picker),
        demo("EmojiPicker", "Tabs with a gliding underline", emoji_picker),
        demo("Autocomplete", "Suggestions while you type", autocomplete),
    ]
}

fn select(window: &mut Window, cx: &mut App) -> AnyElement {
    let fruit = keyed("fruit", window, cx, || None::<usize>);
    let role = keyed("role", window, cx, || Some(1_usize));
    let (fruit_now, role_now) = (*fruit.read(cx), *role.read(cx));
    row()
        .items_start()
        .child(
            Select::new(
                "fruit",
                [
                    "Apple", "Banana", "Cherry", "Grape", "Mango", "Orange", "Peach", "Pear", "Plum",
                ],
            )
            .label("Fruit")
            .placeholder("Pick a fruit")
            .selected(fruit_now)
            .on_change(move |i, _, cx| {
                let i = *i;
                update(&fruit, cx, |s| *s = Some(i))
            }),
        )
        .child(
            Select::new(
                "role",
                [
                    SelectOption::new("Owner").icon("key").detail("all"),
                    SelectOption::new("Editor").icon("pencil").detail("write"),
                    SelectOption::new("Viewer").icon("eye").detail("read"),
                    SelectOption::new("Billing").icon("wallet").disabled(),
                ],
            )
            .label("Role")
            .selected(role_now)
            .on_change(move |i, _, cx| {
                let i = *i;
                update(&role, cx, |s| *s = Some(i))
            }),
        )
        .into_any_element()
}

fn multi_select(window: &mut Window, cx: &mut App) -> AnyElement {
    let chosen = keyed("chosen", window, cx, || vec![0_usize, 2]);
    let now = chosen.read(cx).clone();
    column()
        .child(
            MultiSelect::new(
                "langs",
                ["Rust", "TypeScript", "Python", "Go", "Swift", "Kotlin", "Zig"],
            )
            .selected(now)
            .on_change(move |v, _, cx| {
                let v = v.clone();
                update(&chosen, cx, |s| *s = v)
            }),
        )
        .into_any_element()
}

fn combobox(window: &mut Window, cx: &mut App) -> AnyElement {
    let typed = keyed("typed", window, cx, SharedString::default);
    let now = typed.read(cx).clone();
    column()
        .child(
            Combobox::new(
                "country",
                [
                    "Algeria",
                    "Argentina",
                    "Australia",
                    "Austria",
                    "Belgium",
                    "Brazil",
                    "Canada",
                    "Denmark",
                    "Egypt",
                    "France",
                    "Germany",
                    "India",
                    "Japan",
                    "Mexico",
                    "Morocco",
                    "Norway",
                    "Portugal",
                    "Spain",
                    "Tunisia",
                ],
            )
            .placeholder("Country")
            .on_input(move |v, _, cx| {
                let v = v.clone();
                update(&typed, cx, |s| *s = v)
            }),
        )
        .child(label(format!("Typed: {now}"), cx))
        .into_any_element()
}

fn list_box(window: &mut Window, cx: &mut App) -> AnyElement {
    let one = keyed("one", window, cx, || vec![0_usize]);
    let many = keyed("many", window, cx, || vec![1_usize, 2]);
    let (one_now, many_now) = (one.read(cx).clone(), many.read(cx).clone());
    let days = [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ];
    row()
        .items_start()
        .child(
            ListBox::new("single", days)
                .selected(one_now)
                .on_change(move |v, _, cx| {
                    let v = v.clone();
                    update(&one, cx, |s| *s = v)
                }),
        )
        .child(
            ListBox::new("multi", days)
                .multiple()
                .selected(many_now)
                .on_change(move |v, _, cx| {
                    let v = v.clone();
                    update(&many, cx, |s| *s = v)
                }),
        )
        .into_any_element()
}

fn cascader(window: &mut Window, cx: &mut App) -> AnyElement {
    let path = keyed("path", window, cx, Vec::<usize>::new);
    let now = path.read(cx).clone();
    let nodes = vec![
        CascadeNode::new("Europe")
            .child(CascadeNode::new("France").leaves(["Paris", "Lyon", "Nice"]))
            .child(CascadeNode::new("Spain").leaves(["Madrid", "Seville"])),
        CascadeNode::new("Africa")
            .child(CascadeNode::new("Tunisia").leaves(["Tunis", "Sfax", "Sousse"]))
            .child(CascadeNode::new("Egypt").leaves(["Cairo", "Luxor"])),
        CascadeNode::new("Antarctica"),
    ];
    column()
        .child(
            Cascader::new("place", nodes)
                .placeholder("Pick a city")
                .selected(now)
                .on_change(move |v, _, cx| {
                    let v = v.clone();
                    update(&path, cx, |s| *s = v)
                }),
        )
        .into_any_element()
}

fn tree_select(window: &mut Window, cx: &mut App) -> AnyElement {
    let chosen = keyed("node", window, cx, || None::<SharedString>);
    let now = chosen.read(cx).clone();
    let items = vec![
        TreeItem::new("src", "src")
            .icon("folder")
            .child(
                TreeItem::new("ui", "components")
                    .icon("folder")
                    .child(TreeItem::new("button", "button.rs").icon("file"))
                    .child(TreeItem::new("inputs", "inputs.rs").icon("file")),
            )
            .child(TreeItem::new("lib", "lib.rs").icon("file")),
        TreeItem::new("docs", "docs")
            .icon("folder")
            .child(TreeItem::new("catalog", "CATALOG.md").icon("file-text")),
        TreeItem::new("cargo", "Cargo.toml").icon("file"),
    ];
    column()
        .child(
            TreeSelect::new("files", items)
                .default_expanded(["src"])
                .placeholder("Pick a file")
                .selected(now)
                .on_change(move |v, _, cx| {
                    let v = v.clone();
                    update(&chosen, cx, |s| *s = Some(v))
                }),
        )
        .into_any_element()
}

fn transfer(window: &mut Window, cx: &mut App) -> AnyElement {
    let target = keyed("target", window, cx, || vec![3_usize]);
    let now = target.read(cx).clone();
    column()
        .child(label("Click to mark, double click to move", cx))
        .child(
            Transfer::new(
                "perms",
                [
                    "Read", "Write", "Comment", "Share", "Export", "Delete", "Invite", "Billing",
                ],
            )
            .target(now)
            .on_change(move |v, _, cx| {
                let v = v.clone();
                update(&target, cx, |s| *s = v)
            }),
        )
        .into_any_element()
}

fn mentions(_: &mut Window, _: &mut App) -> AnyElement {
    column()
        .child(Mentions::new(
            "who",
            ["ada", "grace", "linus", "margaret", "alan", "barbara"],
        ))
        .into_any_element()
}

fn icon_picker(window: &mut Window, cx: &mut App) -> AnyElement {
    let chosen = keyed("icon", window, cx, || Some(SharedString::from("rocket")));
    let now = chosen.read(cx).clone();
    let name = now.clone().unwrap_or_default();
    row()
        .child(IconPicker::new("pick").selected(now).on_change(move |v, _, cx| {
            let v = v.clone();
            update(&chosen, cx, |s| *s = Some(v))
        }))
        .child(label(name, cx))
        .into_any_element()
}

fn emoji_picker(window: &mut Window, cx: &mut App) -> AnyElement {
    let chosen = keyed("emoji", window, cx, || None::<SharedString>);
    let now = chosen.read(cx).clone();
    row()
        .child(EmojiPicker::new("pick").selected(now).on_change(move |v, _, cx| {
            let v = v.clone();
            update(&chosen, cx, |s| *s = Some(v))
        }))
        .child(label("Choose a reaction", cx))
        .into_any_element()
}

fn autocomplete(window: &mut Window, cx: &mut App) -> AnyElement {
    let typed = keyed("typed", window, cx, SharedString::default);
    let value = typed.read(cx).clone();
    column()
        .h(px(260.0))
        .child(
            Autocomplete::new("fruit")
                .placeholder("Type a fruit")
                .options(["Apple", "Apricot", "Banana", "Blackberry", "Cherry", "Grape", "Mango", "Orange", "Peach", "Pear", "Pineapple"])
                .on_change(move |v, _, cx| {
                    let v = v.clone();
                    update(&typed, cx, |s| *s = v)
                }),
        )
        .child(label(format!("Value: {value}"), cx))
        .into_any_element()
}
