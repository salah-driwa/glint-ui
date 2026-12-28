//! Data components in a headless window: clicked and typed at, then asked what they reported.

use std::{
    cell::{Cell as Counter, RefCell},
    rc::Rc,
};

use glint::{
    components::{
        charts::{BarChart, DonutChart, LineChart, SankeyDiagram, Series},
        data::{Cell, Column, FileTree, Tree, TreeNode, VirtualList},
        datatable::{DataGrid, GridSort, GridSource, to_csv},
        list::{List, ListRow},
        overlays::MenuItem,
    },
    prelude::*,
};
use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px, size};

type Log = Rc<RefCell<Vec<String>>>;

struct Host(Box<dyn Fn() -> AnyElement>);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(20.0)).child((self.0)())
    }
}

fn show<E: IntoElement>(app: &mut TestAppContext, build: impl Fn() -> E + 'static) -> &mut VisualTestContext {
    app.update(|cx| {
        glint::init(cx);
        cx.set_reduce_motion(true);
    });
    let (_, cx) = app.add_window_view(move |window, cx| {
        let host = cx.new(|_| Host(Box::new(move || build().into_any_element())));
        gpui_kit::base::Root::new(host, window, cx)
    });
    cx.simulate_resize(size(px(700.0), px(500.0)));
    settle(cx);
    cx
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
    }
    cx.run_until_parked();
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_click(point(px(x), px(y)), Modifiers::none());
    settle(cx);
}

fn keys(cx: &mut VisualTestContext, strokes: &str) {
    cx.simulate_keystrokes(strokes);
    settle(cx);
}

fn right_click(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    settle(cx);
}

fn note(log: &Log) -> impl Fn(&SharedString, &mut Window, &mut App) + use<> {
    let log = log.clone();
    move |key, _, _| log.borrow_mut().push(key.to_string())
}

fn note_all(log: &Log) -> impl Fn(&Vec<SharedString>, &mut Window, &mut App) + use<> {
    let log = log.clone();
    move |keys, _, _| log.borrow_mut().push(keys.join(","))
}

fn last(log: &Log) -> String {
    log.borrow().last().cloned().unwrap_or_default()
}

// ---------------------------------------------------------------- DataGrid

const NAMES: [(&str, f64); 4] = [("cara", 2.0), ("abel", 10.0), ("dina", 1.0), ("bo", 5.0)];

fn people() -> DataGrid {
    let mut grid = DataGrid::new("g")
        .column(Column::new("Name").key("name").width(200.0).sortable())
        .column(Column::new("Score").key("score").width(120.0).sortable())
        .height(300.0);
    for (name, score) in NAMES {
        grid = grid.row(name, [name.into(), Cell::from(score)]);
    }
    grid
}

/// Header is the first 40 pixels, then 40 a row; the frame starts at (20, 20).
fn row_y(row: usize) -> f32 {
    20.0 + 40.0 + 40.0 * row as f32 + 20.0
}

#[gpui::test]
fn grid_reports_keys_by_click_and_arrows(app: &mut TestAppContext) {
    let (selected, opened) = (Log::default(), Log::default());
    let (s, o) = (selected.clone(), opened.clone());
    let cx = show(app, move || people().on_select(note_all(&s)).on_open(note(&o)));
    click(cx, 100.0, row_y(1));
    assert_eq!(last(&selected), "abel");
    keys(cx, "down");
    assert_eq!(last(&selected), "dina");
    keys(cx, "enter");
    assert_eq!(last(&opened), "dina");
    keys(cx, "escape");
    assert_eq!(last(&selected), "");
}

#[gpui::test]
fn grid_sorts_by_number_and_keeps_keys(app: &mut TestAppContext) {
    let selected = Log::default();
    let s = selected.clone();
    let cx = show(app, move || people().on_select(note_all(&s)));
    // The Score header: once ascending, again descending.
    click(cx, 260.0, 40.0);
    click(cx, 100.0, row_y(0));
    assert_eq!(last(&selected), "dina");
    click(cx, 260.0, 40.0);
    click(cx, 100.0, row_y(0));
    assert_eq!(last(&selected), "abel");
}

#[gpui::test]
fn grid_held_sort_asks_and_leaves_rows_alone(app: &mut TestAppContext) {
    let (sorts, selected) = (Log::default(), Log::default());
    let (l, s) = (sorts.clone(), selected.clone());
    let sort = Rc::new(RefCell::new(None::<GridSort>));
    let held = sort.clone();
    let cx = show(app, move || {
        let (l, held2) = (l.clone(), held.clone());
        people()
            .sort(held.borrow().clone())
            .on_sort(move |sort, _, _| {
                l.borrow_mut().push(match sort {
                    Some(s) => format!("{} {}", s.column, s.ascending),
                    None => "none".into(),
                });
                *held2.borrow_mut() = sort.clone();
            })
            .on_select(note_all(&s))
    });
    click(cx, 100.0, 40.0);
    click(cx, 100.0, 40.0);
    click(cx, 100.0, 40.0);
    assert_eq!(*sorts.borrow(), ["name true", "name false", "none"]);
    click(cx, 100.0, row_y(0));
    assert_eq!(last(&selected), "cara");
}

#[gpui::test]
fn grid_ticks_many_rows(app: &mut TestAppContext) {
    let selected = Log::default();
    let s = selected.clone();
    let cx = show(app, move || people().selectable().on_select(note_all(&s)));
    // The tick column is 44 wide.
    click(cx, 42.0, row_y(0));
    click(cx, 42.0, row_y(2));
    assert_eq!(last(&selected), "cara,dina");
    click(cx, 120.0, row_y(1));
    keys(cx, "space");
    assert_eq!(last(&selected), "abel,cara,dina");
    // The box in the header takes all, then none.
    click(cx, 42.0, 40.0);
    assert_eq!(last(&selected), "abel,bo,cara,dina");
    click(cx, 42.0, 40.0);
    assert_eq!(last(&selected), "");
}

#[gpui::test]
fn grid_selection_held_by_the_app_does_not_move_on_its_own(app: &mut TestAppContext) {
    let selected = Log::default();
    let s = selected.clone();
    let cx = show(app, move || {
        people().selectable().selected(["bo"]).on_select(note_all(&s))
    });
    click(cx, 42.0, row_y(0));
    click(cx, 42.0, row_y(1));
    // Each report is the held selection plus the one clicked.
    assert_eq!(*selected.borrow(), ["bo,cara", "abel,bo"]);
}

#[gpui::test]
fn grid_row_menu_acts_on_its_row(app: &mut TestAppContext) {
    let chosen = Log::default();
    let c = chosen.clone();
    let cx = show(app, move || {
        let c = c.clone();
        people().context_menu(move |key, _, _| {
            let (c, key) = (c.clone(), key.clone());
            vec![MenuItem::new("Pick").on_select(move |_, _| c.borrow_mut().push(key.to_string()))]
        })
    });
    let done = (0..60).step_by(4).any(|dy| {
        keys(cx, "escape");
        right_click(cx, 100.0, row_y(2));
        click(cx, 130.0, row_y(2) + dy as f32);
        !chosen.borrow().is_empty()
    });
    assert!(done);
    assert_eq!(last(&chosen), "dina");
}

struct Huge {
    asked: Rc<Counter<usize>>,
    len: usize,
}

impl GridSource for Huge {
    fn rows(&self) -> usize {
        self.len
    }

    fn cell(&self, row: usize, _: &str) -> Cell {
        self.asked.set(self.asked.get() + 1);
        format!("row {row}").into()
    }
}

#[gpui::test]
fn grid_only_asks_for_the_rows_in_view(app: &mut TestAppContext) {
    let asked = Rc::new(Counter::new(0));
    let source: Rc<dyn GridSource> = Rc::new(Huge {
        asked: asked.clone(),
        len: 1_000_000,
    });
    let selected = Log::default();
    let s = selected.clone();
    let cx = show(app, move || {
        DataGrid::new("g")
            .column(Column::new("A"))
            .source(source.clone())
            .on_select(note_all(&s))
    });
    assert!(asked.get() > 0 && asked.get() < 2_000, "asked {}", asked.get());
    click(cx, 60.0, row_y(0));
    keys(cx, "end");
    assert_eq!(last(&selected), "999999");
}

#[gpui::test]
fn grid_asks_for_more_once_per_batch(app: &mut TestAppContext) {
    let len = Rc::new(Counter::new(5));
    let requests = Rc::new(Counter::new(0));
    let (l, r) = (len.clone(), requests.clone());
    let cx = show(app, move || {
        let r = r.clone();
        DataGrid::new("g")
            .column(Column::new("A"))
            .source(Rc::new(Huge {
                asked: Rc::default(),
                len: l.get(),
            }))
            .load_more(true, move |_, _| r.set(r.get() + 1))
    });
    settle(cx);
    assert_eq!(requests.get(), 1);
    len.set(10);
    settle(cx);
    assert_eq!(requests.get(), 2);
}

#[gpui::test]
fn grid_pages_report_and_slice(app: &mut TestAppContext) {
    let selected = Log::default();
    let s = selected.clone();
    let pages = Rc::new(RefCell::new(Vec::new()));
    let p = pages.clone();
    let cx = show(app, move || {
        let p = p.clone();
        people()
            .height(120.0)
            .page_size(2)
            .on_page(move |page, _, _| p.borrow_mut().push(*page))
            .on_select(note_all(&s))
    });
    // The pager sits under the 120 pixel body; its right button is at the right edge.
    'out: for y in (145..180).step_by(4) {
        for x in (560..680).rev().step_by(4) {
            click(cx, x as f32, y as f32);
            if !pages.borrow().is_empty() {
                break 'out;
            }
        }
    }
    assert_eq!(*pages.borrow(), [2]);
    click(cx, 100.0, row_y(0));
    assert_eq!(last(&selected), "dina");
}

struct Awkward;

impl GridSource for Awkward {
    fn rows(&self) -> usize {
        2
    }

    fn cell(&self, row: usize, column: &str) -> Cell {
        match (row, column) {
            (0, "a") => "x, \"y\"".into(),
            (1, "a") => "=1+1".into(),
            (0, _) => Cell::from(-3.0),
            _ => "two\nlines".into(),
        }
    }
}

#[test]
fn csv_quotes_and_defuses() {
    let columns = [Column::new("A").key("a"), Column::new("B").key("b")];
    assert_eq!(
        to_csv(&columns, &Awkward),
        "A,B\r\n\"x, \"\"y\"\"\",-3\r\n'=1+1,\"two\nlines\""
    );
}

// ---------------------------------------------------------------- List

fn fruit() -> List {
    List::new("l")
        .section("Fruit", [
            ListRow::new("apple", "Apple"),
            ListRow::new("banana", "Banana").disabled(true),
        ])
        .section("Roots", [ListRow::new("carrot", "Carrot"), ListRow::new("daikon", "Daikon")])
}

#[gpui::test]
fn list_keys_skip_headers_and_disabled_rows(app: &mut TestAppContext) {
    let (selected, confirmed) = (Log::default(), Log::default());
    let (s, c) = (selected.clone(), confirmed.clone());
    let cx = show(app, move || fruit().on_select(note(&s)).on_confirm(note(&c)));
    // The first header is 26 tall, then the rows.
    click(cx, 100.0, 20.0 + 26.0 + 17.0);
    assert_eq!(last(&selected), "apple");
    keys(cx, "down");
    assert_eq!(last(&selected), "carrot");
    keys(cx, "end enter");
    assert_eq!(last(&confirmed), "daikon");
    keys(cx, "home");
    assert_eq!(last(&selected), "apple");
}

#[gpui::test]
fn list_search_narrows_and_confirms(app: &mut TestAppContext) {
    let confirmed = Log::default();
    let c = confirmed.clone();
    let cx = show(app, move || fruit().searchable().on_confirm(note(&c)));
    click(cx, 120.0, 36.0);
    cx.simulate_input("dai");
    settle(cx);
    keys(cx, "enter");
    assert_eq!(last(&confirmed), "daikon");
}

#[gpui::test]
fn list_makes_only_the_rows_in_view(app: &mut TestAppContext) {
    let made = Rc::new(Counter::new(0));
    let m = made.clone();
    let selected = Log::default();
    let s = selected.clone();
    let cx = show(app, move || {
        let m = m.clone();
        List::new("l")
            .lazy(None, 100_000, move |ix| {
                m.set(m.get() + 1);
                ListRow::new(format!("{ix}"), format!("Row {ix}"))
            })
            .on_select(note(&s))
    });
    assert!(made.get() > 0 && made.get() < 2_000, "made {}", made.get());
    click(cx, 100.0, 30.0);
    keys(cx, "end");
    assert_eq!(last(&selected), "99999");
}

// ---------------------------------------------------------------- Tree

fn org(id: &'static str) -> Tree {
    Tree::new(id)
        .node(
            TreeNode::new("a", "A")
                .child(TreeNode::new("a1", "A1"))
                .child(TreeNode::new("a2", "A2").disabled(true))
                .child(TreeNode::new("a3", "A3")),
        )
        .node(TreeNode::new("b", "B").folder())
        .node(TreeNode::new("c", "C"))
}

/// Rows are 28 tall.
fn node_y(row: usize) -> f32 {
    20.0 + 28.0 * row as f32 + 14.0
}

#[gpui::test]
fn tree_keyboard_opens_moves_and_skips_disabled(app: &mut TestAppContext) {
    let (picked, toggled) = (Log::default(), Log::default());
    let (p, t) = (picked.clone(), toggled.clone());
    let cx = show(app, move || {
        let t = t.clone();
        org("t")
            .on_select(note(&p))
            .on_toggle(move |(id, open), _, _| t.borrow_mut().push(format!("{id} {open}")))
    });
    click(cx, 100.0, node_y(0));
    assert_eq!(last(&toggled), "a true");
    keys(cx, "right");
    assert_eq!(last(&picked), "a1");
    keys(cx, "down");
    assert_eq!(last(&picked), "a3");
    keys(cx, "left left");
    assert_eq!(last(&picked), "a");
    assert_eq!(last(&toggled), "a false");
    keys(cx, "end");
    assert_eq!(last(&picked), "c");
}

#[gpui::test]
fn tree_selects_several(app: &mut TestAppContext) {
    let selected = Log::default();
    let s = selected.clone();
    let cx = show(app, move || {
        org("t").multiple().expanded(["a"]).on_selection(note_all(&s))
    });
    click(cx, 100.0, node_y(1));
    let toggle = cx.update(|_, cx| Modifiers::secondary_key(cx));
    cx.simulate_click(point(px(100.0), px(node_y(3))), toggle);
    settle(cx);
    assert_eq!(last(&selected), "a1,a3");
    // A range skips the disabled node.
    click(cx, 100.0, node_y(1));
    cx.simulate_click(point(px(100.0), px(node_y(5))), Modifiers::shift());
    settle(cx);
    assert_eq!(last(&selected), "a1,a3,b,c");
    keys(cx, "space");
    assert_eq!(last(&selected), "a1,a3,b");
}

#[gpui::test]
fn tree_disabled_node_is_silent_and_held_open_stays(app: &mut TestAppContext) {
    let (picked, toggled) = (Log::default(), Log::default());
    let (p, t) = (picked.clone(), toggled.clone());
    let cx = show(app, move || {
        let t = t.clone();
        org("t")
            .open(["a"])
            .on_select(note(&p))
            .on_toggle(move |(id, open), _, _| t.borrow_mut().push(format!("{id} {open}")))
    });
    click(cx, 100.0, node_y(2));
    assert!(picked.borrow().is_empty());
    // The app did not change what is open, so A stays open and asks again.
    click(cx, 100.0, node_y(0));
    click(cx, 100.0, node_y(0));
    assert_eq!(*toggled.borrow(), ["a false", "a false"]);
}

#[gpui::test]
fn large_tree_scrolls_to_the_cursor(app: &mut TestAppContext) {
    let picked = Log::default();
    let p = picked.clone();
    let drawn = Rc::new(Counter::new(0));
    let d = drawn.clone();
    let cx = show(app, move || {
        let d = d.clone();
        let mut tree = Tree::new("t")
            .height(280.0)
            .on_select(note(&p))
            .render_row(move |node, _, _, _| {
                d.set(d.get() + 1);
                div().child(node.label().clone())
            });
        for i in 0..5_000 {
            tree = tree.node(TreeNode::new(format!("{i}"), format!("Node {i}")));
        }
        tree
    });
    assert!(drawn.get() < 500, "drew {}", drawn.get());
    click(cx, 100.0, node_y(0));
    keys(cx, "end");
    assert_eq!(last(&picked), "4999");
    // The last row is now at the bottom of the box.
    click(cx, 100.0, 20.0 + 280.0 - 42.0);
    assert_eq!(last(&picked), "4998");
}

#[gpui::test]
fn tree_menu_and_empty_folder(app: &mut TestAppContext) {
    let chosen = Log::default();
    let c = chosen.clone();
    let cx = show(app, move || {
        let c = c.clone();
        FileTree::new("f").paths(["notes.txt", "empty/"]).tree(move |t| {
            t.context_menu(move |id, _, _| {
                let (c, id) = (c.clone(), id.clone());
                vec![MenuItem::new("Pick").on_select(move |_, _| c.borrow_mut().push(id.to_string()))]
            })
        })
    });
    // The empty folder sorts before the file.
    let done = (0..60).step_by(4).any(|dy| {
        keys(cx, "escape");
        right_click(cx, 100.0, node_y(0));
        click(cx, 130.0, node_y(0) + dy as f32);
        !chosen.borrow().is_empty()
    });
    assert!(done);
    assert_eq!(last(&chosen), "empty");
}

// ---------------------------------------------------------------- VirtualList

#[gpui::test]
fn virtual_list_of_uneven_rows_follows_its_end(app: &mut TestAppContext) {
    let count = Rc::new(Counter::new(1_000));
    let seen = Rc::new(RefCell::new(Vec::new()));
    let (c, s) = (count.clone(), seen.clone());
    let cx = show(app, move || {
        let s = s.clone();
        VirtualList::new("v", c.get(), move |ix, _, _| {
            s.borrow_mut().push(ix);
            div().child(format!("{ix}"))
        })
        .item_sizes(|ix| if ix % 2 == 0 { 20.0 } else { 40.0 })
        .follow_end()
        .height(200.0)
    });
    assert!(seen.borrow().contains(&999));
    assert!(seen.borrow().len() < 500);
    seen.borrow_mut().clear();
    count.set(1_010);
    settle(cx);
    assert!(seen.borrow().contains(&1_009));
}

#[gpui::test]
fn virtual_list_runs_sideways(app: &mut TestAppContext) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let s = seen.clone();
    show(app, move || {
        let s = s.clone();
        VirtualList::new("v", 10_000, move |ix, _, _| {
            s.borrow_mut().push(ix);
            div().child(format!("{ix}"))
        })
        .horizontal()
        .height(60.0)
    });
    // 660 wide at 120 an item: the first handful only.
    assert!(seen.borrow().contains(&4));
    assert!(!seen.borrow().contains(&40));
}

// ---------------------------------------------------------------- Charts

#[gpui::test]
fn chart_formats_the_fixed_axis(app: &mut TestAppContext) {
    let said = Rc::new(RefCell::new(Vec::new()));
    let s = said.clone();
    show(app, move || {
        let s = s.clone();
        LineChart::new("c")
            .labels(["a", "b"])
            .series(Series::new("s", [1.0, 2.0]))
            .y_domain(0.0, 100.0)
            .ticks(5)
            .reference_line(50.0, "half")
            .format(move |v| {
                s.borrow_mut().push(v.round() as i32);
                format!("{v}")
            })
    });
    for tick in [0, 20, 40, 60, 80, 100] {
        assert!(said.borrow().contains(&tick), "no tick {tick}");
    }
}

#[gpui::test]
fn horizontal_bars_give_their_own_tooltip_and_colours(app: &mut TestAppContext) {
    let tipped = Rc::new(RefCell::new(Vec::new()));
    let coloured = Rc::new(Counter::new(0));
    let (t, c) = (tipped.clone(), coloured.clone());
    let cx = show(app, move || {
        let (t, c) = (t.clone(), c.clone());
        BarChart::new("c")
            .horizontal()
            .height(200.0)
            .labels(["a", "b"])
            .series(Series::new("s", [1.0, 2.0]))
            .color_by(move |_, _, _| {
                c.set(c.get() + 1);
                None
            })
            .tooltip_content(move |row, _, _| {
                t.borrow_mut().push(row);
                div().child("tip")
            })
    });
    assert!(coloured.get() > 0);
    // The lower half is the second row.
    cx.simulate_mouse_move(point(px(400.0), px(170.0)), None, Modifiers::none());
    settle(cx);
    assert_eq!(tipped.borrow().last(), Some(&1));
}

#[gpui::test]
fn half_donut_reports_the_slice_clicked(app: &mut TestAppContext) {
    let picked = Rc::new(RefCell::new(Vec::new()));
    let p = picked.clone();
    let cx = show(app, move || {
        let p = p.clone();
        DonutChart::new("d")
            .slice("left", 1.0)
            .slice("right", 1.0)
            .start_angle(-90.0)
            .sweep(180.0)
            .diameter(200.0)
            .legend(false)
            .on_select(move |i, _, _| p.borrow_mut().push(*i))
    });
    let hit = |cx: &mut VisualTestContext, x: f32, y: f32| {
        let at = point(px(x), px(y));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        settle(cx);
        click(cx, x, y);
    };
    // The ring is centred on (120, 120); only its upper half is filled.
    hit(cx, 65.0, 65.0);
    hit(cx, 175.0, 65.0);
    hit(cx, 120.0, 200.0);
    assert_eq!(*picked.borrow(), [0, 1]);
}

#[gpui::test]
fn sankey_draws(app: &mut TestAppContext) {
    show(app, || {
        SankeyDiagram::new("s")
            .link("a", "b", 2.0)
            .link("b", "c", 1.0)
            .link("a", "a", 1.0)
            .format(|v| format!("{v}"))
    });
}
