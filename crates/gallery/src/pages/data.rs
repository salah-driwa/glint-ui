use glint::components::workbench::Picture;
use std::rc::Rc;

use glint::{
    components::{button::*, data::*, datatable::*, layout::CardVariant, list::*, overlays::MenuItem},
    prelude::*,
    state::{keyed, update},
};

use super::feedback::{SIZE_NAMES, SIZES, TONE_NAMES, TONES, arrival, choice, toggle};
use crate::demo::{Demo, column, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("Table", "Sort, select, sticky header", table),
        demo("DataTable", "Filter and pages", data_table),
        demo("DataGrid", "Resize, move, freeze, tick and export", data_grid),
        demo("DataGridRemote", "A million rows, sorted and paged by the app", data_grid_remote),
        demo("List", "Sections, search and arrow keys", list),
        demo("VirtualList", "Ten thousand rows", virtual_list),
        demo("VirtualSizes", "Uneven rows, sideways, following the end", virtual_sizes),
        demo("TreeExplorer", "A large tree with menus and several selected", tree_explorer),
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
        demo("Picture", "An image with loading and fallback states", pictures),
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

const DENSITIES: [Density; 3] = [Density::Compact, Density::Cozy, Density::Comfortable];
const DENSITY_NAMES: [&str; 3] = ["Compact", "Cozy", "Roomy"];

fn table(window: &mut Window, cx: &mut App) -> AnyElement {
    let (density, densities) = choice("density", DENSITY_NAMES, 1, window, cx);
    let (striped, stripes) = toggle("striped", "Striped", false, window, cx);
    let (bordered, borders) = toggle("bordered", "Bordered", false, window, cx);
    let (hover, hovers) = toggle("hover", "Hover", true, window, cx);
    let (motion, motions) = arrival(window, cx);
    column()
        .child(row().child(densities).child(stripes).child(borders).child(hovers))
        .child(motions)
        .child(people(
            Table::new("people")
                .selectable()
                .max_height(220.0)
                .density(DENSITIES[density])
                .striped(striped)
                .bordered(bordered)
                .hover(hover)
                .motion(motion),
        ))
        .into_any_element()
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
    let (bordered, borders) = toggle("bordered", "Bordered", true, window, cx);
    let (motion, motions) = arrival(window, cx);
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
    .height(200.0)
    .bordered(bordered)
    .motion(motion);
    if let Some(ix) = at {
        list = list.scroll_to(ix);
    }
    column()
        .child(borders)
        .child(motions)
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

fn tree(window: &mut Window, cx: &mut App) -> AnyElement {
    let (density, densities) = choice("density", DENSITY_NAMES, 1, window, cx);
    let (motion, motions) = arrival(window, cx);
    column()
        .w(px(300.0))
        .child(densities)
        .child(motions)
        .child(
            Tree::new("org")
                .density(DENSITIES[density])
                .motion(motion)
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

fn timeline(window: &mut Window, cx: &mut App) -> AnyElement {
    let (density, densities) = choice("density", DENSITY_NAMES, 1, window, cx);
    let (motion, motions) = arrival(window, cx);
    let line = Timeline::new("release")
        .density(DENSITIES[density])
        .motion(motion)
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
        .item(TimelineItem::new("Release").pending().tone(Tone::Neutral));
    column()
        .child(densities)
        .child(motions)
        .child(line)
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
        .child(label("elements, side by side", cx))
        .child(
            Descriptions::new(2)
                .bordered()
                .horizontal()
                .element("Status", Badge::new("Live").tone(Tone::Success).dot())
                .element("Keys", Kbd::combo(["Ctrl", "K"]))
                .wide("Note", "Values can be any element", 2),
        )
        .into_any_element()
}

fn stat(window: &mut Window, cx: &mut App) -> AnyElement {
    let (variant, variants) = choice(
        "variant",
        ["Outlined", "Elevated", "Soft", "Ghost"],
        0,
        window,
        cx,
    );
    let variant = [
        CardVariant::Outlined,
        CardVariant::Elevated,
        CardVariant::Soft,
        CardVariant::Ghost,
    ][variant];
    let (size, sizes) = choice("size", SIZE_NAMES, 1, window, cx);
    let (tone, tones) = choice("tone", TONE_NAMES, 0, window, cx);
    let (motion, motions) = arrival(window, cx);
    let styled = move |stat: Stat, ix: usize| {
        stat.variant(variant)
            .size(SIZES[size])
            .tone(TONES[tone])
            .motion(motion)
            .index(ix, 3)
    };
    column()
        .child(row().child(variants).child(sizes))
        .child(tones)
        .child(motions)
        .child(
            row()
                .child(styled(
                    Stat::new("revenue", "Revenue")
                        .number(48_250.0, |v| format!("${v:.0}"))
                        .delta(12.4)
                        .icon("dollar-sign"),
                    0,
                ))
                .child(styled(
                    Stat::new("users", "Active users")
                        .number(1_284.0, |v| format!("{v:.0}"))
                        .delta(-3.1)
                        .icon("users"),
                    1,
                ))
                .child(styled(
                    Stat::new("uptime", "Uptime").value("99.98%").icon("activity"),
                    2,
                )),
        )
        .into_any_element()
}

fn badge(window: &mut Window, cx: &mut App) -> AnyElement {
    let (size, sizes) = choice("size", SIZE_NAMES, 1, window, cx);
    let (square, squares) = toggle("square", "Square", false, window, cx);
    let (motion, motions) = arrival(window, cx);
    let tones = [
        ("Neutral", Tone::Neutral),
        ("Accent", Tone::Accent),
        ("Success", Tone::Success),
        ("Warning", Tone::Warning),
        ("Danger", Tone::Danger),
        ("Info", Tone::Info),
    ];
    let styled = move |badge: Badge| {
        let badge = badge.size(SIZES[size]);
        if square { badge.radius(4.0) } else { badge }
    };
    let line = |id: &'static str, variant| {
        BadgeGroup::new(id)
            .motion(motion)
            .badges(tones.map(|(n, t)| styled(Badge::new(n).tone(t).variant(variant))))
    };
    column()
        .child(row().child(sizes).child(squares))
        .child(motions)
        .child(line("soft", BadgeVariant::Soft))
        .child(line("solid", BadgeVariant::Solid))
        .child(line("outline", BadgeVariant::Outline))
        .child(label("with dot and icon", cx))
        .child(
            row()
                .child(styled(Badge::new("Live").tone(Tone::Success).dot()))
                .child(styled(Badge::new("Verified").icon("check"))),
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
    let (variant, variants) = choice("variant", ["Soft", "Solid", "Outline"], 0, window, cx);
    let variant = [BadgeVariant::Soft, BadgeVariant::Solid, BadgeVariant::Outline][variant];
    let (size, sizes) = choice("size", SIZE_NAMES, 1, window, cx);
    let (motion, motions) = arrival(window, cx);
    let chips = row()
        .children(current.into_iter().map(|name| {
            let tags = tags.clone();
            Tag::new(name, name)
                .tone(Tone::Accent)
                .icon("hash")
                .variant(variant)
                .size(SIZES[size])
                .motion(motion)
                .on_close(move |_, cx| update(&tags, cx, |t| t.retain(|n| *n != name)))
        }))
        .child(
            Button::new("restore")
                .label("Restore")
                .variant(ButtonVariant::Ghost)
                .size(Size::Sm)
                .on_click(move |_, _, cx| update(&restore, cx, |t| *t = ALL.to_vec())),
        );
    column()
        .child(row().child(variants).child(sizes))
        .child(motions)
        .child(chips)
        .into_any_element()
}

fn avatar(window: &mut Window, cx: &mut App) -> AnyElement {
    let (ring, rings) = toggle("ring", "Ring", false, window, cx);
    let styled = move |avatar: Avatar| {
        if ring { avatar.ring(Tone::Accent) } else { avatar }
    };
    column()
        .child(rings)
        .child(
            row()
                .child(styled(
                    Avatar::new("Ada Lovelace").size(48.0).status(Tone::Success),
                ))
                .child(styled(Avatar::new("Alan Turing").status(Tone::Warning)))
                .child(styled(Avatar::new("Grace Hopper").square()))
                .child(styled(Avatar::new("Ken").size(28.0).tone(Tone::Info))),
        )
        .into_any_element()
}

fn avatar_group(window: &mut Window, cx: &mut App) -> AnyElement {
    let (motion, motions) = arrival(window, cx);
    column()
        .child(motions)
        .child(
            AvatarGroup::new("team")
                .names(PEOPLE.map(|p| p.0).into_iter().take(9))
                .max(5)
                .motion(motion),
        )
        .into_any_element()
}

fn kbd(window: &mut Window, cx: &mut App) -> AnyElement {
    let (size, sizes) = choice("size", SIZE_NAMES, 1, window, cx);
    let size = SIZES[size];
    column()
        .child(sizes)
        .child(
            row()
                .child(Kbd::new("Esc").size(size))
                .child(Kbd::combo(["Ctrl", "K"]).size(size))
                .child(Kbd::combo(["Ctrl", "Shift", "P"]).size(size)),
        )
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
    let (motion, motions) = arrival(window, cx);
    column()
        .child(motions)
        .child(
            KanbanBoard::new("board")
                .columns(current)
                .motion(motion)
                .on_move(move |mv, _, cx| update(&columns, cx, |c| apply_move(c, mv))),
        )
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
    let (motion, motions) = arrival(window, cx);
    column()
        .w(px(340.0))
        .child(motions)
        .child(
            SortableList::new("steps")
                .motion(motion)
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
    let (motion, motions) = arrival(window, cx);
    let mut list = column().w(px(360.0)).gap_2().child(motions);
    for (ix, (name, team, _)) in PEOPLE.into_iter().take(3).enumerate() {
        let (archive, delete) = (last.clone(), last.clone());
        list = list.child(
            SwipeRow::new(name)
                .motion(motion)
                .index(ix, 3)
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

fn pictures(_: &mut Window, _: &mut App) -> AnyElement {
    let art = std::sync::Arc::new(gpui::Image::from_bytes(
        gpui::ImageFormat::Svg,
        br##"<svg xmlns="http://www.w3.org/2000/svg" width="480" height="320"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#8b7cff"/><stop offset="1" stop-color="#35c4dc"/></linearGradient></defs><rect width="480" height="320" fill="url(#g)"/><circle cx="360" cy="90" r="44" fill="#fff" fill-opacity=".8"/><path d="M0 320 160 140 270 260 340 190 480 320Z" fill="#1b1740"/></svg>"##.to_vec(),
    ));
    row()
        .child(Picture::new("art", art).size(240.0, 160.0).caption("Loaded"))
        .child(Picture::new("gone", "no-such-picture.png").size(160.0, 160.0).caption("Fallback"))
        .into_any_element()
}

fn data_grid(window: &mut Window, cx: &mut App) -> AnyElement {
    let note = keyed("grid-note", window, cx, || SharedString::from("Right-click or double-click a row"));
    let csv = keyed("grid-csv", window, cx, || false);
    let (striped, stripes) = toggle("striped", "Striped", false, window, cx);
    let columns = [
        Column::new("Name").key("name").width(180.0).frozen().sortable(),
        Column::new("Team").key("team").width(140.0).sortable(),
        Column::new("Commits")
            .key("commits")
            .width(110.0)
            .align(ColumnAlign::Right)
            .sortable(),
        Column::new("Status").key("status").width(130.0),
        Column::new("Office").key("office").width(160.0),
        Column::new("Since").key("since").width(110.0),
    ];
    let cells = |ix: usize| {
        let (name, team, commits) = PEOPLE[ix];
        let tone = [Tone::Success, Tone::Warning, Tone::Info][ix % 3];
        let status = ["Active", "Away", "New"][ix % 3];
        [
            Cell::from(name),
            team.into(),
            Cell::from(commits),
            Cell::custom(status, move |_, _| Badge::new(status).tone(tone).dot()),
            ["London", "Zurich", "New York"][ix % 3].into(),
            (2010 + ix).to_string().into(),
        ]
    };
    let (opened, menued, picked) = (note.clone(), note.clone(), note.clone());
    let mut grid = DataGrid::new("people-grid")
        .selectable()
        .striped(striped)
        .height(280.0)
        .on_select(move |keys, _, cx| {
            let text = format!("Selected: {}", keys.join(", "));
            update(&picked, cx, |n| *n = text.into());
        })
        .on_open(move |key, _, cx| {
            let text = format!("Opened {key}");
            update(&opened, cx, |n| *n = text.into());
        })
        .context_menu(move |key, _, _| {
            let (note, key) = (menued.clone(), key.clone());
            vec![MenuItem::new("Say hello").icon("hand").on_select(move |_, cx| {
                let text = format!("Hello, {key}");
                update(&note, cx, |n| *n = text.into());
            })]
        });
    for column in columns.clone() {
        grid = grid.column(column);
    }
    for (ix, person) in PEOPLE.iter().enumerate() {
        grid = grid.row(person.0, cells(ix));
    }
    let text = note.read(cx).clone();
    let shown = *csv.read(cx);
    column()
        .child(stripes)
        .child(grid)
        .child(label(text, cx))
        .child(
            row().child(
                Button::new("export")
                    .label("Export CSV")
                    .variant(ButtonVariant::Outline)
                    .size(Size::Sm)
                    .on_click(move |_, _, cx| update(&csv, cx, |s| *s = !*s)),
            ),
        )
        .when(shown, |d| {
            let code = to_csv(&columns, &People);
            d.child(CodeBlock::new("grid-csv-text", code).max_height(160.0))
        })
        .into_any_element()
}

struct People;

impl GridSource for People {
    fn rows(&self) -> usize {
        PEOPLE.len()
    }

    fn cell(&self, row: usize, column: &str) -> Cell {
        let (name, team, commits) = PEOPLE[row];
        match column {
            "name" => name.into(),
            "team" => team.into(),
            "commits" => Cell::from(commits),
            _ => "".into(),
        }
    }
}

/// Stands for a server: it only makes the rows asked for, in the order asked for.
struct Orders {
    total: usize,
    first: usize,
    count: usize,
    ascending: bool,
}

impl GridSource for Orders {
    fn rows(&self) -> usize {
        self.count
    }

    fn key(&self, row: usize) -> SharedString {
        format!("#{}", self.number(row)).into()
    }

    fn cell(&self, row: usize, column: &str) -> Cell {
        let n = self.number(row);
        match column {
            "Order" => Cell::from(n as f64),
            "Customer" => PEOPLE[n % PEOPLE.len()].0.into(),
            _ => Cell::from(((n * 37) % 900 + 20) as f64),
        }
    }
}

impl Orders {
    fn number(&self, row: usize) -> usize {
        let at = self.first + row;
        if self.ascending { at + 1 } else { self.total - at }
    }
}

fn data_grid_remote(window: &mut Window, cx: &mut App) -> AnyElement {
    const TOTAL: usize = 1_000_000;
    const PAGE: usize = 10_000;
    let state = keyed("remote", window, cx, || (1usize, true));
    let (loading, loadings) = toggle("loading", "Loading", false, window, cx);
    let (none, nones) = toggle("none", "No results", false, window, cx);
    let (page, ascending) = *state.read(cx);
    let (sorted, paged) = (state.clone(), state.clone());
    let source = Orders {
        total: TOTAL,
        first: (page - 1) * PAGE,
        count: if none { 0 } else { PAGE },
        ascending,
    };
    let grid = DataGrid::new("orders-grid")
        .column(Column::new("Order").width(130.0).sortable())
        .column(Column::new("Customer").width(220.0))
        .column(Column::new("Total").width(120.0).align(ColumnAlign::Right))
        .source(Rc::new(source))
        .height(260.0)
        .density(Density::Compact)
        .loading(loading)
        .sort(Some(GridSort::new("Order", ascending)))
        .on_sort(move |sort, _, cx| {
            let up = sort.as_ref().is_none_or(|s| s.ascending);
            update(&sorted, cx, |s| *s = (1, up));
        })
        .page(page, TOTAL / PAGE)
        .on_page(move |page, _, cx| {
            let page = *page;
            update(&paged, cx, |s| s.0 = page);
        })
        .empty(|_, _| div().child("No orders match"));
    column()
        .child(row().child(loadings).child(nones))
        .child(grid)
        .into_any_element()
}

fn list(window: &mut Window, cx: &mut App) -> AnyElement {
    let note = keyed("list-note", window, cx, || SharedString::from("Arrows move, Enter confirms"));
    let confirmed = note.clone();
    let text = note.read(cx).clone();
    column()
        .w(px(340.0))
        .child(
            List::new("commands")
                .searchable()
                .height(240.0)
                .section(
                    "People",
                    PEOPLE.iter().map(|p| ListRow::new(p.0, p.0).icon("user").detail(p.1)),
                )
                .lazy(Some("Tickets".into()), 5_000, |ix| {
                    ListRow::new(format!("T-{ix}"), format!("Ticket {ix}"))
                        .icon("ticket")
                        .disabled(ix % 7 == 3)
                })
                .on_confirm(move |key, _, cx| {
                    let text = format!("Confirmed {key}");
                    update(&confirmed, cx, |n| *n = text.into());
                }),
        )
        .child(label(text, cx))
        .into_any_element()
}

fn virtual_sizes(window: &mut Window, cx: &mut App) -> AnyElement {
    let lines = keyed("log", window, cx, || 30usize);
    let count = *lines.read(cx);
    let handle = keyed("log-handle", window, cx, VirtualHandle::new).read(cx).clone();
    let top = handle.clone();
    let line = |ix: usize, cx: &App| {
        div()
            .size_full()
            .px_3()
            .py_1()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(format!("Line {}", ix + 1))
    };
    column()
        .child(
            row()
                .child(
                    Button::new("more")
                        .label("Add a line")
                        .variant(ButtonVariant::Outline)
                        .size(Size::Sm)
                        .on_click(move |_, _, cx| update(&lines, cx, |n| *n += 1)),
                )
                .child(
                    Button::new("top")
                        .label("To the top")
                        .variant(ButtonVariant::Ghost)
                        .size(Size::Sm)
                        .on_click(move |_, window, _| {
                            top.scroll_to_item(0, gpui::ScrollStrategy::Top);
                            window.refresh();
                        }),
                ),
        )
        .child(
            VirtualList::new("log-list", count, move |ix, _, cx| line(ix, cx))
                .item_sizes(|ix| if ix % 5 == 0 { 52.0 } else { 28.0 })
                .handle(&handle)
                .follow_end()
                .height(180.0),
        )
        .child(label("sideways", cx))
        .child(
            VirtualList::new("columns", 1_000, |ix, _, cx| {
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_r_1()
                    .border_color(cx.theme().border)
                    .child(format!("{}", ix + 1))
            })
            .horizontal()
            .item_sizes(|ix| 60.0 + (ix % 3) as f32 * 30.0)
            .height(70.0),
        )
        .into_any_element()
}

fn tree_explorer(window: &mut Window, cx: &mut App) -> AnyElement {
    let picked = keyed("explorer-picked", window, cx, Vec::<SharedString>::new);
    let open = keyed("explorer-open", window, cx, || vec![SharedString::from("dir-0")]);
    let (chosen, shown) = (picked.read(cx).clone(), open.read(cx).clone());
    let (select, toggled) = (picked.clone(), open.clone());
    let mut tree = Tree::new("explorer")
        .multiple()
        .height(240.0)
        .open(shown)
        .selected(chosen.clone())
        .on_selection(move |ids, _, cx| {
            let ids = ids.clone();
            update(&select, cx, |p| *p = ids);
        })
        .on_toggle(move |(id, opened), _, cx| {
            let (id, opened) = (id.clone(), *opened);
            update(&toggled, cx, |o| {
                o.retain(|other| *other != id);
                if opened {
                    o.push(id);
                }
            });
        })
        .context_menu(|id, _, _| vec![MenuItem::new(format!("Rename {id}")).icon("pencil")])
        .render_row(|node, state, _, cx| {
            let icon = match (state.branch, state.open) {
                (true, true) => "folder-open",
                (true, false) => "folder",
                _ => "file",
            };
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(Icon::new(icon).size(14.0).color(cx.theme().accent))
                .child(node.label().clone())
        });
    for d in 0..50 {
        let mut dir = TreeNode::new(format!("dir-{d}"), format!("Folder {d}")).folder();
        for f in 0..(d % 4) * 20 {
            dir = dir.child(
                TreeNode::new(format!("file-{d}-{f}"), format!("file-{f}.rs")).disabled(f == 2),
            );
        }
        tree = tree.node(dir);
    }
    column()
        .w(px(320.0))
        .child(tree)
        .child(label(format!("{} selected", chosen.len()), cx))
        .into_any_element()
}
