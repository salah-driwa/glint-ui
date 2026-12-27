use glint::{components::button::*, components::data::*, prelude::*, state::keyed, state::update};

use crate::demo::{Demo, column, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("Table", "Sort, select, sticky header", table),
        demo("DataTable", "Filter and pages", data_table),
        demo("VirtualList", "Ten thousand rows", virtual_list),
        demo("Tree", "Nested rows that unfold", tree),
        demo("FileTree", "Built from paths", file_tree),
        demo("Timeline", "Events arriving in turn", timeline),
        demo("Descriptions", "Labelled values in columns", descriptions),
        demo("Stat", "Figures that count up", stat),
        demo("Badge", "States in soft, solid and outline", badge),
        demo("Indicator", "Counts and dots on corners", indicator),
        demo("Tag", "Removable keywords", tag),
        demo("Avatar", "Initials and presence", avatar),
        demo("AvatarGroup", "Hover to lift and name", avatar_group),
        demo("Kbd", "Keycaps", kbd),
        demo("CodeBlock", "Line numbers, colour and copy", code_block),
        demo("JsonViewer", "Foldable JSON", json_viewer),
        demo("DiffView", "Line differences", diff_view),
        demo("KanbanBoard", "Drag cards between columns", kanban),
        demo("SortableList", "Drag to reorder", sortable),
        demo("SwipeRow", "Drag a row left for actions", swipe),
    ]
}

const PEOPLE: [(&str, &str, f64); 12] = [
    ("Ada Lovelace", "Engineering", 182.0),
    ("Alan Turing", "Research", 97.0),
    ("Grace Hopper", "Engineering", 240.0),
    ("Edsger Dijkstra", "Research", 64.0),
    ("Barbara Liskov", "Platform", 151.0),
    ("Donald Knuth", "Research", 312.0),
    ("Margaret Hamilton", "Flight", 205.0),
    ("Ken Thompson", "Platform", 133.0),
    ("Frances Allen", "Compilers", 88.0),
    ("Dennis Ritchie", "Platform", 119.0),
    ("Radia Perlman", "Network", 174.0),
    ("John McCarthy", "Research", 59.0),
];

fn people(mut table: Table) -> Table {
    table = table
        .column(Column::new("Name").sortable())
        .column(Column::new("Team").width(140.0).sortable())
        .column(
            Column::new("Commits")
                .width(100.0)
                .align(ColumnAlign::Right)
                .sortable(),
        );
    for (name, team, commits) in PEOPLE {
        table = table.row([name.into(), team.into(), Cell::from(commits)]);
    }
    table
}

fn table(_window: &mut Window, _cx: &mut App) -> AnyElement {
    people(Table::new("people").selectable().max_height(220.0)).into_any_element()
}

fn data_table(_window: &mut Window, _cx: &mut App) -> AnyElement {
    let mut table = DataTable::new("orders")
        .page_size(5)
        .column(Column::new("Order").width(90.0).sortable())
        .column(Column::new("Customer").sortable())
        .column(Column::new("Status").width(120.0).sortable());
    for (ix, (name, _, _)) in PEOPLE.iter().enumerate() {
        let (status, tone) = match ix % 3 {
            0 => ("Paid", Tone::Success),
            1 => ("Pending", Tone::Warning),
            _ => ("Failed", Tone::Danger),
        };
        table = table.row([
            Cell::from((1000 + ix) as f64),
            (*name).into(),
            Cell::custom(status, move |_, _| Badge::new(status).tone(tone).dot()),
        ]);
    }
    table.into_any_element()
}

fn virtual_list(window: &mut Window, cx: &mut App) -> AnyElement {
    let target = keyed("target", window, cx, || None::<usize>);
    let at = *target.read(cx);
    let mut list = VirtualList::new("numbers", 10_000, |ix, _, cx| {
        div()
            .flex()
            .items_center()
            .w_full()
            .h(px(30.0))
            .px_3()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(format!("Row {}", ix + 1))
    })
    .height(200.0);
    if let Some(ix) = at {
        list = list.scroll_to(ix);
    }
    column()
        .items_start()
        .child(
            Button::new("jump")
                .label("Jump ahead")
                .variant(ButtonVariant::Outline)
                .size(Size::Sm)
                .on_click(move |_, _, cx| {
                    update(&target, cx, |t| *t = Some((t.unwrap_or(0) + 500) % 10_000))
                }),
        )
        .child(list)
        .into_any_element()
}

fn tree(_window: &mut Window, _cx: &mut App) -> AnyElement {
    div()
        .w(px(300.0))
        .child(
            Tree::new("org")
                .expanded(["eng"])
                .node(
                    TreeNode::new("eng", "Engineering")
                        .icon("users")
                        .detail("3")
                        .child(
                            TreeNode::new("web", "Web")
                                .icon("globe")
                                .child(TreeNode::new("ada", "Ada").icon("user"))
                                .child(TreeNode::new("alan", "Alan").icon("user")),
                        )
                        .child(TreeNode::new("core", "Core").icon("cpu")),
                )
                .node(
                    TreeNode::new("ops", "Operations")
                        .icon("briefcase")
                        .child(TreeNode::new("support", "Support").icon("life-buoy")),
                ),
        )
        .into_any_element()
}

fn file_tree(_window: &mut Window, _cx: &mut App) -> AnyElement {
    div()
        .w(px(300.0))
        .child(
            FileTree::new("files")
                .paths([
                    "src/main.rs",
                    "src/components/button.rs",
                    "src/components/table.rs",
                    "assets/logo.png",
                    "Cargo.toml",
                    "Cargo.lock",
                    "README.md",
                ])
                .expanded(["src"]),
        )
        .into_any_element()
}

fn timeline(_window: &mut Window, _cx: &mut App) -> AnyElement {
    Timeline::new("release")
        .item(
            TimelineItem::new("Planned")
                .time("Mon")
                .icon("check")
                .tone(Tone::Success)
                .description("Scope agreed"),
        )
        .item(
            TimelineItem::new("Built")
                .time("Wed")
                .icon("check")
                .tone(Tone::Success),
        )
        .item(
            TimelineItem::new("Review")
                .time("Today")
                .icon("eye")
                .description("Two comments left"),
        )
        .item(TimelineItem::new("Release").pending().tone(Tone::Neutral))
        .into_any_element()
}

fn descriptions(_window: &mut Window, cx: &mut App) -> AnyElement {
    column()
        .child(
            Descriptions::new(3)
                .bordered()
                .item("Name", "Ada Lovelace")
                .item("Role", "Engineer")
                .item("Since", "1843")
                .wide("Address", "12 St James's Square, London", 3),
        )
        .child(label("plain", cx))
        .child(Descriptions::new(2).item("Plan", "Team").item("Seats", "14"))
        .into_any_element()
}

fn stat(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .child(
            Stat::new("revenue", "Revenue")
                .number(48_250.0, |v| format!("${v:.0}"))
                .delta(12.4)
                .icon("dollar-sign"),
        )
        .child(
            Stat::new("users", "Active users")
                .number(1_284.0, |v| format!("{v:.0}"))
                .delta(-3.1)
                .icon("users"),
        )
        .child(Stat::new("uptime", "Uptime").value("99.98%").icon("activity"))
        .into_any_element()
}

fn badge(_window: &mut Window, cx: &mut App) -> AnyElement {
    let tones = [
        ("Neutral", Tone::Neutral),
        ("Accent", Tone::Accent),
        ("Success", Tone::Success),
        ("Warning", Tone::Warning),
        ("Danger", Tone::Danger),
        ("Info", Tone::Info),
    ];
    let line = |variant| row().children(tones.map(|(n, t)| Badge::new(n).tone(t).variant(variant)));
    column()
        .child(line(BadgeVariant::Soft))
        .child(line(BadgeVariant::Solid))
        .child(line(BadgeVariant::Outline))
        .child(label("with dot and icon", cx))
        .child(
            row()
                .child(Badge::new("Live").tone(Tone::Success).dot())
                .child(Badge::new("Verified").icon("check")),
        )
        .into_any_element()
}

fn indicator(window: &mut Window, cx: &mut App) -> AnyElement {
    let count = keyed("count", window, cx, || 3usize);
    let n = *count.read(cx);
    row()
        .gap_6()
        .py_2()
        .child(Indicator::new("bell", Icon::new("bell").size(24.0)).count(n))
        .child(
            Indicator::new("mail", Icon::new("mail").size(24.0))
                .tone(Tone::Success)
                .processing(),
        )
        .child(Indicator::new("cart", Icon::new("shopping-cart").size(24.0)).count(120))
        .child(
            Button::new("add")
                .label("Add one")
                .variant(ButtonVariant::Outline)
                .size(Size::Sm)
                .on_click(move |_, _, cx| update(&count, cx, |c| *c += 1)),
        )
        .into_any_element()
}

fn tag(window: &mut Window, cx: &mut App) -> AnyElement {
    const ALL: [&str; 5] = ["rust", "gpui", "design", "motion", "desktop"];
    let tags = keyed("tags", window, cx, || ALL.to_vec());
    let current = tags.read(cx).clone();
    let restore = tags.clone();
    row()
        .children(current.into_iter().map(|name| {
            let tags = tags.clone();
            Tag::new(name, name)
                .tone(Tone::Accent)
                .icon("hash")
                .on_close(move |_, cx| update(&tags, cx, |t| t.retain(|n| *n != name)))
        }))
        .child(
            Button::new("restore")
                .label("Restore")
                .variant(ButtonVariant::Ghost)
                .size(Size::Sm)
                .on_click(move |_, _, cx| update(&restore, cx, |t| *t = ALL.to_vec())),
        )
        .into_any_element()
}

fn avatar(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .child(Avatar::new("Ada Lovelace").size(48.0).status(Tone::Success))
        .child(Avatar::new("Alan Turing").status(Tone::Warning))
        .child(Avatar::new("Grace Hopper").square())
        .child(Avatar::new("Ken").size(28.0))
        .into_any_element()
}

fn avatar_group(_window: &mut Window, _cx: &mut App) -> AnyElement {
    AvatarGroup::new("team")
        .names(PEOPLE.map(|p| p.0).into_iter().take(9))
        .max(5)
        .into_any_element()
}

fn kbd(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .child(Kbd::new("Esc"))
        .child(Kbd::combo(["Ctrl", "K"]))
        .child(Kbd::combo(["Ctrl", "Shift", "P"]))
        .into_any_element()
}

const CODE: &str = r#"/// Say hello to everyone.
pub fn greet(names: &[String]) {
    for (ix, name) in names.iter().enumerate() {
        println!("{}: hello, {name}", ix + 1);
    }
}

const LIMIT: usize = 42; // enough"#;

fn code_block(_window: &mut Window, _cx: &mut App) -> AnyElement {
    CodeBlock::new("code", CODE).title("greet.rs").into_any_element()
}

fn json_viewer(_window: &mut Window, _cx: &mut App) -> AnyElement {
    JsonViewer::new(
        "json",
        r#"{"name":"glint","version":"0.1.0","stable":false,"license":null,
            "crates":[{"name":"glint","lines":5200},{"name":"gallery","lines":1400}],
            "theme":{"radius":10,"accents":["violet","blue","cyan"]}}"#,
    )
    .into_any_element()
}

fn diff_view(_window: &mut Window, _cx: &mut App) -> AnyElement {
    DiffView::new(
        "diff",
        "fn total(items: &[u32]) -> u32 {\n    let mut sum = 0;\n    for i in items {\n        sum += i;\n    }\n    sum\n}",
        "fn total(items: &[u32]) -> u32 {\n    items.iter().sum()\n}",
    )
    .title("src/total.rs")
    .into_any_element()
}

fn board() -> Vec<KanbanColumn> {
    vec![
        KanbanColumn::new("todo", "To do")
            .card(KanbanCard::new("a", "Write the plan").tag("docs", Tone::Info))
            .card(KanbanCard::new("b", "Pick the colours").description("Light and dark, six accents")),
        KanbanColumn::new("doing", "Doing")
            .card(KanbanCard::new("c", "Build the table").tag("data", Tone::Accent)),
        KanbanColumn::new("done", "Done")
            .card(KanbanCard::new("d", "Set up the crate").tag("done", Tone::Success)),
    ]
}

fn kanban(window: &mut Window, cx: &mut App) -> AnyElement {
    let columns = keyed("columns", window, cx, board);
    let current = columns.read(cx).clone();
    KanbanBoard::new("board")
        .columns(current)
        .on_move(move |mv, _, cx| update(&columns, cx, |c| apply_move(c, mv)))
        .into_any_element()
}

fn sortable(window: &mut Window, cx: &mut App) -> AnyElement {
    let items = keyed("items", window, cx, || {
        vec![
            SortableItem::new("design", "Design").icon("palette").detail("2d"),
            SortableItem::new("build", "Build").icon("wrench").detail("5d"),
            SortableItem::new("test", "Test")
                .icon("flask-conical")
                .detail("2d"),
            SortableItem::new("ship", "Ship").icon("rocket").detail("1d"),
        ]
    });
    let current = items.read(cx).clone();
    div()
        .w(px(340.0))
        .child(
            SortableList::new("steps")
                .items(current)
                .on_reorder(move |&(from, to), _, cx| update(&items, cx, |i| move_item(i, from, to))),
        )
        .into_any_element()
}

fn swipe(window: &mut Window, cx: &mut App) -> AnyElement {
    let last = keyed("last", window, cx, || {
        SharedString::from("Swipe a row to the left")
    });
    let message = last.read(cx).clone();
    let mut list = column().w(px(360.0)).gap_2();
    for (name, team, _) in PEOPLE.into_iter().take(3) {
        let (archive, delete) = (last.clone(), last.clone());
        list = list.child(
            SwipeRow::new(name)
                .action(SwipeAction::new("archive", "Archive", move |_, cx| {
                    update(&archive, cx, |m| *m = format!("Archived {name}").into())
                }))
                .action(
                    SwipeAction::new("trash", "Delete", move |_, cx| {
                        update(&delete, cx, |m| *m = format!("Deleted {name}").into())
                    })
                    .tone(Tone::Danger),
                )
                .child(Avatar::new(name).size(32.0))
                .child(column().gap_0().child(name).child(team)),
        );
    }
    list.child(label(message, cx)).into_any_element()
}
