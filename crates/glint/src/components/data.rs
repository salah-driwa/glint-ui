//! Tables, lists, trees, small data marks, code views and draggable collections.

use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnimationExt as _, ClickEvent, ClipboardItem, DragMoveEvent, HighlightStyle, ImageSource, KeyDownEvent,
    MouseDownEvent, ObjectFit, Render, ScrollStrategy, StyledText, UniformListScrollHandle, img, prelude::*,
    uniform_list,
};
use gpui_kit::component::{h_virtual_list, scroll::Scrollbar as KitScrollbar, v_virtual_list};

/// Scrolls a [`VirtualList`] from code: `scroll_to_item` and `scroll_to_bottom`.
pub use gpui_kit::component::VirtualListScrollHandle as VirtualHandle;

use crate::components::button::{Button, ButtonVariant, Size};
use crate::components::layout::{
    Card, CardVariant, Collapsible, appear, arrive, arrived, pop_icon, scroll_box,
};
use crate::components::overlays::{MenuAnchor, MenuItem, menu};
use crate::input::{Input, text_state};
use crate::prelude::*;
use crate::reveal::{Motion, defaults, on_view};
use crate::scroll::{Scrollbar, ScrollbarStyle};
use crate::state::{Handler, keyed, sub_id, update};

pub(crate) type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>;

/// The little square used for row selection.
pub(crate) fn tick(on: bool, partial: bool, t: &Theme) -> gpui::Div {
    let filled = on || partial;
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(16.0))
        .rounded(px(4.0))
        .border_1()
        .border_color(if filled { t.accent } else { t.border_strong })
        .when(filled, |d| {
            d.bg(t.accent).child(
                Icon::new(if on { "check" } else { "minus" })
                    .size(11.0)
                    .color(t.accent_fg),
            )
        })
}

/// How tightly rows are packed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Density {
    Compact,
    #[default]
    Cozy,
    Comfortable,
}

impl Density {
    pub(crate) fn pick(self, compact: f32, cozy: f32, comfortable: f32) -> f32 {
        match self {
            Density::Compact => compact,
            Density::Cozy => cozy,
            Density::Comfortable => comfortable,
        }
    }
}

// ---------------------------------------------------------------- Table and DataTable

/// Which side of a column its values sit on.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ColumnAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// A column of a [`Table`] or a [`DataGrid`](crate::components::datatable::DataGrid).
#[derive(Clone, PartialEq)]
pub struct Column {
    pub(crate) title: SharedString,
    pub(crate) width: Option<f32>,
    pub(crate) align: ColumnAlign,
    pub(crate) sortable: bool,
    pub(crate) key: Option<SharedString>,
    pub(crate) frozen: bool,
    pub(crate) resizable: bool,
    pub(crate) movable: bool,
    pub(crate) min_width: f32,
    pub(crate) max_width: f32,
}

impl Column {
    /// A column headed `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Column {
            title: title.into(),
            width: None,
            align: ColumnAlign::Left,
            sortable: false,
            key: None,
            frozen: false,
            resizable: true,
            movable: true,
            min_width: 40.0,
            max_width: 1200.0,
        }
    }

    /// The name a data source and sort events know this column by; the title if not set.
    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// The key, or the title without one.
    pub fn name(&self) -> &SharedString {
        self.key.as_ref().unwrap_or(&self.title)
    }

    /// Keep this column at the left while the others scroll sideways (`DataGrid` only).
    pub fn frozen(mut self) -> Self {
        self.frozen = true;
        self
    }

    /// Whether its right edge can be dragged (`DataGrid` only; on by default).
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Whether it can be dragged to another place (`DataGrid` only; on by default).
    pub fn movable(mut self, movable: bool) -> Self {
        self.movable = movable;
        self
    }

    /// The narrowest and widest a drag can make it (`DataGrid` only).
    pub fn limits(mut self, min: f32, max: f32) -> Self {
        self.min_width = min;
        self.max_width = max.max(min);
        self
    }

    /// A fixed width; without one the column shares what is left.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Which side the values sit on.
    pub fn align(mut self, align: ColumnAlign) -> Self {
        self.align = align;
        self
    }

    /// Let a click on the header sort by this column.
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    fn cell(&self) -> gpui::Div {
        div()
            .flex()
            .items_center()
            .gap_1()
            .px_3()
            .overflow_hidden()
            .map(|d| match self.width {
                Some(w) => d.w(px(w)).flex_none(),
                None => d.flex_1().min_w_0(),
            })
            .map(|d| match self.align {
                ColumnAlign::Left => d,
                ColumnAlign::Center => d.justify_center(),
                ColumnAlign::Right => d.justify_end(),
            })
    }
}

/// One table value: what is shown, and what it sorts and filters by.
#[derive(Clone)]
pub struct Cell {
    pub(crate) text: SharedString,
    pub(crate) number: Option<f64>,
    pub(crate) draw: Option<Draw>,
}

impl Cell {
    /// What it sorts, filters and exports by.
    pub fn text(&self) -> &SharedString {
        &self.text
    }

    /// Order of two cells: by number when both have one, else by text ignoring case.
    pub(crate) fn order(&self, other: &Cell) -> std::cmp::Ordering {
        match (self.number, other.number) {
            (Some(a), Some(b)) => a.total_cmp(&b),
            _ => self.text.to_lowercase().cmp(&other.text.to_lowercase()),
        }
    }

    /// Sort by this number instead of by the text: a custom cell that shows a bar or a badge
    /// still orders by its value.
    pub fn sort_key(mut self, key: f64) -> Self {
        self.number = Some(key);
        self
    }

    /// An element of your own, sorted and filtered as `text`. Add [`Cell::sort_key`] to sort
    /// by a number.
    pub fn custom<E: IntoElement + 'static>(
        text: impl Into<SharedString>,
        f: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Cell {
            text: text.into(),
            number: None,
            draw: Some(Rc::new(move |window: &mut Window, cx: &mut App| {
                f(window, cx).into_any_element()
            })),
        }
    }
}

impl From<&str> for Cell {
    fn from(text: &str) -> Self {
        Cell {
            text: text.to_string().into(),
            number: None,
            draw: None,
        }
    }
}

impl From<String> for Cell {
    fn from(text: String) -> Self {
        Cell {
            text: text.into(),
            number: None,
            draw: None,
        }
    }
}

impl From<f64> for Cell {
    fn from(n: f64) -> Self {
        Cell {
            text: n.to_string().into(),
            number: Some(n),
            draw: None,
        }
    }
}

struct TableState {
    /// Column index and whether ascending.
    sort: Option<(usize, bool)>,
    selected: BTreeSet<usize>,
    page: usize,
    query: String,
    /// Bumped on sort and page changes so rows animate in again.
    version: usize,
}

/// Sortable, selectable rows under a header that stays put.
#[derive(IntoElement)]
pub struct Table {
    id: ElementId,
    columns: Vec<Column>,
    rows: Vec<Vec<Cell>>,
    selectable: bool,
    max_height: Option<f32>,
    filterable: bool,
    page_size: Option<usize>,
    on_select: Option<ValueHandler<Vec<usize>>>,
    striped: bool,
    bordered: bool,
    hover: bool,
    density: Density,
    radius: Option<f32>,
    scrollbar: ScrollbarStyle,
    motion: Option<Motion>,
}

impl Table {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Table {
            id: id.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            selectable: false,
            max_height: None,
            filterable: false,
            page_size: None,
            on_select: None,
            striped: false,
            bordered: false,
            hover: true,
            density: Density::Cozy,
            radius: None,
            scrollbar: ScrollbarStyle::default(),
            motion: None,
        }
    }

    /// Tint every other row.
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Lines between columns too.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Light up the row under the pointer.
    pub fn hover(mut self, hover: bool) -> Self {
        self.hover = hover;
        self
    }

    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn scrollbar(mut self, style: ScrollbarStyle) -> Self {
        self.scrollbar = style;
        self
    }

    /// How rows arrive.
    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn column(mut self, column: Column) -> Self {
        self.columns.push(column);
        self
    }

    pub fn row(mut self, cells: impl IntoIterator<Item = Cell>) -> Self {
        self.rows.push(cells.into_iter().collect());
        self
    }

    pub fn selectable(mut self) -> Self {
        self.selectable = true;
        self
    }

    /// Rows scroll beneath the header once they are taller than this.
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height);
        self
    }

    pub fn filterable(mut self) -> Self {
        self.filterable = true;
        self
    }

    pub fn page_size(mut self, size: usize) -> Self {
        self.page_size = Some(size.max(1));
        self
    }

    /// Called with the positions, as added, of the selected rows.
    pub fn on_select(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

/// A [`Table`] with a filter box and pages.
pub struct DataTable;

impl DataTable {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(id: impl Into<ElementId>) -> Table {
        Table::new(id).filterable().page_size(8)
    }
}

impl RenderOnce for Table {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let state = keyed(sub_id(&self.id, "table"), window, cx, || TableState {
            sort: None,
            selected: BTreeSet::new(),
            page: 0,
            query: String::new(),
            version: 0,
        });
        let search = self
            .filterable
            .then(|| text_state(sub_id(&self.id, "filter"), "Filter rows", window, cx));
        let query = search
            .as_ref()
            .map(|s| s.read(cx).value().to_lowercase())
            .unwrap_or_default();
        if state.read(cx).query != query {
            let query = query.clone();
            state.update(cx, |s, _| {
                s.query = query;
                s.page = 0;
                s.version += 1;
            });
        }

        let (sort, selected, page, version) = {
            let s = state.read(cx);
            (s.sort, s.selected.clone(), s.page, s.version)
        };

        let mut order: Vec<usize> = (0..self.rows.len())
            .filter(|&ix| {
                query.is_empty()
                    || self.rows[ix]
                        .iter()
                        .any(|c| c.text.to_lowercase().contains(&query))
            })
            .collect();
        if let Some((col, ascending)) = sort {
            order.sort_by(|&a, &b| {
                let (a, b) = (self.rows[a].get(col), self.rows[b].get(col));
                let ord = match (a, b) {
                    (Some(a), Some(b)) => match (a.number, b.number) {
                        (Some(a), Some(b)) => a.total_cmp(&b),
                        _ => a.text.to_lowercase().cmp(&b.text.to_lowercase()),
                    },
                    _ => std::cmp::Ordering::Equal,
                };
                if ascending { ord } else { ord.reverse() }
            });
        }
        let total = order.len();
        let size = self.page_size.unwrap_or(total.max(1));
        let pages = total.div_ceil(size).max(1);
        let page = page.min(pages - 1);
        let shown: Vec<usize> = order.iter().copied().skip(page * size).take(size).collect();

        let on_select = self.on_select;
        let all = !order.is_empty() && order.iter().all(|ix| selected.contains(ix));
        let some = !all && order.iter().any(|ix| selected.contains(ix));

        let mut header = div()
            .flex()
            .flex_none()
            .h(px(self.density.pick(28.0, 36.0, 44.0)))
            .bg(t.surface_raised)
            .border_b_1()
            .border_color(t.border)
            .text_size(px(12.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(t.fg_muted);
        if self.selectable {
            let state = state.clone();
            let on_select = on_select.clone();
            let order = order.clone();
            header = header.child(
                div()
                    .id(sub_id(&self.id, "all"))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .w(px(40.0))
                    .cursor_pointer()
                    .child(tick(all, some, &t))
                    .on_click(move |_, window, cx| {
                        update(&state, cx, |s| {
                            for ix in &order {
                                if all {
                                    s.selected.remove(ix);
                                } else {
                                    s.selected.insert(*ix);
                                }
                            }
                        });
                        if let Some(f) = &on_select {
                            let list: Vec<usize> = state.read(cx).selected.iter().copied().collect();
                            f(&list, window, cx);
                        }
                    }),
            );
        }
        for (col, column) in self.columns.iter().enumerate() {
            let active = sort.filter(|s| s.0 == col).map(|s| s.1);
            let state = state.clone();
            let sortable = column.sortable;
            header = header.child(
                column
                    .cell()
                    .when(self.bordered && col + 1 < self.columns.len(), |d| {
                        d.border_r_1().border_color(t.border)
                    })
                    .id(sub_id(&self.id, format!("head-{col}")))
                    .child(column.title.clone())
                    .when(sortable, |d| {
                        let icon = match active {
                            Some(true) => "arrow-up",
                            Some(false) => "arrow-down",
                            None => "chevrons-up-down",
                        };
                        let color = if active.is_some() { t.accent } else { t.fg_subtle };
                        d.cursor_pointer()
                            .hover(|s| s.text_color(t.fg))
                            .child(Icon::new(icon).size(12.0).color(color))
                            .on_click(move |_, _, cx| {
                                update(&state, cx, |s| {
                                    s.sort = match s.sort {
                                        Some((c, true)) if c == col => Some((col, false)),
                                        Some((c, false)) if c == col => None,
                                        _ => Some((col, true)),
                                    };
                                    s.version += 1;
                                })
                            })
                    }),
            );
        }

        let row_height = self.density.pick(30.0, 40.0, 52.0);
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let count = shown.len();
        let mut body = div().flex().flex_col();
        for (at, &ix) in shown.iter().enumerate() {
            let on = selected.contains(&ix);
            let mut row = div()
                .id(sub_id(&self.id, format!("row-{ix}")))
                .relative()
                .flex()
                .flex_none()
                .min_h(px(row_height))
                .border_b_1()
                .border_color(t.border)
                .when(on, |d| d.bg(t.soft(Tone::Accent)))
                .when(!on && self.striped && at % 2 == 1, |d| {
                    d.bg(t.surface_raised.opacity(0.55))
                })
                .when(!on && self.hover, |d| d.hover(|s| s.bg(t.surface_raised)));
            if self.selectable {
                let state = state.clone();
                let on_select = on_select.clone();
                row = row
                    .cursor_pointer()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .w(px(40.0))
                            .child(tick(on, false, &t)),
                    )
                    .on_click(move |_, window, cx| {
                        update(&state, cx, |s| {
                            if !s.selected.remove(&ix) {
                                s.selected.insert(ix);
                            }
                        });
                        if let Some(f) = &on_select {
                            let list: Vec<usize> = state.read(cx).selected.iter().copied().collect();
                            f(&list, window, cx);
                        }
                    });
            }
            for (col, column) in self.columns.iter().enumerate() {
                let cell = self.rows[ix].get(col);
                let edge = self.bordered && col + 1 < self.columns.len();
                row = row.child(
                    column
                        .cell()
                        .when(edge, |d| d.border_r_1().border_color(t.border))
                        .when_some(cell, |d, cell| match &cell.draw {
                            Some(draw) => d.child(draw(window, cx)),
                            None => d.child(div().truncate().child(cell.text.clone())),
                        }),
                );
            }
            body = body.child(arrive(&view, how, format!("in-{ix}-{version}"), at, count, row));
        }
        if shown.is_empty() {
            body = body.child(
                div()
                    .flex()
                    .justify_center()
                    .py_6()
                    .text_color(t.fg_subtle)
                    .child("Nothing to show"),
            );
        }

        let pager = self.page_size.map(|_| {
            let back = state.clone();
            let next = state.clone();
            div()
                .flex()
                .items_center()
                .justify_between()
                .px_3()
                .py_2()
                .text_size(px(12.0))
                .text_color(t.fg_muted)
                .child(format!("{total} rows, {} selected", selected.len()))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            Button::new(sub_id(&self.id, "prev"))
                                .icon("chevron-left")
                                .variant(ButtonVariant::Ghost)
                                .size(Size::Sm)
                                .disabled(page == 0)
                                .on_click(move |_, _, cx| {
                                    update(&back, cx, |s| {
                                        s.page = page.saturating_sub(1);
                                        s.version += 1;
                                    })
                                }),
                        )
                        .child(format!("Page {} of {pages}", page + 1))
                        .child(
                            Button::new(sub_id(&self.id, "next"))
                                .icon("chevron-right")
                                .variant(ButtonVariant::Ghost)
                                .size(Size::Sm)
                                .disabled(page + 1 >= pages)
                                .on_click(move |_, _, cx| {
                                    update(&next, cx, |s| {
                                        s.page = page + 1;
                                        s.version += 1;
                                    })
                                }),
                        ),
                )
        });

        let rows = div().id(sub_id(&self.id, "body")).child(body);
        let rows = scroll_box(&self.id, self.max_height, self.scrollbar, rows, window, cx);

        div()
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .overflow_hidden()
            .rounded(px(self.radius.unwrap_or(t.radius)))
            .border_1()
            .border_color(t.border)
            .bg(t.surface)
            .child(view.probe())
            .when_some(search, |d, search| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_3()
                        .py_1()
                        .border_b_1()
                        .border_color(t.border)
                        .child(Icon::new("search").size(14.0).color(t.fg_subtle))
                        .child(
                            div()
                                .flex_1()
                                .child(Input::new(&search).appearance(false).bordered(false)),
                        ),
                )
            })
            .child(header)
            .child(rows)
            .when_some(pager, |d, pager| d.child(pager))
    }
}

// ---------------------------------------------------------------- VirtualList

type DrawItem = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement + 'static>;

struct VirtualState {
    handle: UniformListScrollHandle,
    jumped: Option<usize>,
    /// For lists whose items are sized one by one.
    sized: VirtualHandle,
    /// Item count last seen, for following the end.
    seen: usize,
}

/// The entity `gpui-component`'s virtual list asks for items through; never drawn.
struct VirtualView;

impl Render for VirtualView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}

/// Draws only the rows in view, so it can hold any number. Rows are the same height unless
/// sizes are given with [`VirtualList::item_sizes`].
#[derive(IntoElement)]
pub struct VirtualList {
    id: ElementId,
    count: usize,
    height: f32,
    scroll_to: Option<usize>,
    bordered: bool,
    radius: Option<f32>,
    scrollbar: ScrollbarStyle,
    motion: Option<Motion>,
    item: DrawItem,
    sizes: Option<Rc<dyn Fn(usize) -> f32>>,
    horizontal: bool,
    handle: Option<VirtualHandle>,
    follow_end: bool,
}

impl VirtualList {
    /// `count` items, each drawn by `item` when it comes into view.
    pub fn new<E: IntoElement + 'static>(
        id: impl Into<ElementId>,
        count: usize,
        item: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        VirtualList {
            id: id.into(),
            count,
            height: 240.0,
            scroll_to: None,
            bordered: true,
            radius: None,
            scrollbar: ScrollbarStyle::default(),
            motion: None,
            item: Rc::new(move |ix, window: &mut Window, cx: &mut App| {
                item(ix, window, cx).into_any_element()
            }),
            sizes: None,
            horizontal: false,
            handle: None,
            follow_end: false,
        }
    }

    /// Give every item its own height (width when [`VirtualList::horizontal`]).
    pub fn item_sizes(mut self, size: impl Fn(usize) -> f32 + 'static) -> Self {
        self.sizes = Some(Rc::new(size));
        self
    }

    /// Lay the items side by side and scroll sideways. They are 120 wide unless
    /// [`VirtualList::item_sizes`] says otherwise.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// Use your own handle to scroll from code. Items are then 30 tall unless
    /// [`VirtualList::item_sizes`] says otherwise.
    pub fn handle(mut self, handle: &VirtualHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }

    /// Start at the end and go there again whenever items are added, as a log does. Items are
    /// 30 tall unless [`VirtualList::item_sizes`] says otherwise.
    pub fn follow_end(mut self) -> Self {
        self.follow_end = true;
        self
    }

    /// Height of the list.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// A frame around the list (on by default).
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Corner radius of the frame.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// How the scrollbar looks (vertical lists).
    pub fn scrollbar(mut self, style: ScrollbarStyle) -> Self {
        self.scrollbar = style;
        self
    }

    /// How the list as a whole arrives; rows are drawn as they scroll in, so they do not.
    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    /// Scroll to this row whenever the value changes.
    pub fn scroll_to(mut self, ix: usize) -> Self {
        self.scroll_to = Some(ix);
        self
    }
}

impl RenderOnce for VirtualList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let state = keyed(sub_id(&self.id, "virtual"), window, cx, || VirtualState {
            handle: UniformListScrollHandle::new(),
            jumped: None,
            sized: VirtualHandle::new(),
            seen: 0,
        });
        let handle = state.read(cx).handle.clone();
        let sized = self.horizontal || self.sizes.is_some() || self.handle.is_some() || self.follow_end;
        let own = self.handle.unwrap_or_else(|| state.read(cx).sized.clone());
        if self.follow_end && state.read(cx).seen != self.count {
            if self.count > state.read(cx).seen {
                own.scroll_to_bottom();
            }
            let count = self.count;
            state.update(cx, |s, _| s.seen = count);
        }
        if state.read(cx).jumped != self.scroll_to {
            if let Some(ix) = self.scroll_to {
                if sized {
                    own.scroll_to_item(ix, ScrollStrategy::Top);
                } else {
                    handle.scroll_to_item(ix, ScrollStrategy::Top);
                }
            }
            let to = self.scroll_to;
            state.update(cx, |s, _| s.jumped = to);
        }
        let item = self.item;
        let scroll = if sized {
            own.base_handle().clone()
        } else {
            handle.0.borrow().base_handle.clone()
        };
        let horizontal = self.horizontal;
        let appear_id = sub_id(&self.id, "appear");
        let bar = if horizontal {
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .child(KitScrollbar::horizontal(&own))
                .into_any_element()
        } else {
            Scrollbar::new(sub_id(&self.id, "scrollbar"), &scroll)
                .style(self.scrollbar)
                .into_any_element()
        };
        let list = if sized {
            let per = self.sizes.unwrap_or_else(|| {
                let each = if horizontal { 120.0 } else { 30.0 };
                Rc::new(move |_| each)
            });
            let sizes: Rc<Vec<gpui::Size<Pixels>>> = Rc::new(
                (0..self.count)
                    .map(|ix| {
                        let v = px(per(ix));
                        if horizontal { size(v, px(0.0)) } else { size(px(0.0), v) }
                    })
                    .collect(),
            );
            let drawn = sizes.clone();
            let view = keyed(sub_id(&self.id, "view"), window, cx, || VirtualView);
            let draw = move |_: &mut VirtualView,
                             range: std::ops::Range<usize>,
                             window: &mut Window,
                             cx: &mut Context<VirtualView>| {
                range
                    .map(|ix| {
                        div()
                            .map(|d| {
                                if horizontal {
                                    d.h_full().w(drawn[ix].width)
                                } else {
                                    d.w_full().h(drawn[ix].height)
                                }
                            })
                            .child(item(ix, window, cx))
                    })
                    .collect::<Vec<_>>()
            };
            let list = if horizontal {
                h_virtual_list(view, self.id, sizes, draw)
            } else {
                v_virtual_list(view, self.id, sizes, draw)
            };
            list.track_scroll(&own)
                .w_full()
                .h(px(self.height))
                .into_any_element()
        } else {
            uniform_list(self.id.clone(), self.count, move |range, window, cx| {
                range.map(|ix| item(ix, window, cx)).collect::<Vec<_>>()
            })
            .track_scroll(&handle)
            .w_full()
            .h(px(self.height))
            .into_any_element()
        };
        let arrival = appear(appear_id, self.motion, 0, 1);
        let frame = div()
            .relative()
            .flex_none()
            .w_full()
            .rounded(px(self.radius.unwrap_or(t.radius)))
            .when(self.bordered, |d| d.border_1().border_color(t.border))
            .bg(t.surface)
            .child(list)
            .child(bar);
        arrival.child(frame)
    }
}

// ---------------------------------------------------------------- Tree and FileTree

/// One node of a [`Tree`].
#[derive(Clone)]
pub struct TreeNode {
    id: SharedString,
    label: SharedString,
    icon: Option<SharedString>,
    detail: Option<SharedString>,
    children: Vec<TreeNode>,
    folder: bool,
    disabled: bool,
}

impl TreeNode {
    /// A node known by `id` in events, showing `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        TreeNode {
            id: id.into(),
            label: label.into(),
            icon: None,
            detail: None,
            children: Vec::new(),
            folder: false,
            disabled: false,
        }
    }

    /// An icon before the label; `"folder"` opens when the node does.
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Small text at the end of the row.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Put a node inside this one.
    pub fn child(mut self, child: TreeNode) -> Self {
        self.children.push(child);
        self
    }

    /// A branch even with nothing in it: an empty folder.
    pub fn folder(mut self) -> Self {
        self.folder = true;
        self
    }

    /// Shown faded; cannot be picked, opened or closed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The id.
    pub fn id(&self) -> &SharedString {
        &self.id
    }

    /// The label.
    pub fn label(&self) -> &SharedString {
        &self.label
    }

    fn branch(&self) -> bool {
        self.folder || !self.children.is_empty()
    }

    /// The node without what is inside it.
    fn leaf_copy(&self) -> TreeNode {
        TreeNode {
            id: self.id.clone(),
            label: self.label.clone(),
            icon: self.icon.clone(),
            detail: self.detail.clone(),
            children: Vec::new(),
            folder: self.branch(),
            disabled: self.disabled,
        }
    }
}

/// How a row of a [`Tree`] stands, for [`Tree::render_row`].
#[derive(Clone, Copy, Debug)]
pub struct TreeRowState {
    /// 0 at the top.
    pub depth: usize,
    pub branch: bool,
    pub open: bool,
    pub selected: bool,
    pub disabled: bool,
}

/// A row on show.
#[derive(Clone)]
struct Flat {
    node: TreeNode,
    depth: usize,
    parent: Option<usize>,
}

fn flatten(
    nodes: &[TreeNode],
    open: &HashSet<SharedString>,
    depth: usize,
    parent: Option<usize>,
    out: &mut Vec<Flat>,
) {
    for node in nodes {
        let at = out.len();
        out.push(Flat {
            node: node.leaf_copy(),
            depth,
            parent,
        });
        if node.branch() && open.contains(&node.id) {
            flatten(&node.children, open, depth + 1, Some(at), out);
        }
    }
}

struct TreeState {
    open: HashSet<SharedString>,
    selected: BTreeSet<SharedString>,
    /// Where the keyboard is, and where a shift selection started.
    cursor: Option<SharedString>,
    anchor: Option<SharedString>,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    menu: (bool, Point<Pixels>, Rc<Vec<MenuItem>>),
}

type TreeMenus = Rc<dyn Fn(&SharedString, &mut Window, &mut App) -> Vec<MenuItem>>;
type TreeRowDraw = Rc<dyn Fn(&TreeNode, TreeRowState, &mut Window, &mut App) -> AnyElement>;

#[derive(Default)]
struct TreeEvents {
    on_select: Option<ValueHandler<SharedString>>,
    on_selection: Option<ValueHandler<Vec<SharedString>>>,
    on_toggle: Option<ValueHandler<(SharedString, bool)>>,
    menus: Option<TreeMenus>,
    draw: Option<TreeRowDraw>,
}

/// Nested rows that unfold.
///
/// Up and Down move, Right opens or steps in, Left closes or steps out, Enter opens and
/// reports, Home and End jump. With [`Tree::multiple`], Ctrl or Shift click and Shift with
/// the arrows select several, and Space ticks one.
#[derive(IntoElement)]
pub struct Tree {
    id: ElementId,
    nodes: Vec<TreeNode>,
    expanded: Vec<SharedString>,
    open: Option<HashSet<SharedString>>,
    selected: Option<BTreeSet<SharedString>>,
    multiple: bool,
    height: Option<f32>,
    events: TreeEvents,
    density: Density,
    motion: Option<Motion>,
}

impl Tree {
    /// An empty tree.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Tree {
            id: id.into(),
            nodes: Vec::new(),
            expanded: Vec::new(),
            open: None,
            selected: None,
            multiple: false,
            height: None,
            events: TreeEvents::default(),
            density: Density::Cozy,
            motion: None,
        }
    }

    /// Row height.
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// How the top rows arrive.
    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    /// Add a top node.
    pub fn node(mut self, node: TreeNode) -> Self {
        self.nodes.push(node);
        self
    }

    /// Node ids open at first.
    pub fn expanded<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self {
        self.expanded = ids.into_iter().map(Into::into).collect();
        self
    }

    /// Hold the open nodes yourself; change them from [`Tree::on_toggle`].
    pub fn open<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self {
        self.open = Some(ids.into_iter().map(Into::into).collect());
        self
    }

    /// Called with a node's id and whether the user opened it.
    pub fn on_toggle(
        mut self,
        f: impl Fn(&(SharedString, bool), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.events.on_toggle = Some(Rc::new(f));
        self
    }

    /// Hold the selection yourself; change it from [`Tree::on_selection`].
    pub fn selected<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self {
        self.selected = Some(ids.into_iter().map(Into::into).collect());
        self
    }

    /// Called with every selected id when the selection changes.
    pub fn on_selection(
        mut self,
        f: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.events.on_selection = Some(Rc::new(f));
        self
    }

    /// Allow several nodes to be selected.
    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    /// Scroll inside this height and draw only the rows in view, for very large trees.
    /// Branches then open at once rather than unfolding.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// The rows of the menu opened by right-clicking a node.
    pub fn context_menu(
        mut self,
        f: impl Fn(&SharedString, &mut Window, &mut App) -> Vec<MenuItem> + 'static,
    ) -> Self {
        self.events.menus = Some(Rc::new(f));
        self
    }

    /// Draw what follows the chevron yourself.
    pub fn render_row<E: IntoElement>(
        mut self,
        f: impl Fn(&TreeNode, TreeRowState, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.events.draw = Some(Rc::new(
            move |node: &TreeNode, state, window: &mut Window, cx: &mut App| {
                f(node, state, window, cx).into_any_element()
            },
        ));
        self
    }

    /// Called with the id of the node the user picks.
    pub fn on_select(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.events.on_select = Some(Rc::new(f));
        self
    }
}

struct TreeDraw {
    id: ElementId,
    state: Entity<TreeState>,
    open: HashSet<SharedString>,
    selected: BTreeSet<SharedString>,
    cursor: Option<SharedString>,
    /// The rows on show, in order.
    rows: Vec<Flat>,
    events: TreeEvents,
    multiple: bool,
    open_held: bool,
    selection_held: bool,
    row_height: f32,
}

impl TreeDraw {
    fn set_open(&self, id: &SharedString, open: bool, window: &mut Window, cx: &mut App) {
        if !self.open_held {
            update(&self.state, cx, |s| {
                if open {
                    s.open.insert(id.clone());
                } else {
                    s.open.remove(id);
                }
            });
        }
        if let Some(f) = &self.events.on_toggle {
            f(&(id.clone(), open), window, cx);
        }
        window.refresh();
    }

    fn set_selected(&self, next: BTreeSet<SharedString>, window: &mut Window, cx: &mut App) {
        if next == self.selected {
            return;
        }
        let list: Vec<SharedString> = next.iter().cloned().collect();
        if !self.selection_held {
            update(&self.state, cx, |s| s.selected = next);
        }
        if let Some(f) = &self.events.on_selection {
            f(&list, window, cx);
        }
        window.refresh();
    }

    fn report(&self, id: &SharedString, window: &mut Window, cx: &mut App) {
        if let Some(f) = &self.events.on_select {
            f(id, window, cx);
        }
    }

    /// The enabled rows between the anchor and `to`, ends included.
    fn range(&self, to: usize, cx: &App) -> BTreeSet<SharedString> {
        let anchor = self.state.read(cx).anchor.clone();
        let from = anchor
            .and_then(|a| self.rows.iter().position(|r| r.node.id == a))
            .unwrap_or(to);
        self.rows[from.min(to)..=from.max(to)]
            .iter()
            .filter(|r| !r.node.disabled)
            .map(|r| r.node.id.clone())
            .collect()
    }

    fn set_cursor(&self, id: &SharedString, keep_anchor: bool, cx: &mut App) {
        update(&self.state, cx, |s| {
            s.cursor = Some(id.clone());
            if !keep_anchor || s.anchor.is_none() {
                s.anchor = Some(id.clone());
            }
        });
    }

    fn click(&self, flat: &Flat, e: &ClickEvent, window: &mut Window, cx: &mut App) {
        let id = &flat.node.id;
        let mods = e.modifiers();
        let focus = self.state.read(cx).focus.clone();
        window.focus(&focus, cx);
        let at = self.rows.iter().position(|r| r.node.id == *id);
        if self.multiple && mods.shift {
            self.set_cursor(id, true, cx);
            if let Some(at) = at {
                let next = self.range(at, cx);
                self.set_selected(next, window, cx);
            }
        } else if self.multiple && mods.secondary(cx) {
            self.set_cursor(id, false, cx);
            let mut next = self.selected.clone();
            if !next.remove(id) {
                next.insert(id.clone());
            }
            self.set_selected(next, window, cx);
        } else {
            self.set_cursor(id, false, cx);
            self.set_selected(BTreeSet::from([id.clone()]), window, cx);
            if flat.node.folder {
                self.set_open(id, !self.open.contains(id), window, cx);
            }
        }
        self.report(id, window, cx);
    }

    /// Move to the first enabled row from `from` going `step`.
    fn go(&self, from: isize, step: isize, extend: bool, window: &mut Window, cx: &mut App) {
        let mut at = from;
        while at >= 0 && (at as usize) < self.rows.len() {
            let node = &self.rows[at as usize].node;
            if !node.disabled {
                let id = node.id.clone();
                self.set_cursor(&id, extend, cx);
                self.state
                    .read(cx)
                    .scroll
                    .scroll_to_item(at as usize, ScrollStrategy::Top);
                if self.multiple && extend {
                    let next = self.range(at as usize, cx);
                    self.set_selected(next, window, cx);
                } else if !self.multiple {
                    self.set_selected(BTreeSet::from([id.clone()]), window, cx);
                    self.report(&id, window, cx);
                }
                window.refresh();
                return;
            }
            at += step;
        }
    }

    fn key(&self, e: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        let shift = e.keystroke.modifiers.shift;
        let at = self
            .cursor
            .as_ref()
            .or_else(|| self.selected.iter().next())
            .and_then(|c| self.rows.iter().position(|r| &r.node.id == c));
        let last = self.rows.len() as isize - 1;
        let flat = at.map(|at| &self.rows[at]);
        match (e.keystroke.key.as_str(), at) {
            ("down", at) => self.go(at.map_or(0, |a| a as isize + 1), 1, shift, window, cx),
            ("up", at) => self.go(at.map_or(last, |a| a as isize - 1), -1, shift, window, cx),
            ("home", _) => self.go(0, 1, shift, window, cx),
            ("end", _) => self.go(last, -1, shift, window, cx),
            ("right", Some(at)) => {
                let flat = &self.rows[at];
                if flat.node.folder && !flat.node.disabled {
                    if !self.open.contains(&flat.node.id) {
                        self.set_open(&flat.node.id, true, window, cx);
                    } else if self.rows.get(at + 1).is_some_and(|r| r.parent == Some(at)) {
                        self.go(at as isize + 1, 1, false, window, cx);
                    }
                }
            }
            ("left", Some(at)) => {
                let flat = &self.rows[at];
                if flat.node.folder && !flat.node.disabled && self.open.contains(&flat.node.id) {
                    self.set_open(&flat.node.id, false, window, cx);
                } else if let Some(parent) = flat.parent {
                    self.go(parent as isize, -1, false, window, cx);
                }
            }
            ("enter", Some(_)) | ("space", Some(_)) => {
                let Some(flat) = flat else { return false };
                let id = &flat.node.id;
                if flat.node.disabled {
                    return true;
                }
                if e.keystroke.key == "space" && self.multiple {
                    let mut next = self.selected.clone();
                    if !next.remove(id) {
                        next.insert(id.clone());
                    }
                    self.set_selected(next, window, cx);
                    return true;
                }
                if flat.node.folder {
                    self.set_open(id, !self.open.contains(id), window, cx);
                }
                self.set_selected(BTreeSet::from([id.clone()]), window, cx);
                self.report(id, window, cx);
            }
            _ => return false,
        }
        true
    }

    fn row(self: &Rc<Self>, flat: Flat, window: &mut Window, cx: &mut App) -> gpui::Stateful<gpui::Div> {
        let t = cx.theme().clone();
        let node = &flat.node;
        let branch = node.folder;
        let open = branch && self.open.contains(&node.id);
        let on = self.selected.contains(&node.id);
        let focused = self.state.read(cx).focus.is_focused(window);
        let at_cursor = focused && self.cursor.as_ref() == Some(&node.id) && window.last_input_was_keyboard();
        let disabled = node.disabled;
        let id = sub_id(&self.id, &node.id);

        let icon = node.icon.clone().map(|name| {
            if open && name.as_ref() == "folder" {
                SharedString::from("folder-open")
            } else {
                name
            }
        });
        let chevron = div().w(px(14.0)).flex_none().when(branch, |d| {
            let color = t.fg_subtle;
            d.child(div().with_spring(
                sub_id(&id, "chevron"),
                motion::spring(motion::SNAPPY, if open { 0.25 } else { 0.0 }),
                move |d, v| d.child(Icon::new("chevron-right").size(14.0).color(color).rotate(v)),
            ))
        });
        let row = div()
            .id(id)
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .h(px(self.row_height))
            .px_2()
            .rounded(px(6.0))
            .border_1()
            .border_color(if at_cursor { t.accent } else { t.accent.opacity(0.0) })
            .when(on, |d| d.bg(t.soft(Tone::Accent)))
            .when(disabled, |d| d.opacity(0.45))
            .when(!disabled, |d| d.cursor_pointer())
            .when(!on && !disabled, |d| d.hover(|s| s.bg(t.surface_raised)))
            .child(chevron);
        let row = match &self.events.draw {
            Some(draw) => {
                let state = TreeRowState {
                    depth: flat.depth,
                    branch,
                    open,
                    selected: on,
                    disabled,
                };
                row.child(div().flex_1().min_w_0().child(draw(node, state, window, cx)))
            }
            None => row
                .when_some(icon, |d, name| {
                    let color = if on || open { t.accent } else { t.fg_muted };
                    d.child(Icon::new(name).size(14.0).color(color))
                })
                .child(div().flex_1().min_w_0().truncate().child(node.label.clone()))
                .when_some(node.detail.clone(), |d, detail| {
                    d.child(div().text_size(px(11.0)).text_color(t.fg_subtle).child(detail))
                }),
        };
        if disabled {
            return row;
        }
        let menus = self.events.menus.clone();
        let draw = self.clone();
        let context = self.clone();
        let target = flat.clone();
        row.on_click(move |e, window, cx| draw.click(&target, e, window, cx))
            .when_some(menus, |d, menus| {
                d.on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, window, cx| {
                    let id = &flat.node.id;
                    // A right click on a node outside the selection moves the selection to it.
                    if !context.selected.contains(id) {
                        context.set_cursor(id, false, cx);
                        context.set_selected(BTreeSet::from([id.clone()]), window, cx);
                    }
                    let items = menus(id, window, cx);
                    if !items.is_empty() {
                        let at = e.position;
                        update(&context.state, cx, |s| s.menu = (true, at, Rc::new(items)));
                        window.refresh();
                    }
                })
            })
    }

    /// A row with everything inside it, unfolding.
    fn node(
        self: &Rc<Self>,
        node: &TreeNode,
        depth: usize,
        t: &Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let open = self.open.contains(&node.id);
        let flat = Flat {
            node: node.leaf_copy(),
            depth,
            parent: None,
        };
        let mut out = div().flex().flex_col().flex_none().child(self.row(flat, window, cx));
        if !node.children.is_empty() {
            let children: Vec<AnyElement> = node
                .children
                .iter()
                .map(|c| self.node(c, depth + 1, t, window, cx))
                .collect();
            out = out.child(
                Collapsible::new(sub_id(&sub_id(&self.id, &node.id), "children"))
                    .open(open)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .ml(px(14.0))
                            .pl(px(6.0))
                            .border_l_1()
                            .border_color(t.border)
                            .children(children),
                    ),
            );
        }
        out.into_any_element()
    }
}

impl RenderOnce for Tree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let expanded = self.expanded;
        let focus = cx.focus_handle().tab_stop(true);
        let state = keyed(sub_id(&self.id, "tree"), window, cx, move || TreeState {
            open: expanded.into_iter().collect(),
            selected: BTreeSet::new(),
            cursor: None,
            anchor: None,
            focus,
            scroll: UniformListScrollHandle::new(),
            menu: (false, Point::default(), Rc::default()),
        });
        let draw = {
            let s = state.read(cx);
            let (open_held, selection_held) = (self.open.is_some(), self.selected.is_some());
            let open = self.open.unwrap_or_else(|| s.open.clone());
            let mut rows = Vec::new();
            flatten(&self.nodes, &open, 0, None, &mut rows);
            Rc::new(TreeDraw {
                id: self.id.clone(),
                state: state.clone(),
                open,
                selected: self.selected.unwrap_or_else(|| s.selected.clone()),
                cursor: s.cursor.clone(),
                rows,
                events: self.events,
                multiple: self.multiple,
                open_held,
                selection_held,
                row_height: self.density.pick(24.0, 28.0, 36.0),
            })
        };
        let (focus, scroll, menu_open, menu_at, menu_items) = {
            let s = state.read(cx);
            (s.focus.clone(), s.scroll.clone(), s.menu.0, s.menu.1, s.menu.2.clone())
        };
        let close: Handler = {
            let state = state.clone();
            Rc::new(move |_, cx| update(&state, cx, |s| s.menu.0 = false))
        };
        let popup = menu(
            &self.id,
            menu_open,
            MenuAnchor::At(menu_at),
            Bounds::default(),
            menu_items,
            close,
            None,
            window,
            cx,
        );
        let keys = draw.clone();
        let frame = div()
            .id(sub_id(&self.id, "frame"))
            .track_focus(&focus)
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .on_key_down(move |e: &KeyDownEvent, window, cx| {
                if keys.key(e, window, cx) {
                    cx.stop_propagation();
                }
            });

        if let Some(height) = self.height {
            let bar_handle = scroll.0.borrow().base_handle.clone();
            let listed = draw.clone();
            let list = uniform_list(sub_id(&self.id, "rows"), draw.rows.len(), move |range, window, cx| {
                range
                    .map(|ix| {
                        let flat = listed.rows[ix].clone();
                        let indent = flat.depth as f32 * 20.0;
                        div()
                            .w_full()
                            .pl(px(indent))
                            .child(listed.row(flat, window, cx))
                    })
                    .collect::<Vec<_>>()
            })
            .track_scroll(&scroll)
            .w_full()
            .h(px(height));
            return frame
                .h(px(height))
                .child(list)
                .child(Scrollbar::new(sub_id(&self.id, "scrollbar"), &bar_handle))
                .children(popup);
        }

        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let count = self.nodes.len();
        let rows: Vec<_> = self
            .nodes
            .iter()
            .enumerate()
            .map(|(ix, n)| {
                let slot = div()
                    .relative()
                    .flex()
                    .flex_col()
                    .child(draw.node(n, 0, &t, window, cx));
                arrive(&view, how, format!("node-{ix}"), ix, count, slot)
            })
            .collect();
        frame.child(view.probe()).children(rows).children(popup)
    }
}

fn file_icon(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("") {
        "rs" | "js" | "ts" | "tsx" | "jsx" | "py" | "go" | "c" | "cpp" | "html" | "css" => "file-code",
        "json" | "toml" | "yaml" | "yml" => "file-braces",
        "md" | "txt" => "file-text",
        "png" | "jpg" | "jpeg" | "svg" | "gif" => "file-image",
        "lock" => "file-lock",
        "zip" | "gz" | "tar" => "file-archive",
        _ => "file",
    }
}

fn insert_path(nodes: &mut Vec<TreeNode>, parts: &[&str], prefix: &str) {
    let Some((head, rest)) = parts.split_first() else {
        return;
    };
    let path = if prefix.is_empty() {
        head.to_string()
    } else {
        format!("{prefix}/{head}")
    };
    let at = match nodes.iter().position(|n| n.label.as_ref() == *head) {
        Some(at) => at,
        None => {
            let folder = !rest.is_empty();
            let icon = if folder { "folder" } else { file_icon(head) };
            let mut node = TreeNode::new(path.clone(), head.to_string()).icon(icon);
            node.folder = folder;
            nodes.push(node);
            nodes.len() - 1
        }
    };
    insert_path(&mut nodes[at].children, rest, &path);
}

fn mark_folder(nodes: &mut [TreeNode], parts: &[&str]) {
    let Some((head, rest)) = parts.split_first() else {
        return;
    };
    if let Some(node) = nodes.iter_mut().find(|n| n.label.as_ref() == *head) {
        if rest.is_empty() {
            node.folder = true;
            node.icon = Some("folder".into());
        } else {
            mark_folder(&mut node.children, rest);
        }
    }
}

fn sort_files(nodes: &mut [TreeNode]) {
    nodes.sort_by(|a, b| {
        (!a.branch(), a.label.to_lowercase()).cmp(&(!b.branch(), b.label.to_lowercase()))
    });
    for node in nodes {
        sort_files(&mut node.children);
    }
}

/// A [`Tree`] built from slash separated paths, folders first, with icons by file type.
#[derive(IntoElement)]
pub struct FileTree {
    tree: Tree,
    paths: Vec<SharedString>,
}

impl FileTree {
    /// An empty file tree.
    pub fn new(id: impl Into<ElementId>) -> Self {
        FileTree {
            tree: Tree::new(id),
            paths: Vec::new(),
        }
    }

    /// Row height.
    pub fn density(mut self, density: Density) -> Self {
        self.tree = self.tree.density(density);
        self
    }

    /// How the top rows arrive.
    pub fn motion(mut self, motion: Motion) -> Self {
        self.tree = self.tree.motion(motion);
        self
    }

    /// Add files by path; a path ending in `/` is a folder, which may be empty.
    pub fn paths<S: Into<SharedString>>(mut self, paths: impl IntoIterator<Item = S>) -> Self {
        self.paths.extend(paths.into_iter().map(Into::into));
        self
    }

    /// Folder paths open at first.
    pub fn expanded<S: Into<SharedString>>(mut self, ids: impl IntoIterator<Item = S>) -> Self {
        self.tree = self.tree.expanded(ids);
        self
    }

    /// Called with the path the user picks.
    pub fn on_select(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.tree = self.tree.on_select(f);
        self
    }

    /// Any other [`Tree`] setting: `.tree(|t| t.multiple().height(200.0))`.
    pub fn tree(mut self, f: impl FnOnce(Tree) -> Tree) -> Self {
        self.tree = f(self.tree);
        self
    }
}

impl RenderOnce for FileTree {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut nodes = Vec::new();
        for path in &self.paths {
            let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
            insert_path(&mut nodes, &parts, "");
            if path.ends_with('/') {
                mark_folder(&mut nodes, &parts);
            }
        }
        sort_files(&mut nodes);
        let mut tree = self.tree;
        tree.nodes = nodes;
        tree
    }
}

// ---------------------------------------------------------------- Timeline

pub struct TimelineItem {
    title: SharedString,
    time: Option<SharedString>,
    description: Option<SharedString>,
    icon: Option<SharedString>,
    tone: Tone,
    pending: bool,
}

impl TimelineItem {
    pub fn new(title: impl Into<SharedString>) -> Self {
        TimelineItem {
            title: title.into(),
            time: None,
            description: None,
            icon: None,
            tone: Tone::Accent,
            pending: false,
        }
    }

    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Not done yet: a hollow, breathing marker.
    pub fn pending(mut self) -> Self {
        self.pending = true;
        self
    }
}

/// Events down a line, arriving one after another.
#[derive(IntoElement)]
pub struct Timeline {
    id: ElementId,
    items: Vec<TimelineItem>,
    density: Density,
    motion: Option<Motion>,
}

impl Timeline {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Timeline {
            id: id.into(),
            items: Vec::new(),
            density: Density::Cozy,
            motion: None,
        }
    }

    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn item(mut self, item: TimelineItem) -> Self {
        self.items.push(item);
        self
    }
}

impl RenderOnce for Timeline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let count = self.items.len();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let (node, glyph, gap) = (
            self.density.pick(18.0, 26.0, 32.0),
            self.density.pick(10.0, 13.0, 16.0),
            self.density.pick(8.0, 16.0, 26.0),
        );
        let mut list = div()
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .child(view.probe());
        for (ix, item) in self.items.into_iter().enumerate() {
            let color = t.tone(item.tone);
            let dot = div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(node))
                .rounded_full()
                .border_2()
                .border_color(color)
                .when(!item.pending, |d| d.bg(t.soft(item.tone)))
                .when_some(item.icon, |d, name| {
                    d.child(pop_icon(&view, how, format!("icon-{ix}"), name, glyph, color))
                });
            let dot = if item.pending {
                dot.with_animation(
                    sub_id(&self.id, format!("pulse-{ix}")),
                    motion::looping(1600),
                    |d, v| d.opacity(0.45 + 0.55 * (v * std::f32::consts::PI).sin()),
                )
                .into_any_element()
            } else {
                dot.into_any_element()
            };
            let row = div()
                .relative()
                .flex()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .items_center()
                        .child(dot)
                        .when(ix + 1 < count, |d| {
                            d.child(div().flex_1().w(px(2.0)).min_h(px(18.0)).bg(t.border))
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .pb(px(gap))
                        .child(
                            div()
                                .flex()
                                .justify_between()
                                .gap_2()
                                .child(div().font_weight(FontWeight::MEDIUM).child(item.title))
                                .when_some(item.time, |d, time| {
                                    d.child(div().text_size(px(11.0)).text_color(t.fg_subtle).child(time))
                                }),
                        )
                        .when_some(item.description, |d, text| {
                            d.child(div().text_size(px(12.0)).text_color(t.fg_muted).child(text))
                        }),
                );
            list = list.child(arrive(&view, how, format!("item-{ix}"), ix, count, row));
        }
        list
    }
}

// ---------------------------------------------------------------- Descriptions

enum DescribedValue {
    Text(SharedString),
    Element(AnyElement),
}

/// Labelled values in columns.
#[derive(IntoElement)]
pub struct Descriptions {
    cols: u16,
    bordered: bool,
    horizontal: bool,
    label_width: f32,
    items: Vec<(SharedString, DescribedValue, u16)>,
}

impl Descriptions {
    /// Labelled values in `cols` columns.
    pub fn new(cols: u16) -> Self {
        Descriptions {
            cols: cols.max(1),
            bordered: false,
            horizontal: false,
            label_width: 96.0,
            items: Vec::new(),
        }
    }

    /// Lines around the values.
    pub fn bordered(mut self) -> Self {
        self.bordered = true;
        self
    }

    /// Put each label beside its value instead of above it.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// Width of the labels when [`Descriptions::horizontal`].
    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = width;
        self
    }

    /// A label and its text.
    pub fn item(self, label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        self.wide(label, value, 1)
    }

    /// An item across several columns.
    pub fn wide(mut self, label: impl Into<SharedString>, value: impl Into<SharedString>, span: u16) -> Self {
        self.items
            .push((label.into(), DescribedValue::Text(value.into()), span.max(1)));
        self
    }

    /// A label and an element of your own, such as a badge.
    pub fn element(self, label: impl Into<SharedString>, value: impl IntoElement) -> Self {
        self.wide_element(label, value, 1)
    }

    /// An element across several columns.
    pub fn wide_element(
        mut self,
        label: impl Into<SharedString>,
        value: impl IntoElement,
        span: u16,
    ) -> Self {
        let value = DescribedValue::Element(value.into_any_element());
        self.items.push((label.into(), value, span.max(1)));
        self
    }
}

impl RenderOnce for Descriptions {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (cols, bordered) = (self.cols, self.bordered);
        let (horizontal, label_width) = (self.horizontal, self.label_width);
        div()
            .grid()
            .grid_cols(cols)
            .w_full()
            .when(!bordered, |d| d.gap_3())
            .when(bordered, |d| {
                d.rounded(px(t.radius)).border_1().border_color(t.border)
            })
            .children(self.items.into_iter().map(|(name, value, span)| {
                let name = div().text_size(px(11.0)).text_color(t.fg_subtle).child(name);
                let value = match value {
                    DescribedValue::Text(text) => div().child(text),
                    DescribedValue::Element(element) => div().flex().child(element),
                };
                div()
                    .flex()
                    .gap_1()
                    .min_w_0()
                    .col_span(span.min(cols))
                    .when(bordered, |d| {
                        d.px_3().py_2().border_b_1().border_r_1().border_color(t.border)
                    })
                    .map(|d| {
                        if horizontal {
                            d.items_center()
                                .gap_3()
                                .child(name.w(px(label_width)).flex_none())
                                .child(value.flex_1().min_w_0())
                        } else {
                            d.flex_col().child(name).child(value)
                        }
                    })
            }))
    }
}

// ---------------------------------------------------------------- Stat

type Format = Rc<dyn Fn(f32) -> String + 'static>;

/// One big figure with its name and change. A number counts up into place.
#[derive(IntoElement)]
pub struct Stat {
    id: ElementId,
    label: SharedString,
    value: SharedString,
    number: Option<(f32, Format)>,
    delta: Option<f32>,
    icon: Option<SharedString>,
    width: Option<f32>,
    chart: Option<AnyElement>,
    caption: Option<SharedString>,
    wrap_caption: bool,
    footer: Option<AnyElement>,
    tone: Tone,
    variant: CardVariant,
    size: Size,
    radius: Option<f32>,
    motion: Option<Motion>,
    index: (usize, usize),
}

impl Stat {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Stat {
            id: id.into(),
            label: label.into(),
            value: SharedString::default(),
            number: None,
            delta: None,
            icon: None,
            width: Some(190.0),
            chart: None,
            caption: None,
            wrap_caption: false,
            footer: None,
            tone: Tone::Accent,
            variant: CardVariant::Outlined,
            size: Size::Md,
            radius: None,
            motion: None,
            index: (0, 1),
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub fn number(mut self, value: f32, format: impl Fn(f32) -> String + 'static) -> Self {
        self.number = Some((value, Rc::new(format)));
        self
    }

    /// Change in percent; the sign picks the colour and arrow.
    pub fn delta(mut self, percent: f32) -> Self {
        self.delta = Some(percent);
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// No fixed width: the card shares the room of its row with the other cards that fill.
    pub fn fill(mut self) -> Self {
        self.width = None;
        self
    }

    /// A small chart, ring or bars beside the figure: a `Sparkline`, a `RingProgress`, anything.
    pub fn chart(mut self, chart: impl IntoElement) -> Self {
        self.chart = Some(chart.into_any_element());
        self
    }

    /// Quiet text after the change, such as "vs last month".
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Let a long caption wrap onto more lines; by default it is cut with an ellipsis.
    pub fn caption_wrap(mut self) -> Self {
        self.wrap_caption = true;
        self
    }

    /// Something under the card's content, such as a "See orders" link.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// The colour of the icon and the soft card.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn variant(mut self, variant: CardVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// How the card arrives; the number counts up on the same clock.
    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    /// Arrive as item `index` of `count`.
    pub fn index(mut self, index: usize, count: usize) -> Self {
        self.index = (index, count);
        self
    }
}

impl RenderOnce for Stat {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let shown = view.shown;
        let (index, count) = self.index;
        let (text, pad) = match self.size {
            Size::Sm => (20.0, 12.0),
            Size::Md => (26.0, 16.0),
            Size::Lg => (36.0, 22.0),
        };
        let pad = t.space(pad);
        let loud = matches!(self.variant, CardVariant::Inverted | CardVariant::Gradient);
        let quiet = if loud { t.bg.opacity(0.7) } else { t.fg_muted };
        let quiet = if self.variant == CardVariant::Gradient { hsla(0.0, 0.0, 1.0, 0.8) } else { quiet };
        let figure = div().text_size(px(text)).font_weight(FontWeight::BOLD);
        let figure = match self.number {
            Some((value, format)) => {
                let spring_id = sub_id(&self.id, "count");
                figure
                    .with_animation(
                        view.key.clone(),
                        how.animation(count.clamp(1, 14)),
                        move |d, time| {
                            let p = arrived(how, shown, time, index, count);
                            let format = format.clone();
                            d.child(div().with_spring(
                                spring_id.clone(),
                                motion::spring(motion::GENTLE, value),
                                move |d, v| d.child(format(v * p)),
                            ))
                        },
                    )
                    .into_any_element()
            }
            None => figure.child(self.value).into_any_element(),
        };
        let mut card = Card::new(sub_id(&self.id, "card"))
            .hoverable()
            .padding(pad)
            .variant(self.variant)
            .motion(how)
            .index(index, count);
        card = match self.width {
            Some(w) => card.width(w),
            None => card.fill(),
        };
        if self.variant == CardVariant::Soft {
            card = card.tone(self.tone);
        }
        if let Some(radius) = self.radius {
            card = card.radius(radius);
        }
        card.child(
            div()
                .relative()
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(12.0))
                .text_color(quiet)
                .child(view.probe())
                .child(div().min_w_0().truncate().child(self.label))
                .when_some(self.icon, |d, name| {
                    d.child(pop_icon(&view, how, "icon", name, 15.0, t.tone(self.tone)))
                }),
        )
        .child(
            div()
                .flex()
                .items_end()
                .justify_between()
                .gap_3()
                .min_w_0()
                .child(div().min_w_0().flex_shrink(1.0).whitespace_nowrap().child(figure))
                // A chart or gauge shrinks and is clipped before it can spill out of the card.
                .children(self.chart.map(|c| div().min_w_0().flex_shrink(1.0).overflow_hidden().child(c))),
        )
        .when(self.delta.is_some() || self.caption.is_some(), |d| {
            d.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .min_w_0()
                    .h(px(18.0))
                    .text_size(px(12.0))
                    .children(self.delta.map(|delta| {
                        let up = delta >= 0.0;
                        let color = if loud { quiet.opacity(1.0) } else if up { t.success } else { t.danger };
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_color(color)
                            .child(
                                Icon::new(if up { "trending-up" } else { "trending-down" })
                                    .size(13.0)
                                    .color(color),
                            )
                            .child(format!("{delta:+.1}%"))
                    }))
                    .children(self.caption.map(|c| {
                        let c = div().min_w_0().text_color(quiet).child(c);
                        // Truncated with an ellipsis, unless `caption_wrap` was set.
                        if self.wrap_caption { c } else { c.truncate() }
                    })),
            )
        })
        .children(self.footer)
    }
}

// ---------------------------------------------------------------- Badge, Indicator, Tag

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BadgeVariant {
    #[default]
    Soft,
    Solid,
    Outline,
}

/// A short label for a state.
#[derive(IntoElement)]
pub struct Badge {
    text: SharedString,
    tone: Tone,
    variant: BadgeVariant,
    dot: bool,
    icon: Option<SharedString>,
    size: Size,
    radius: Option<f32>,
}

impl Badge {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Badge {
            text: text.into(),
            tone: Tone::Accent,
            variant: BadgeVariant::Soft,
            dot: false,
            icon: None,
            size: Size::Md,
            radius: None,
        }
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Corner radius; a pill without one.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn dot(mut self) -> Self {
        self.dot = true;
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let ink = if self.variant == BadgeVariant::Solid {
            t.accent_fg
        } else {
            color
        };
        let (height, text) = match self.size {
            Size::Sm => (16.0, 10.0),
            Size::Md => (20.0, 11.0),
            Size::Lg => (26.0, 13.0),
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .px_2()
            .h(px(height))
            .rounded(px(self.radius.unwrap_or(height / 2.0)))
            .text_size(px(text))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ink)
            .map(|d| match self.variant {
                BadgeVariant::Soft => d.bg(t.soft(self.tone)),
                BadgeVariant::Solid => d.bg(color),
                BadgeVariant::Outline => d.border_1().border_color(color.opacity(0.6)),
            })
            .when(self.dot, |d| d.child(div().size(px(6.0)).rounded_full().bg(ink)))
            .when_some(self.icon, |d, name| {
                d.child(Icon::new(name).size(11.0).color(ink))
            })
            .child(self.text)
    }
}

/// Badges in a wrapping row, arriving one after another.
#[derive(IntoElement)]
pub struct BadgeGroup {
    id: ElementId,
    badges: Vec<Badge>,
    motion: Option<Motion>,
}

impl BadgeGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        BadgeGroup {
            id: id.into(),
            badges: Vec::new(),
            motion: None,
        }
    }

    pub fn badge(mut self, badge: Badge) -> Self {
        self.badges.push(badge);
        self
    }

    pub fn badges(mut self, badges: impl IntoIterator<Item = Badge>) -> Self {
        self.badges.extend(badges);
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }
}

impl RenderOnce for BadgeGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let count = self.badges.len();
        div()
            .relative()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(view.probe())
            .children(self.badges.into_iter().enumerate().map(|(ix, badge)| {
                let slot = div().relative().flex_none().child(badge);
                arrive(&view, how, format!("badge-{ix}"), ix, count, slot)
            }))
    }
}

/// A dot or count pinned to the corner of something.
#[derive(IntoElement)]
pub struct Indicator {
    id: ElementId,
    count: Option<usize>,
    tone: Tone,
    processing: bool,
    child: AnyElement,
}

impl Indicator {
    pub fn new(id: impl Into<ElementId>, child: impl IntoElement) -> Self {
        Indicator {
            id: id.into(),
            count: None,
            tone: Tone::Danger,
            processing: false,
            child: child.into_any_element(),
        }
    }

    /// Zero hides the indicator.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// A ring that keeps spreading out.
    pub fn processing(mut self) -> Self {
        self.processing = true;
        self
    }
}

impl RenderOnce for Indicator {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let color = t.tone(self.tone);
        let count = self.count;
        let mut out = div().relative().flex_none().child(self.child);
        if count == Some(0) {
            return out;
        }
        if self.processing {
            out = out.child(
                div()
                    .absolute()
                    .rounded_full()
                    .border_2()
                    .border_color(color)
                    .with_animation(sub_id(&self.id, "ring"), motion::looping(1400), |d, v| {
                        let size = 10.0 + 14.0 * v;
                        d.size(px(size))
                            .top(px(-size / 2.0))
                            .right(px(-size / 2.0))
                            .opacity(1.0 - v)
                    }),
            );
        }
        let badge = div()
            .absolute()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(color)
            .border_2()
            .border_color(t.surface)
            .text_color(t.accent_fg)
            .text_size(px(10.0))
            .font_weight(FontWeight::BOLD)
            .when_some(count, |d, n| {
                d.px(px(4.0))
                    .child(if n > 99 { "99+".to_string() } else { n.to_string() })
            });
        let full = if count.is_some() { 18.0 } else { 11.0 };
        // Replays whenever the count changes, so a new number pops.
        out.child(badge.with_animation(
            sub_id(&self.id, format!("pop-{}", count.unwrap_or(0))),
            motion::linear(360),
            move |d, v| {
                let size = full * (0.4 + 0.6 * motion::ease_out_back(v));
                d.min_w(px(size))
                    .h(px(size))
                    .top(px(-size / 2.0))
                    .right(px(-size / 2.0))
            },
        ))
    }
}

/// A keyword chip, removable when given `on_close`.
#[derive(IntoElement)]
pub struct Tag {
    id: ElementId,
    text: SharedString,
    tone: Tone,
    icon: Option<SharedString>,
    on_close: Option<Handler>,
    variant: BadgeVariant,
    size: Size,
    motion: Option<Motion>,
}

impl Tag {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Tag {
            id: id.into(),
            text: text.into(),
            tone: Tone::Neutral,
            icon: None,
            on_close: None,
            variant: BadgeVariant::Soft,
            size: Size::Md,
            motion: None,
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Tag {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let solid = self.variant == BadgeVariant::Solid;
        let base = t.tone(self.tone);
        let color = if solid { t.accent_fg } else { base };
        let (height, text) = match self.size {
            Size::Sm => (20.0, 11.0),
            Size::Md => (24.0, 12.0),
            Size::Lg => (30.0, 14.0),
        };
        let chip = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .px_2()
            .h(px(height))
            .rounded(px(6.0))
            .border_1()
            .border_color(base.opacity(0.35))
            .map(|d| match self.variant {
                BadgeVariant::Soft => d.bg(t.soft(self.tone)),
                BadgeVariant::Solid => d.bg(base).text_color(color),
                BadgeVariant::Outline => d,
            })
            .text_size(px(text))
            .when_some(self.icon, |d, name| {
                d.child(Icon::new(name).size(12.0).color(color))
            })
            .child(self.text)
            .when_some(self.on_close, |d, close| {
                d.child(
                    div()
                        .id(sub_id(&self.id, "close"))
                        .rounded(px(4.0))
                        .cursor_pointer()
                        .hover(|s| s.bg(color.opacity(0.25)))
                        .child(Icon::new("x").size(12.0).color(color))
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            close(window, cx)
                        }),
                )
            });
        appear(sub_id(&self.id, "appear"), self.motion, 0, 1).child(chip)
    }
}

// ---------------------------------------------------------------- Avatar and AvatarGroup

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

/// A person as a picture, or their initials on a colour of their own.
#[derive(IntoElement)]
pub struct Avatar {
    name: SharedString,
    image: Option<ImageSource>,
    size: f32,
    square: bool,
    status: Option<Tone>,
    tone: Option<Tone>,
    ring: Option<Tone>,
}

impl Avatar {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Avatar {
            name: name.into(),
            image: None,
            size: 36.0,
            square: false,
            status: None,
            tone: None,
            ring: None,
        }
    }

    pub fn image(mut self, source: impl Into<ImageSource>) -> Self {
        self.image = Some(source.into());
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn square(mut self) -> Self {
        self.square = true;
        self
    }

    /// A colour of your choosing instead of the one made from the name.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// A ring around the picture.
    pub fn ring(mut self, tone: Tone) -> Self {
        self.ring = Some(tone);
        self
    }

    /// A presence dot in the corner.
    pub fn status(mut self, tone: Tone) -> Self {
        self.status = Some(tone);
        self
    }
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let size = self.size;
        let radius = if self.square { size * 0.25 } else { size / 2.0 };
        let hash = self
            .name
            .bytes()
            .fold(0usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize));
        let color = self.tone.map_or_else(|| t.series(hash), |tone| t.tone(tone));
        let face = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(size))
            .rounded(px(radius))
            .bg(motion::mix(t.surface, color, 0.28))
            .text_color(color)
            .text_size(px(size * 0.36))
            .font_weight(FontWeight::BOLD)
            .map(|d| match self.image {
                Some(source) => d.child(
                    img(source)
                        .size(px(size))
                        .rounded(px(radius))
                        .object_fit(ObjectFit::Cover),
                ),
                None => d.child(initials(&self.name)),
            });
        let face = match self.ring {
            Some(tone) => div()
                .p(px(2.0))
                .rounded(px(radius + 4.0))
                .border_2()
                .border_color(t.tone(tone))
                .child(face),
            None => face,
        };
        div()
            .relative()
            .flex_none()
            .child(face)
            .when_some(self.status, |d, tone| {
                d.child(
                    div()
                        .absolute()
                        .right_0()
                        .bottom_0()
                        .size(px(size * 0.3))
                        .rounded_full()
                        .border_2()
                        .border_color(t.surface)
                        .bg(t.tone(tone)),
                )
            })
    }
}

/// Overlapping avatars; the one under the pointer rises and names itself.
#[derive(IntoElement)]
pub struct AvatarGroup {
    id: ElementId,
    names: Vec<SharedString>,
    max: usize,
    size: f32,
    motion: Option<Motion>,
}

impl AvatarGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        AvatarGroup {
            id: id.into(),
            names: Vec::new(),
            max: 5,
            size: 36.0,
            motion: None,
        }
    }

    pub fn names<S: Into<SharedString>>(mut self, names: impl IntoIterator<Item = S>) -> Self {
        self.names.extend(names.into_iter().map(Into::into));
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn max(mut self, max: usize) -> Self {
        self.max = max.max(1);
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for AvatarGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let hovered = keyed(sub_id(&self.id, "hover"), window, cx, || None::<usize>);
        let over = *hovered.read(cx);
        let size = self.size;
        let rest = self.names.len().saturating_sub(self.max);
        let overlap = -size * 0.25;
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let count = self.names.len().min(self.max) + usize::from(rest > 0);
        let mut row = div()
            .relative()
            .flex()
            .items_center()
            .pt(px(24.0))
            .child(view.probe());
        for (ix, name) in self.names.into_iter().take(self.max).enumerate() {
            let on = over == Some(ix);
            let hovered = hovered.clone();
            let slot = div()
                .id(sub_id(&self.id, format!("face-{ix}")))
                .relative()
                .flex_none()
                .rounded_full()
                .border_2()
                .border_color(t.surface)
                .bg(t.surface)
                .child(Avatar::new(name.clone()).size(size))
                .when(on, |d| {
                    d.child(
                        div()
                            .absolute()
                            .bottom(px(size + 6.0))
                            .left(px(-30.0))
                            .w(px(size + 60.0))
                            .flex()
                            .justify_center()
                            .child(
                                div()
                                    .px_2()
                                    .rounded(px(6.0))
                                    .bg(t.fg)
                                    .text_color(t.bg)
                                    .text_size(px(11.0))
                                    .whitespace_nowrap()
                                    .child(name),
                            ),
                    )
                });
            let slot = slot.with_spring(
                sub_id(&self.id, format!("lift-{ix}")),
                motion::spring(motion::BOUNCY, if on { 1.0 } else { 0.0 }),
                |d, v| d.top(px(-6.0 * v)),
            );
            let place = div()
                .relative()
                .flex_none()
                .when(ix > 0, |d| d.ml(px(overlap)))
                .child(slot)
                .id(sub_id(&self.id, format!("hit-{ix}")))
                .on_hover(move |is_over, _, cx| {
                    let is_over = *is_over;
                    update(&hovered, cx, |h| {
                        if is_over {
                            *h = Some(ix);
                        } else if *h == Some(ix) {
                            *h = None;
                        }
                    });
                });
            row = row.child(arrive(&view, how, format!("face-{ix}"), ix, count, place));
        }
        if rest > 0 {
            let more = div()
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .ml(px(overlap))
                .size(px(size + 4.0))
                .rounded_full()
                .border_2()
                .border_color(t.surface)
                .bg(t.surface_raised)
                .text_size(px(12.0))
                .text_color(t.fg_muted)
                .child(format!("+{rest}"));
            row = row.child(arrive(&view, how, "more", count - 1, count, more));
        }
        row
    }
}

// ---------------------------------------------------------------- Kbd

/// Keys drawn as keycaps.
#[derive(IntoElement)]
pub struct Kbd {
    keys: Vec<SharedString>,
    size: Size,
}

impl Kbd {
    pub fn new(key: impl Into<SharedString>) -> Self {
        Kbd {
            keys: vec![key.into()],
            size: Size::Md,
        }
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn combo<S: Into<SharedString>>(keys: impl IntoIterator<Item = S>) -> Self {
        Kbd {
            keys: keys.into_iter().map(Into::into).collect(),
            size: Size::Md,
        }
    }
}

impl RenderOnce for Kbd {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let (min, text) = match self.size {
            Size::Sm => (18.0, 10.0),
            Size::Md => (22.0, 11.0),
            Size::Lg => (30.0, 14.0),
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .children(self.keys.into_iter().map(|key| {
                div()
                    .flex()
                    .justify_center()
                    .px(px(6.0))
                    .min_w(px(min))
                    .rounded(px(5.0))
                    .border_1()
                    .border_b(px(3.0))
                    .border_color(t.border_strong)
                    .bg(t.surface_raised)
                    .font_family(t.mono_family.clone())
                    .text_size(px(text))
                    .child(key)
            }))
    }
}

// ---------------------------------------------------------------- CodeBlock

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "class", "const", "continue", "crate", "def", "else", "enum", "export",
    "false", "fn", "for", "from", "function", "if", "impl", "import", "in", "let", "loop", "match", "mod",
    "move", "mut", "new", "null", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
    "trait", "true", "type", "use", "var", "where", "while",
];

/// Coloured byte ranges of one line, in order and not overlapping.
fn highlight(line: &str, hash_comments: bool, t: &Theme) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    let color = |c: Hsla| HighlightStyle {
        color: Some(c),
        ..Default::default()
    };
    let mut out = Vec::new();
    let mut chars = line.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        if (c == '/' && line[start..].starts_with("//")) || (c == '#' && hash_comments) {
            out.push((start..line.len(), color(t.fg_subtle)));
            break;
        }
        if c == '"' || c == '`' {
            let mut end = line.len();
            let mut escaped = false;
            for (i, d) in chars.by_ref() {
                if d == c && !escaped {
                    end = i + d.len_utf8();
                    break;
                }
                escaped = d == '\\' && !escaped;
            }
            out.push((start..end, color(t.success)));
        } else if c.is_alphanumeric() || c == '_' {
            let mut end = start + c.len_utf8();
            while let Some(&(i, d)) = chars.peek() {
                if !(d.is_alphanumeric() || d == '_') {
                    break;
                }
                end = i + d.len_utf8();
                chars.next();
            }
            let word = &line[start..end];
            if c.is_ascii_digit() {
                out.push((start..end, color(t.warning)));
            } else if KEYWORDS.contains(&word) {
                out.push((start..end, color(t.accent)));
            } else if c.is_uppercase() {
                out.push((start..end, color(t.info)));
            }
        }
    }
    out
}

/// Code with line numbers, light colouring and a copy button.
#[derive(IntoElement)]
pub struct CodeBlock {
    id: ElementId,
    code: SharedString,
    title: Option<SharedString>,
    language: SharedString,
    numbers: bool,
    max_height: Option<f32>,
}

impl CodeBlock {
    pub fn new(id: impl Into<ElementId>, code: impl Into<SharedString>) -> Self {
        CodeBlock {
            id: id.into(),
            code: code.into(),
            title: None,
            language: "rust".into(),
            numbers: true,
            max_height: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Only decides whether `#` starts a comment.
    pub fn language(mut self, language: impl Into<SharedString>) -> Self {
        self.language = language.into();
        self
    }

    pub fn line_numbers(mut self, numbers: bool) -> Self {
        self.numbers = numbers;
        self
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height);
        self
    }
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        // Counts copies, so an older timer cannot reset a newer tick early.
        let copied = keyed(sub_id(&self.id, "copied"), window, cx, || (0usize, false));
        let done = copied.read(cx).1;
        let code = self.code.clone();
        let hash = matches!(
            self.language.as_ref(),
            "python" | "py" | "toml" | "yaml" | "sh" | "bash"
        );

        let copy = Button::new(sub_id(&self.id, "copy"))
            .icon(if done { "check" } else { "copy" })
            .variant(ButtonVariant::Ghost)
            .tone(if done { Tone::Success } else { Tone::Neutral })
            .size(Size::Sm)
            .on_click(move |_, window, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(code.to_string()));
                let turn = copied.update(cx, |s, cx| {
                    s.0 += 1;
                    s.1 = true;
                    cx.notify();
                    s.0
                });
                let weak = copied.downgrade();
                window
                    .spawn(cx, async move |cx| {
                        cx.background_executor().timer(Duration::from_millis(1500)).await;
                        cx.update(|_, cx| {
                            weak.update(cx, |s, cx| {
                                if s.0 == turn {
                                    s.1 = false;
                                    cx.notify();
                                }
                            })
                            .ok();
                        })
                        .ok();
                    })
                    .detach();
            });

        let numbers = self.numbers;
        let lines = self.code.lines().enumerate().map(|(ix, line)| {
            let line = line.replace('\t', "    ");
            let spans = highlight(&line, hash, &t);
            let line = if line.is_empty() { " ".to_string() } else { line };
            div()
                .flex()
                .flex_none()
                .gap_3()
                .px_3()
                .hover(|s| s.bg(t.surface_raised))
                .when(numbers, |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_none()
                            .justify_end()
                            .w(px(26.0))
                            .text_color(t.fg_subtle)
                            .child((ix + 1).to_string()),
                    )
                })
                .child(
                    div()
                        .whitespace_nowrap()
                        .child(StyledText::new(line).with_highlights(spans)),
                )
        });
        let lines: Vec<_> = lines.collect();
        let code = div()
            .id(sub_id(&self.id, "lines"))
            .flex()
            .flex_col()
            .py_2()
            .overflow_x_scroll()
            .font_family(t.mono_family.clone())
            .text_size(px(12.0))
            .children(lines);
        let code = scroll_box(
            &self.id,
            self.max_height,
            ScrollbarStyle::default(),
            code,
            window,
            cx,
        );

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .overflow_hidden()
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .bg(t.surface_sunken)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .py_1()
                    .border_b_1()
                    .border_color(t.border)
                    .text_size(px(12.0))
                    .text_color(t.fg_muted)
                    .child(self.title.unwrap_or_else(|| self.language.clone()))
                    .child(copy),
            )
            .child(code)
    }
}

// ---------------------------------------------------------------- JsonViewer

enum Json {
    Null,
    Bool(bool),
    Number(String),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

struct Parser<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
    depth: usize,
}

impl Parser<'_> {
    fn peek(&mut self) -> Option<char> {
        while self.chars.peek().is_some_and(|c| c.is_whitespace()) {
            self.chars.next();
        }
        self.chars.peek().copied()
    }

    fn expect(&mut self, want: char) -> Result<(), String> {
        if self.peek() == Some(want) {
            self.chars.next();
            Ok(())
        } else {
            Err(format!("expected '{want}'"))
        }
    }

    fn word(&mut self) -> String {
        let mut word = String::new();
        while let Some(&c) = self.chars.peek() {
            if !(c.is_ascii_alphanumeric() || matches!(c, '-' | '+' | '.')) {
                break;
            }
            word.push(c);
            self.chars.next();
        }
        word
    }

    fn text(&mut self) -> Result<String, String> {
        self.expect('"')?;
        let mut out = String::new();
        loop {
            match self.chars.next().ok_or("unterminated string")? {
                '"' => return Ok(out),
                '\\' => match self.chars.next().ok_or("unterminated escape")? {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'u' => {
                        let hex: String = self.chars.by_ref().take(4).collect();
                        let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad escape")?;
                        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                    }
                    other => out.push(other),
                },
                c => out.push(c),
            }
        }
    }

    fn value(&mut self) -> Result<Json, String> {
        self.depth += 1;
        if self.depth > 64 {
            return Err("nested too deeply".into());
        }
        let value = match self.peek().ok_or("unexpected end")? {
            '"' => Json::Text(self.text()?),
            '{' => {
                self.chars.next();
                let mut items = Vec::new();
                while self.peek() != Some('}') {
                    let key = self.text()?;
                    self.expect(':')?;
                    items.push((key, self.value()?));
                    if self.peek() != Some(',') {
                        break;
                    }
                    self.chars.next();
                }
                self.expect('}')?;
                Json::Map(items)
            }
            '[' => {
                self.chars.next();
                let mut items = Vec::new();
                while self.peek() != Some(']') {
                    items.push(self.value()?);
                    if self.peek() != Some(',') {
                        break;
                    }
                    self.chars.next();
                }
                self.expect(']')?;
                Json::List(items)
            }
            _ => {
                let word = self.word();
                match word.as_str() {
                    "null" => Json::Null,
                    "true" => Json::Bool(true),
                    "false" => Json::Bool(false),
                    _ if word.parse::<f64>().is_ok() => Json::Number(word),
                    _ => return Err(format!("unexpected '{word}'")),
                }
            }
        };
        self.depth -= 1;
        Ok(value)
    }
}

fn parse_json(source: &str) -> Result<Json, String> {
    let mut parser = Parser {
        chars: source.chars().peekable(),
        depth: 0,
    };
    let value = parser.value()?;
    match parser.peek() {
        None => Ok(value),
        Some(c) => Err(format!("unexpected '{c}' after the value")),
    }
}

/// JSON as a tree whose objects and lists fold.
#[derive(IntoElement)]
pub struct JsonViewer {
    id: ElementId,
    source: SharedString,
    depth: usize,
}

impl JsonViewer {
    pub fn new(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self {
        JsonViewer {
            id: id.into(),
            source: source.into(),
            depth: 2,
        }
    }

    /// How many levels start open.
    pub fn open_depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }
}

struct JsonDraw {
    id: ElementId,
    t: Theme,
    state: Entity<HashSet<String>>,
    /// Paths flipped from their starting state.
    flipped: HashSet<String>,
    depth: usize,
}

impl JsonDraw {
    fn value(&self, key: Option<String>, value: Json, path: String, level: usize) -> AnyElement {
        let t = &self.t;
        let line = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .h(px(22.0))
            .px_1()
            .rounded(px(4.0));
        let name = key.map(|k| div().text_color(t.info).child(format!("{k}:")));
        let (open_mark, close_mark, children): (&str, &str, Vec<(Option<String>, Json)>) = match value {
            Json::Map(items) => ("{", "}", items.into_iter().map(|(k, v)| (Some(k), v)).collect()),
            Json::List(items) => ("[", "]", items.into_iter().map(|v| (None, v)).collect()),
            scalar => {
                let (text, color) = match scalar {
                    Json::Text(s) => (format!("\"{}\"", s.escape_debug()), t.success),
                    Json::Number(n) => (n, t.warning),
                    Json::Bool(b) => (b.to_string(), t.accent),
                    _ => ("null".to_string(), t.fg_subtle),
                };
                return line
                    .pl(px(18.0))
                    .when_some(name, |d, n| d.child(n))
                    .child(div().text_color(color).whitespace_nowrap().child(text))
                    .into_any_element();
            }
        };

        let count = children.len();
        let open = (level < self.depth) != self.flipped.contains(&path);
        let id = sub_id(&self.id, &path);
        let state = self.state.clone();
        let flip = path.clone();
        let head = line
            .id(id.clone())
            .cursor_pointer()
            .hover(|s| s.bg(t.surface_raised))
            .child(
                Icon::new(if open { "chevron-down" } else { "chevron-right" })
                    .size(14.0)
                    .color(t.fg_subtle),
            )
            .when_some(name, |d, n| d.child(n))
            .child(if open {
                open_mark.to_string()
            } else {
                format!("{open_mark} {count} {close_mark}")
            })
            .on_click(move |_, _, cx| {
                update(&state, cx, |s| {
                    if !s.remove(&flip) {
                        s.insert(flip.clone());
                    }
                })
            });

        // Closed branches are not built, so a large document stays cheap.
        let rows: Vec<AnyElement> = if open {
            children
                .into_iter()
                .enumerate()
                .map(|(ix, (k, v))| self.value(k, v, format!("{path}.{ix}"), level + 1))
                .collect()
        } else {
            Vec::new()
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .child(head)
            .child(
                Collapsible::new(sub_id(&id, "children")).open(open).child(
                    div()
                        .flex()
                        .flex_col()
                        .ml(px(10.0))
                        .pl(px(6.0))
                        .border_l_1()
                        .border_color(t.border)
                        .children(rows)
                        .child(div().pl(px(4.0)).text_color(t.fg_muted).child(close_mark)),
                ),
            )
            .into_any_element()
    }
}

impl RenderOnce for JsonViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = keyed(sub_id(&self.id, "json"), window, cx, HashSet::<String>::new);
        let t = cx.theme().clone();
        let body = match parse_json(&self.source) {
            Ok(value) => JsonDraw {
                id: self.id.clone(),
                t: t.clone(),
                flipped: state.read(cx).clone(),
                state,
                depth: self.depth,
            }
            .value(None, value, "$".to_string(), 0),
            Err(error) => div()
                .text_color(t.danger)
                .child(format!("Not valid JSON: {error}"))
                .into_any_element(),
        };
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .p_2()
            .overflow_x_scroll()
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .bg(t.surface_sunken)
            .font_family(t.mono_family.clone())
            .text_size(px(12.0))
            .child(body)
    }
}

// ---------------------------------------------------------------- DiffView

#[derive(Clone, Copy, PartialEq)]
enum Change {
    Same,
    Added,
    Removed,
}

/// Lines of `old` turned into `new`, by longest common subsequence.
fn diff<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<(Change, &'a str)> {
    let (n, m) = (old.len(), new.len());
    // Very large inputs would need too big a table; show them as replaced.
    if n.saturating_mul(m) > 4_000_000 {
        return old
            .iter()
            .map(|l| (Change::Removed, *l))
            .chain(new.iter().map(|l| (Change::Added, *l)))
            .collect();
    }
    let width = m + 1;
    let mut table = vec![0u32; (n + 1) * width];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            table[i * width + j] = if old[i] == new[j] {
                table[(i + 1) * width + j + 1] + 1
            } else {
                table[(i + 1) * width + j].max(table[i * width + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < n || j < m {
        if i < n && j < m && old[i] == new[j] {
            out.push((Change::Same, old[i]));
            i += 1;
            j += 1;
        } else if i < n && (j == m || table[(i + 1) * width + j] >= table[i * width + j + 1]) {
            out.push((Change::Removed, old[i]));
            i += 1;
        } else {
            out.push((Change::Added, new[j]));
            j += 1;
        }
    }
    out
}

/// What changed between two texts, line by line.
#[derive(IntoElement)]
pub struct DiffView {
    id: ElementId,
    old: SharedString,
    new: SharedString,
    title: Option<SharedString>,
    max_height: Option<f32>,
}

impl DiffView {
    pub fn new(id: impl Into<ElementId>, old: impl Into<SharedString>, new: impl Into<SharedString>) -> Self {
        DiffView {
            id: id.into(),
            old: old.into(),
            new: new.into(),
            title: None,
            max_height: None,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height);
        self
    }
}

impl RenderOnce for DiffView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let old: Vec<&str> = self.old.lines().collect();
        let new: Vec<&str> = self.new.lines().collect();
        let changes = diff(&old, &new);
        let added = changes.iter().filter(|c| c.0 == Change::Added).count();
        let removed = changes.iter().filter(|c| c.0 == Change::Removed).count();

        let (mut before, mut after) = (0, 0);
        let mut rows = Vec::new();
        for (change, line) in changes {
            if change != Change::Added {
                before += 1;
            }
            if change != Change::Removed {
                after += 1;
            }
            let (sign, tone, a, b) = match change {
                Change::Same => (" ", None, Some(before), Some(after)),
                Change::Added => ("+", Some(Tone::Success), None, Some(after)),
                Change::Removed => ("-", Some(Tone::Danger), Some(before), None),
            };
            let number = |n: Option<usize>| {
                div()
                    .flex()
                    .flex_none()
                    .justify_end()
                    .w(px(30.0))
                    .text_color(t.fg_subtle)
                    .child(n.map(|n| n.to_string()).unwrap_or_default())
            };
            rows.push(
                div()
                    .flex()
                    .flex_none()
                    .gap_2()
                    .px_2()
                    .when_some(tone, |d, tone| d.bg(t.soft(tone)))
                    .child(number(a))
                    .child(number(b))
                    .child(div().w(px(10.0)).flex_none().child(sign))
                    .child(div().whitespace_nowrap().child(line.replace('\t', "    "))),
            );
        }

        let changes = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .py_1()
            .overflow_x_scroll()
            .font_family(t.mono_family.clone())
            .text_size(px(12.0))
            .children(rows);
        let changes = scroll_box(
            &self.id,
            self.max_height,
            ScrollbarStyle::default(),
            changes,
            window,
            cx,
        );

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .overflow_hidden()
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .bg(t.surface_sunken)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_1()
                    .border_b_1()
                    .border_color(t.border)
                    .text_size(px(12.0))
                    .child(
                        div()
                            .flex_1()
                            .text_color(t.fg_muted)
                            .child(self.title.unwrap_or_else(|| "Changes".into())),
                    )
                    .child(div().text_color(t.success).child(format!("+{added}")))
                    .child(div().text_color(t.danger).child(format!("-{removed}"))),
            )
            .child(changes)
    }
}

// ---------------------------------------------------------------- KanbanBoard

#[derive(Clone)]
pub struct KanbanCard {
    pub id: SharedString,
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub tag: Option<(SharedString, Tone)>,
}

impl KanbanCard {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        KanbanCard {
            id: id.into(),
            title: title.into(),
            description: None,
            tag: None,
        }
    }

    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn tag(mut self, text: impl Into<SharedString>, tone: Tone) -> Self {
        self.tag = Some((text.into(), tone));
        self
    }
}

#[derive(Clone)]
pub struct KanbanColumn {
    pub id: SharedString,
    pub title: SharedString,
    pub cards: Vec<KanbanCard>,
}

impl KanbanColumn {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        KanbanColumn {
            id: id.into(),
            title: title.into(),
            cards: Vec::new(),
        }
    }

    pub fn card(mut self, card: KanbanCard) -> Self {
        self.cards.push(card);
        self
    }
}

/// A card dropped somewhere new: into `column`, above `before` or at the end.
#[derive(Clone, Debug)]
pub struct KanbanMove {
    pub card: SharedString,
    pub column: SharedString,
    pub before: Option<SharedString>,
}

/// Make the move a [`KanbanBoard`] asked for.
pub fn apply_move(columns: &mut [KanbanColumn], mv: &KanbanMove) {
    if mv.before.as_ref() == Some(&mv.card) || !columns.iter().any(|c| c.id == mv.column) {
        return;
    }
    let mut card = None;
    for column in columns.iter_mut() {
        if let Some(at) = column.cards.iter().position(|c| c.id == mv.card) {
            card = Some(column.cards.remove(at));
            break;
        }
    }
    let (Some(card), Some(column)) = (card, columns.iter_mut().find(|c| c.id == mv.column)) else {
        return;
    };
    let at = mv
        .before
        .as_ref()
        .and_then(|b| column.cards.iter().position(|c| &c.id == b))
        .unwrap_or(column.cards.len());
    column.cards.insert(at, card);
}

#[derive(Clone)]
struct CardDrag {
    board: ElementId,
    card: SharedString,
    title: SharedString,
}

/// What follows the pointer while something is dragged.
fn ghost(title: SharedString, cx: &App) -> gpui::Div {
    let t = cx.theme();
    div()
        .px_3()
        .py_2()
        .w(px(200.0))
        .rounded(px(t.radius))
        .border_1()
        .border_color(t.accent)
        .bg(t.surface_raised)
        .text_color(t.fg)
        .text_size(px(13.0))
        .shadow(t.shadow_lg())
        .child(title)
}

impl Render for CardDrag {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ghost(self.title.clone(), cx)
    }
}

/// Columns of cards that can be dragged between them. The caller owns the columns.
#[derive(IntoElement)]
pub struct KanbanBoard {
    id: ElementId,
    columns: Vec<KanbanColumn>,
    on_move: Option<ValueHandler<KanbanMove>>,
    motion: Option<Motion>,
}

impl KanbanBoard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        KanbanBoard {
            id: id.into(),
            columns: Vec::new(),
            on_move: None,
            motion: None,
        }
    }

    /// How the columns arrive.
    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn columns(mut self, columns: impl IntoIterator<Item = KanbanColumn>) -> Self {
        self.columns.extend(columns);
        self
    }

    pub fn on_move(mut self, f: impl Fn(&KanbanMove, &mut Window, &mut App) + 'static) -> Self {
        self.on_move = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for KanbanBoard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let columns = self.columns.len();
        let board = self.id;
        let on_move = self.on_move;
        let drop_to = |column: SharedString, before: Option<SharedString>| {
            let on_move = on_move.clone();
            let board = board.clone();
            move |drag: &CardDrag, window: &mut Window, cx: &mut App| {
                if drag.board != board {
                    return;
                }
                if let Some(f) = &on_move {
                    let mv = KanbanMove {
                        card: drag.card.clone(),
                        column: column.clone(),
                        before: before.clone(),
                    };
                    f(&mv, window, cx);
                }
            }
        };

        let mut row = div()
            .id(board.clone())
            .flex()
            .items_start()
            .gap_3()
            .w_full()
            .overflow_x_scroll();
        for (place, column) in self.columns.into_iter().enumerate() {
            let column_id = column.id.clone();
            let count = column.cards.len();
            let mut list = div()
                .id(sub_id(&board, format!("col-{column_id}")))
                .flex()
                .flex_col()
                .flex_none()
                .gap_2()
                .p_2()
                .w(px(220.0))
                .min_h(px(120.0))
                .rounded(px(t.radius + 2.0))
                .border_1()
                .border_color(t.border)
                .bg(t.surface_sunken)
                .drag_over::<CardDrag>({
                    let (tint, edge) = (t.soft(Tone::Accent), t.accent);
                    move |s, _, _, _| s.bg(tint).border_color(edge)
                })
                .on_drop::<CardDrag>(drop_to(column_id.clone(), None))
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .px_1()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(column.title)
                        .child(div().text_color(t.fg_subtle).child(count.to_string())),
                );
            for card in column.cards {
                let drag = CardDrag {
                    board: board.clone(),
                    card: card.id.clone(),
                    title: card.title.clone(),
                };
                let item = div()
                    .id(sub_id(&board, format!("card-{}", card.id)))
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap_1()
                    .p_3()
                    .rounded(px(t.radius))
                    .border_1()
                    .border_color(t.border)
                    .bg(t.surface)
                    .cursor_grab()
                    .hover(|s| s.border_color(t.border_strong).shadow(t.shadow_md()))
                    .child(div().font_weight(FontWeight::MEDIUM).child(card.title))
                    .when_some(card.description, |d, text| {
                        d.child(div().text_size(px(12.0)).text_color(t.fg_muted).child(text))
                    })
                    .when_some(card.tag, |d, (text, tone)| {
                        d.child(div().flex().child(Badge::new(text).tone(tone)))
                    })
                    .on_drag(drag, |drag, _, _, cx| cx.new(|_| drag.clone()))
                    .drag_over::<CardDrag>({
                        let edge = t.accent;
                        move |s, _, _, _| s.border_t(px(3.0)).border_color(edge)
                    })
                    .on_drop::<CardDrag>(drop_to(column_id.clone(), Some(card.id.clone())));
                // Keyed by column as well, so a card settles in when it changes column.
                list = list.child(item.with_animation(
                    sub_id(&board, format!("land-{column_id}-{}", card.id)),
                    motion::once(300),
                    |d, v| d.opacity(0.3 + 0.7 * v).top(px(-8.0 * (1.0 - v))),
                ));
            }
            let slot = div().relative().flex_none().child(list);
            row = row.child(arrive(
                &view,
                how,
                format!("column-{place}"),
                place,
                columns,
                slot,
            ));
        }
        div().relative().w_full().child(view.probe()).child(row)
    }
}

// ---------------------------------------------------------------- SortableList

#[derive(Clone)]
pub struct SortableItem {
    pub key: SharedString,
    pub label: SharedString,
    pub detail: Option<SharedString>,
    pub icon: Option<SharedString>,
}

impl SortableItem {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        SortableItem {
            key: key.into(),
            label: label.into(),
            detail: None,
            icon: None,
        }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

/// Move one entry of a list to another place.
pub fn move_item<T>(list: &mut Vec<T>, from: usize, to: usize) {
    if from < list.len() && to < list.len() {
        let item = list.remove(from);
        list.insert(to, item);
    }
}

#[derive(Clone)]
struct SortDrag {
    list: ElementId,
    key: SharedString,
    label: SharedString,
}

impl Render for SortDrag {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ghost(self.label.clone(), cx)
    }
}

struct SortState {
    dragging: Option<SharedString>,
    /// Counts renders, so only one move is asked for between two of them.
    frame: u64,
    asked: u64,
}

/// Rows reordered by dragging; the others glide out of the way. The caller owns the order.
#[derive(IntoElement)]
pub struct SortableList {
    id: ElementId,
    items: Vec<SortableItem>,
    row_height: f32,
    on_reorder: Option<ValueHandler<(usize, usize)>>,
    motion: Option<Motion>,
}

impl SortableList {
    pub fn new(id: impl Into<ElementId>) -> Self {
        SortableList {
            id: id.into(),
            items: Vec::new(),
            row_height: 46.0,
            on_reorder: None,
            motion: None,
        }
    }

    pub fn items(mut self, items: impl IntoIterator<Item = SortableItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height;
        self
    }

    /// Called with `(from, to)`; see [`move_item`].
    pub fn on_reorder(mut self, f: impl Fn(&(usize, usize), &mut Window, &mut App) + 'static) -> Self {
        self.on_reorder = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for SortableList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let state = keyed(sub_id(&self.id, "sort"), window, cx, || SortState {
            dragging: None,
            frame: 0,
            asked: 0,
        });
        let frame = state.update(cx, |s, _| {
            s.frame += 1;
            s.frame
        });
        let dragging = state.read(cx).dragging.clone().filter(|_| cx.has_active_drag());
        let count = self.items.len();
        let height = self.row_height;
        let step = height + 8.0;
        let keys: Vec<SharedString> = self.items.iter().map(|i| i.key.clone()).collect();
        let list_id = self.id.clone();
        let on_reorder = self.on_reorder;
        let move_state = state.clone();

        let how = self.motion.unwrap_or_else(|| defaults(cx));
        let view = on_view(&self.id, window, cx);
        let mut list = div()
            .relative()
            .flex_none()
            .w_full()
            .h(px(step * count as f32))
            .child(view.probe());
        for (ix, item) in self.items.into_iter().enumerate() {
            let held = dragging.as_ref() == Some(&item.key);
            let drag = SortDrag {
                list: self.id.clone(),
                key: item.key.clone(),
                label: item.label.clone(),
            };
            let state = state.clone();
            let row = div()
                .id(sub_id(&self.id, format!("row-{}", item.key)))
                .flex()
                .items_center()
                .gap_3()
                .h(px(height))
                .px_3()
                .rounded(px(t.radius))
                .border_1()
                .border_color(if held { t.accent } else { t.border })
                .bg(t.surface)
                .cursor_grab()
                .when(held, |d| d.opacity(0.45))
                .hover(|s| s.bg(t.surface_raised))
                .child(Icon::new("grip-vertical").size(14.0).color(t.fg_subtle))
                .when_some(item.icon, |d, name| {
                    d.child(Icon::new(name).size(15.0).color(t.accent))
                })
                .child(div().flex_1().min_w_0().truncate().child(item.label))
                .when_some(item.detail, |d, detail| {
                    d.child(div().text_size(px(11.0)).text_color(t.fg_subtle).child(detail))
                })
                .on_drag(drag, move |drag, _, _, cx| {
                    let key = drag.key.clone();
                    update(&state, cx, |s| s.dragging = Some(key));
                    cx.new(|_| drag.clone())
                });
            let part = format!("in-{}", item.key);
            let row = arrive(&view, how, part, ix, count, div().relative().child(row));
            list = list.child(div().absolute().left_0().w_full().child(row).with_spring(
                sub_id(&self.id, format!("slot-{}", item.key)),
                motion::spring(motion::SMOOTH, ix as f32 * step),
                |d, v| d.top(px(v)),
            ));
        }
        list.on_drag_move::<SortDrag>(move |e: &DragMoveEvent<SortDrag>, window, cx| {
            let drag = e.drag(cx);
            if drag.list != list_id || count == 0 {
                return;
            }
            let Some(from) = keys.iter().position(|k| *k == drag.key) else {
                return;
            };
            let y = e.event.position.y.as_f32() - e.bounds.origin.y.as_f32();
            let to = ((y / step).max(0.0) as usize).min(count - 1);
            if from == to || move_state.read(cx).asked == frame {
                return;
            }
            move_state.update(cx, |s, _| s.asked = frame);
            if let Some(f) = &on_reorder {
                f(&(from, to), window, cx);
            }
        })
    }
}

// ---------------------------------------------------------------- SwipeRow

/// A button hidden behind a [`SwipeRow`].
pub struct SwipeAction {
    icon: SharedString,
    label: SharedString,
    tone: Tone,
    on_click: Handler,
}

impl SwipeAction {
    pub fn new(
        icon: impl Into<SharedString>,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        SwipeAction {
            icon: icon.into(),
            label: label.into(),
            tone: Tone::Accent,
            on_click: Rc::new(on_click),
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

#[derive(Default)]
struct SwipeState {
    offset: f32,
    /// Pointer x and offset when the drag began.
    start: Option<(f32, f32)>,
}

/// Drag a row to the left to reveal its actions.
#[derive(IntoElement)]
pub struct SwipeRow {
    id: ElementId,
    actions: Vec<SwipeAction>,
    motion: Option<Motion>,
    index: (usize, usize),
    children: Vec<AnyElement>,
}

impl SwipeRow {
    pub fn new(id: impl Into<ElementId>) -> Self {
        SwipeRow {
            id: id.into(),
            actions: Vec::new(),
            motion: None,
            index: (0, 1),
            children: Vec::new(),
        }
    }

    pub fn motion(mut self, motion: Motion) -> Self {
        self.motion = Some(motion);
        self
    }

    /// Arrive as row `index` of `count`.
    pub fn index(mut self, index: usize, count: usize) -> Self {
        self.index = (index, count);
        self
    }

    pub fn action(mut self, action: SwipeAction) -> Self {
        self.actions.push(action);
        self
    }
}

impl ParentElement for SwipeRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SwipeRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        const ACTION: f32 = 72.0;
        let t = cx.theme().clone();
        let state = keyed(sub_id(&self.id, "swipe"), window, cx, SwipeState::default);
        let offset = state.read(cx).offset;
        let reveal = ACTION * self.actions.len() as f32;

        let mut behind = div().absolute().top_0().right_0().h_full().flex().justify_end();
        for (ix, action) in self.actions.into_iter().enumerate() {
            let state = state.clone();
            let click = action.on_click;
            behind = behind.child(
                div()
                    .id(sub_id(&self.id, format!("action-{ix}")))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .w(px(ACTION))
                    .h_full()
                    .cursor_pointer()
                    .bg(t.tone(action.tone))
                    .text_color(t.accent_fg)
                    .text_size(px(11.0))
                    .hover(|s| s.opacity(0.85))
                    .child(Icon::new(action.icon).size(16.0).color(t.accent_fg))
                    .child(action.label)
                    .on_click(move |_, window, cx| {
                        update(&state, cx, |s| s.offset = 0.0);
                        click(window, cx);
                    }),
            );
        }

        let release = move |state: &Entity<SwipeState>, cx: &mut App| {
            if state.read(cx).start.is_some() {
                update(state, cx, |s| {
                    s.start = None;
                    s.offset = if s.offset < -reveal / 2.0 { -reveal } else { 0.0 };
                });
            }
        };
        let (down, moving, up, up_out) = (state.clone(), state.clone(), state.clone(), state);
        let front = div()
            .relative()
            .flex()
            .items_center()
            .gap_3()
            .px_3()
            .py_2()
            .min_h(px(52.0))
            .bg(t.surface)
            .cursor_grab()
            .occlude()
            .children(self.children)
            .on_mouse_down(MouseButton::Left, move |e, _, cx| {
                let x = e.position.x.as_f32();
                update(&down, cx, |s| s.start = Some((x, s.offset)));
            })
            .on_mouse_move(move |e, _, cx| {
                let Some((from, base)) = moving.read(cx).start else {
                    return;
                };
                if e.pressed_button != Some(MouseButton::Left) {
                    release(&moving, cx);
                    return;
                }
                let next = (base + e.position.x.as_f32() - from).clamp(-reveal - 24.0, 0.0);
                update(&moving, cx, |s| s.offset = next);
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| release(&up, cx))
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| release(&up_out, cx));

        let frame = div()
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .overflow_hidden()
            .rounded(px(t.radius))
            .border_1()
            .border_color(t.border)
            .child(behind)
            .child(front.with_spring(
                sub_id(&self.id, "slide"),
                motion::spring(motion::SNAPPY, offset),
                |d, v| d.left(px(v)),
            ));
        appear(
            sub_id(&self.id, "appear"),
            self.motion,
            self.index.0,
            self.index.1,
        )
        .child(frame)
    }
}

#[cfg(test)]
mod cell_tests {
    use super::*;

    #[test]
    fn a_custom_cell_sorts_by_its_key() {
        let big = Cell::custom("9", |_, _| div()).sort_key(90.0);
        let small = Cell::custom("10", |_, _| div()).sort_key(10.0);
        // Text order would put "10" first.
        assert_eq!(big.order(&small), std::cmp::Ordering::Greater);
    }
}
