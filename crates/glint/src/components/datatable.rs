//! [`DataGrid`]: a table for large and remote data. Only the rows and columns in view are drawn.
//!
//! The engine (virtualisation, sideways scrolling, column resize and reorder, frozen columns,
//! arrow keys) is `gpui-component`'s `DataTable` (Apache-2.0); this file gives it Glint's look,
//! a data source, stable row keys, events the app can hold, menus and CSV export.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use gpui::{
    AnyElement, Context, KeyDownEvent, MouseDownEvent, Stateful, Subscription,
};
use gpui_kit::component::{
    Sizable as _, Size as KitSize, Theme as KitTheme,
    table::{Column as KitColumn, ColumnSort, DataTable as KitTable, TableDelegate, TableEvent, TableState},
};

use crate::components::button::{Button, ButtonVariant, Size};
use crate::components::data::{Cell, Column, ColumnAlign, Density, tick};
use crate::components::overlays::{MenuAnchor, MenuItem, menu};
use crate::prelude::*;
use crate::state::{sub_id, update};

/// Where a [`DataGrid`] gets its rows. Only the rows on screen are asked for their cells,
/// so a source can be very large or fetch as it goes.
pub trait GridSource: 'static {
    /// How many rows there are now.
    fn rows(&self) -> usize;

    /// What the row is known by in selection and events. It should stay with the row when
    /// rows are added or reordered; the position is used if this is not overridden.
    fn key(&self, row: usize) -> SharedString {
        row.to_string().into()
    }

    /// The value in `row` of the column named `column` (see [`Column::name`]).
    fn cell(&self, row: usize, column: &str) -> Cell;
}

/// Rows handed to the grid one at a time with [`DataGrid::row`].
struct Rows {
    columns: Vec<SharedString>,
    rows: Vec<(SharedString, Vec<Cell>)>,
}

impl GridSource for Rows {
    fn rows(&self) -> usize {
        self.rows.len()
    }

    fn key(&self, row: usize) -> SharedString {
        self.rows[row].0.clone()
    }

    fn cell(&self, row: usize, column: &str) -> Cell {
        let at = self.columns.iter().position(|c| c.as_ref() == column);
        at.and_then(|at| self.rows[row].1.get(at))
            .cloned()
            .unwrap_or_else(|| "".into())
    }
}

/// The column a grid is sorted by.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GridSort {
    /// [`Column::name`] of the column.
    pub column: SharedString,
    pub ascending: bool,
}

impl GridSort {
    /// Sorted by `column`.
    pub fn new(column: impl Into<SharedString>, ascending: bool) -> Self {
        GridSort {
            column: column.into(),
            ascending,
        }
    }

    /// What a click on `column`'s header leads to: up, then down, then unsorted.
    fn next(current: Option<&GridSort>, column: &SharedString) -> Option<GridSort> {
        match current {
            Some(s) if &s.column == column => s.ascending.then(|| GridSort::new(column.clone(), false)),
            _ => Some(GridSort::new(column.clone(), true)),
        }
    }
}

/// The columns as CSV (RFC 4180), with a header line and every row of the source.
///
/// Text that a spreadsheet would run as a formula is kept as text with a leading `'`.
pub fn to_csv(columns: &[Column], source: &dyn GridSource) -> String {
    fn field(text: &str, number: bool) -> String {
        let text = if !number && text.starts_with(['=', '+', '-', '@', '\t', '\r']) {
            format!("'{text}")
        } else {
            text.to_string()
        };
        if text.contains([',', '"', '\n', '\r']) {
            format!("\"{}\"", text.replace('"', "\"\""))
        } else {
            text
        }
    }
    let mut out = columns
        .iter()
        .map(|c| field(&c.title, false))
        .collect::<Vec<_>>()
        .join(",");
    for row in 0..source.rows() {
        out.push_str("\r\n");
        let line = columns
            .iter()
            .map(|c| {
                let cell = source.cell(row, c.name());
                field(&cell.text, cell.number.is_some())
            })
            .collect::<Vec<_>>()
            .join(",");
        out.push_str(&line);
    }
    out
}

type Keys = ValueHandler<Vec<SharedString>>;
type Menus = Rc<dyn Fn(&SharedString, &mut Window, &mut App) -> Vec<MenuItem>>;
type Empty = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type ColumnWidths = ValueHandler<Vec<(SharedString, f32)>>;

#[derive(Default, Clone)]
struct Events {
    on_select: Option<Keys>,
    pointer_only: bool,
    on_sort: Option<ValueHandler<Option<GridSort>>>,
    on_open: Option<ValueHandler<SharedString>>,
    on_columns: Option<ColumnWidths>,
    on_load_more: Option<Handler>,
    menus: Option<Menus>,
    empty: Option<Empty>,
}

/// One column as the grid holds it: `None` is the tick box column.
struct Slot {
    column: Option<Column>,
    width: f32,
}

impl Slot {
    fn name(&self) -> SharedString {
        self.column.as_ref().map(|c| c.name().clone()).unwrap_or_default()
    }
}

struct Delegate {
    id: ElementId,
    source: Rc<dyn GridSource>,
    declared: Vec<Column>,
    slots: Vec<Slot>,
    selectable: bool,
    selected: BTreeSet<SharedString>,
    controlled: bool,
    /// Source positions in the order shown; `None` is the source's own order.
    order: Option<Vec<usize>>,
    /// What `order` was made from.
    ordered_for: Option<(usize, usize, Option<GridSort>)>,
    /// First shown position and how many are shown.
    window: (usize, usize),
    sort: Option<GridSort>,
    sort_controlled: bool,
    loading: bool,
    has_more: bool,
    /// Row count at the last request, so one is made for each batch.
    asked_at: Option<usize>,
    events: Events,
    /// The open context menu: whether it shows, where, and its rows.
    menu: (bool, Point<Pixels>, Rc<Vec<MenuItem>>),
    /// The header needs building again.
    stale: bool,
    /// The next cleared cursor is our own doing.
    quiet_clear: bool,
    cursor: Option<SharedString>,
    /// Set while a mouse press is being handled.
    pointer: Rc<std::cell::Cell<bool>>,
}

impl Delegate {
    fn source_row(&self, row: usize) -> usize {
        let at = self.window.0 + row;
        self.order.as_ref().map_or(at, |o| o[at])
    }

    fn key_at(&self, row: usize) -> Option<SharedString> {
        (row < self.window.1).then(|| self.source.key(self.source_row(row)))
    }

    fn report(&self, keys: Vec<SharedString>, window: &mut Window, cx: &mut App) {
        if let Some(f) = self.events.on_select.clone() {
            f(&keys, window, cx);
        }
    }

    fn toggle(&mut self, key: SharedString, window: &mut Window, cx: &mut App) {
        let mut next = self.selected.clone();
        if !next.remove(&key) {
            next.insert(key);
        }
        self.select(next, window, cx);
    }

    fn select(&mut self, next: BTreeSet<SharedString>, window: &mut Window, cx: &mut App) {
        if next == self.selected {
            return;
        }
        let keys = next.iter().cloned().collect();
        if !self.controlled {
            self.selected = next;
        }
        self.report(keys, window, cx);
        window.refresh();
    }

    /// Move this column's sort on: up, down, none.
    fn sort_by(&mut self, col_ix: usize, window: &mut Window, cx: &mut App) {
        let name = self.slots[col_ix].name();
        let next = GridSort::next(self.sort.as_ref(), &name);
        if !self.sort_controlled {
            self.sort = next.clone();
        }
        self.stale = true;
        if let Some(f) = self.events.on_sort.clone() {
            f(&next, window, cx);
        }
        window.refresh();
    }

    fn every_key(&self) -> BTreeSet<SharedString> {
        (0..self.source.rows()).map(|r| self.source.key(r)).collect()
    }

    /// Make the slots again, keeping the order and widths the user has set.
    fn set_columns(&mut self, columns: Vec<Column>, selectable: bool) -> bool {
        if columns == self.declared && selectable == self.selectable {
            return false;
        }
        let old = std::mem::take(&mut self.slots);
        let mut slots: Vec<Slot> = columns
            .iter()
            .map(|c| {
                let kept = old.iter().find(|s| {
                    s.column
                        .as_ref()
                        .is_some_and(|o| o.name() == c.name() && o.width == c.width)
                });
                Slot {
                    column: Some(c.clone()),
                    width: kept.map_or(c.width.unwrap_or(160.0), |s| s.width),
                }
            })
            .collect();
        // The user's order, with new columns after the known ones.
        slots.sort_by_key(|s| {
            old.iter()
                .position(|o| o.column.is_some() && o.name() == s.name())
                .unwrap_or(usize::MAX)
        });
        // Frozen columns have to come first.
        slots.sort_by_key(|s| !s.column.as_ref().is_some_and(|c| c.frozen));
        if selectable {
            slots.insert(
                0,
                Slot {
                    column: None,
                    width: 44.0,
                },
            );
        }
        self.slots = slots;
        self.declared = columns;
        self.selectable = selectable;
        true
    }

    fn arrange(&mut self, local_sort: bool, page: Option<(usize, usize)>) {
        let len = self.source.rows();
        let sort = self.sort.clone().filter(|_| local_sort);
        let from = (Rc::as_ptr(&self.source) as *const u8 as usize, len, sort.clone());
        if self.ordered_for.as_ref() != Some(&from) {
            self.order = sort.map(|sort| {
                let cells: Vec<Cell> = (0..len)
                    .map(|r| self.source.cell(r, &sort.column))
                    .collect();
                let mut order: Vec<usize> = (0..len).collect();
                order.sort_by(|&a, &b| {
                    let ord = cells[a].order(&cells[b]);
                    if sort.ascending { ord } else { ord.reverse() }
                });
                order
            });
            self.ordered_for = Some(from);
        }
        self.window = match page {
            Some((page, size)) => {
                let start = (page * size).min(len);
                (start, size.min(len - start))
            }
            None => (0, len),
        };
    }
}

impl TableDelegate for Delegate {
    fn columns_count(&self, _: &App) -> usize {
        self.slots.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.window.1
    }

    fn column(&self, col_ix: usize, _: &App) -> KitColumn {
        let slot = &self.slots[col_ix];
        let Some(column) = &slot.column else {
            return KitColumn::new("glint-select", "")
                .width(px(slot.width))
                .fixed_left()
                .resizable(false)
                .movable(false)
                .selectable(false);
        };
        let mut kit = KitColumn::new(column.name().clone(), column.title.clone())
            .min_width(px(column.min_width))
            .max_width(px(column.max_width))
            .width(px(slot.width))
            .resizable(column.resizable)
            .movable(column.movable);
        kit = match column.align {
            ColumnAlign::Left => kit,
            ColumnAlign::Center => kit.text_center(),
            ColumnAlign::Right => kit.text_right(),
        };
        if column.frozen {
            kit = kit.fixed_left();
        }
        if column.sortable {
            kit = kit.sort(match &self.sort {
                Some(s) if &s.column == column.name() && s.ascending => ColumnSort::Ascending,
                Some(s) if &s.column == column.name() => ColumnSort::Descending,
                _ => ColumnSort::Default,
            });
        }
        kit
    }

    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let t = cx.theme().clone();
        let Some(column) = &self.slots[col_ix].column else {
            let rows = self.source.rows();
            let all = rows > 0 && self.selected.len() >= rows;
            let some = !all && !self.selected.is_empty();
            return div()
                .id(sub_id(&self.id, "all"))
                .flex()
                .justify_center()
                .w_full()
                .cursor_pointer()
                .child(tick(all, some, &t))
                .on_click(cx.listener(move |table, _, window, cx| {
                    cx.stop_propagation();
                    let delegate = table.delegate_mut();
                    let next = if all {
                        BTreeSet::new()
                    } else {
                        delegate.every_key()
                    };
                    delegate.select(next, window, cx);
                    cx.notify();
                }))
                .into_any_element();
        };
        let sortable = column.sortable;
        div()
            .id(sub_id(&self.id, format!("head-{}", column.name())))
            .w_full()
            .truncate()
            .text_size(px(12.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(t.fg_muted)
            .child(column.title.clone())
            // The whole title sorts, not only the icon beside it.
            .when(sortable, |d| {
                d.cursor_pointer()
                    .hover(|s| s.text_color(t.fg))
                    .on_click(cx.listener(move |table, _, window, cx| {
                        table.delegate_mut().sort_by(col_ix, window, cx);
                        cx.notify();
                    }))
            })
            .into_any_element()
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> Stateful<gpui::Div> {
        let t = cx.theme().clone();
        let Some(key) = self.key_at(row_ix) else {
            // The kit draws blank rows below the data when striped.
            return div().id(("grid-blank", row_ix));
        };
        let on = self.selected.contains(&key);
        let row = div()
            .id(ElementId::Name(format!("grid-row-{key}").into()))
            .when(on, |d| d.bg(t.soft(Tone::Accent)));
        if self.events.menus.is_none() {
            return row;
        }
        row.on_mouse_down(
            MouseButton::Right,
            cx.listener(move |table, e: &MouseDownEvent, window, cx| {
                let Some(menus) = table.delegate().events.menus.clone() else {
                    return;
                };
                let items = menus(&key, window, cx);
                if !items.is_empty() {
                    table.delegate_mut().menu = (true, e.position, Rc::new(items));
                    cx.notify();
                    window.refresh();
                }
            }),
        )
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let t = cx.theme().clone();
        if row_ix >= self.window.1 {
            return div().into_any_element();
        }
        let row = self.source_row(row_ix);
        let slot = &self.slots[col_ix];
        let Some(column) = &slot.column else {
            let key = self.source.key(row);
            let on = self.selected.contains(&key);
            return div()
                .id(ElementId::Name(format!("{}-tick-{key}", self.id).into()))
                .flex()
                .justify_center()
                .w_full()
                .cursor_pointer()
                .child(tick(on, false, &t))
                .on_click(cx.listener(move |table, _, window, cx| {
                    cx.stop_propagation();
                    table.delegate_mut().toggle(key.clone(), window, cx);
                    cx.notify();
                }))
                .into_any_element();
        };
        let cell = self.source.cell(row, column.name());
        let align = column.align;
        div()
            .flex()
            .items_center()
            .w_full()
            .min_w_0()
            .map(|d| match align {
                ColumnAlign::Left => d,
                ColumnAlign::Center => d.justify_center(),
                ColumnAlign::Right => d.justify_end(),
            })
            .map(|d| match &cell.draw {
                Some(draw) => d.child(draw(window, cx)),
                None => d.child(div().truncate().child(cell.text.clone())),
            })
            .into_any_element()
    }

    fn cell_text(&self, row_ix: usize, col_ix: usize, _: &App) -> String {
        match &self.slots[col_ix].column {
            Some(column) if row_ix < self.window.1 => self
                .source
                .cell(self.source_row(row_ix), column.name())
                .text
                .to_string(),
            _ => String::new(),
        }
    }

    fn perform_sort(
        &mut self,
        col_ix: usize,
        _: ColumnSort,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
        self.sort_by(col_ix, window, cx);
    }

    fn move_column(
        &mut self,
        col_ix: usize,
        to_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) {
        let slot = self.slots.remove(col_ix);
        self.slots.insert(to_ix, slot);
    }

    fn render_empty(
        &mut self,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let t = cx.theme().clone();
        let content = match self.events.empty.clone() {
            Some(empty) => empty(window, cx),
            None => div()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .text_color(t.fg_subtle)
                .child(Icon::new("inbox").size(28.0).color(t.fg_subtle))
                .child("Nothing to show")
                .into_any_element(),
        };
        div()
            .flex()
            .size_full()
            .items_center()
            .justify_center()
            .child(content)
    }

    fn loading(&self, _: &App) -> bool {
        self.loading
    }

    fn has_more(&self, _: &App) -> bool {
        self.has_more
    }

    fn load_more(&mut self, window: &mut Window, cx: &mut Context<TableState<Self>>) {
        let len = self.source.rows();
        if self.asked_at == Some(len) {
            return;
        }
        self.asked_at = Some(len);
        if let Some(f) = self.events.on_load_more.clone() {
            f(window, cx);
        }
    }
}

struct Holder {
    table: Entity<TableState<Delegate>>,
    scrolled: Option<usize>,
    page: usize,
    _events: Subscription,
}

fn hold(delegate: Delegate, window: &mut Window, cx: &mut Context<Holder>) -> Holder {
    let table = cx.new(|cx| {
        TableState::new(delegate, window, cx)
            .col_selectable(false)
            .loop_selection(false)
    });
    let events = cx.subscribe_in(&table, window, |_, table, event: &TableEvent, window, cx| {
        table.update(cx, |table, cx| match event {
            TableEvent::SelectRow(row) => {
                let delegate = table.delegate_mut();
                delegate.cursor = delegate.key_at(*row);
                let allowed = !delegate.events.pointer_only || delegate.pointer.get();
                if let (false, true, Some(key)) = (delegate.selectable, allowed, delegate.cursor.clone()) {
                    delegate.select(BTreeSet::from([key]), window, cx);
                }
                cx.notify();
            }
            TableEvent::DoubleClickedRow(row) => {
                let delegate = table.delegate();
                if let (Some(key), Some(f)) = (delegate.key_at(*row), delegate.events.on_open.clone()) {
                    f(&key, window, cx);
                }
            }
            TableEvent::ClearSelection => {
                let delegate = table.delegate_mut();
                delegate.cursor = None;
                if !std::mem::take(&mut delegate.quiet_clear) {
                    delegate.select(BTreeSet::new(), window, cx);
                }
                cx.notify();
            }
            TableEvent::ColumnWidthsChanged(widths) => {
                let delegate = table.delegate_mut();
                for (slot, width) in delegate.slots.iter_mut().zip(widths) {
                    slot.width = f32::from(*width);
                }
                report_columns(delegate, window, cx);
            }
            TableEvent::MoveColumn(..) => report_columns(table.delegate(), window, cx),
            _ => {}
        });
    });
    Holder {
        table,
        scrolled: None,
        page: 0,
        _events: events,
    }
}

fn report_columns(delegate: &Delegate, window: &mut Window, cx: &mut App) {
    if let Some(f) = delegate.events.on_columns.clone() {
        let list: Vec<(SharedString, f32)> = delegate
            .slots
            .iter()
            .filter(|s| s.column.is_some())
            .map(|s| (s.name(), s.width))
            .collect();
        f(&list, window, cx);
    }
}

/// Give the kit's table the Glint theme's colours.
fn dress(cx: &mut App) {
    let t = cx.theme().clone();
    let hover = t.surface_raised;
    let selected = t.accent.opacity(0.12);
    let stripe = t.surface_raised.opacity(0.55);
    let kit = KitTheme::global(cx);
    if kit.table == t.surface
        && kit.table_head == t.surface_raised
        && kit.table_active_border == t.accent
    {
        return;
    }
    let kit = KitTheme::global_mut(cx);
    kit.table = t.surface;
    kit.table_head = t.surface_raised;
    kit.table_head_foreground = t.fg_muted;
    kit.table_row_border = t.border;
    kit.table_hover = hover;
    kit.table_even = stripe;
    kit.table_active = selected;
    kit.table_active_border = t.accent;
    kit.tokens.table = t.surface.into();
    kit.tokens.table_head = t.surface_raised.into();
    kit.tokens.table_hover = hover.into();
    kit.tokens.table_even = stripe.into();
    kit.tokens.table_active = selected.into();
}

/// A virtualised table for large or remote data.
///
/// Give it columns and either rows ([`DataGrid::row`]) or a [`GridSource`]. Columns can be
/// resized, dragged into another order and frozen; a table wider than its frame scrolls
/// sideways. Up, Down, Home, End, Page Up and Page Down move the cursor, Space ticks the row
/// under it, Enter opens it and Escape clears.
///
/// Selection, sort and page are remembered by the grid unless you pass them in
/// ([`DataGrid::selected`], [`DataGrid::sort`], [`DataGrid::page`]).
#[derive(IntoElement)]
pub struct DataGrid {
    id: ElementId,
    columns: Vec<Column>,
    rows: Vec<(SharedString, Vec<Cell>)>,
    source: Option<Rc<dyn GridSource>>,
    height: f32,
    density: Density,
    striped: bool,
    bordered: bool,
    selectable: bool,
    selected: Option<Vec<SharedString>>,
    sort: Option<Option<GridSort>>,
    page: Option<(usize, usize)>,
    page_size: Option<usize>,
    on_page: Option<ValueHandler<usize>>,
    loading: bool,
    loading_more: bool,
    has_more: bool,
    scroll_to: Option<usize>,
    events: Events,
}

impl DataGrid {
    /// An empty grid.
    pub fn new(id: impl Into<ElementId>) -> Self {
        DataGrid {
            id: id.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            source: None,
            height: 320.0,
            density: Density::Cozy,
            striped: false,
            bordered: true,
            selectable: false,
            selected: None,
            sort: None,
            page: None,
            page_size: None,
            on_page: None,
            loading: false,
            loading_more: false,
            has_more: false,
            scroll_to: None,
            events: Events::default(),
        }
    }

    /// Add a column. A column without a width is 160 wide.
    pub fn column(mut self, column: Column) -> Self {
        self.columns.push(column);
        self
    }

    /// Add a row with its key; cells in the order the columns were added.
    pub fn row(mut self, key: impl Into<SharedString>, cells: impl IntoIterator<Item = Cell>) -> Self {
        self.rows.push((key.into(), cells.into_iter().collect()));
        self
    }

    /// Take rows from a data source instead. Keep the `Rc` between frames so that the grid
    /// does not sort it again every time.
    pub fn source(mut self, source: Rc<dyn GridSource>) -> Self {
        self.source = Some(source);
        self
    }

    /// Height of the whole grid body, header included.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Row height.
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Tint every other row.
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// A frame around the grid (on by default).
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Tick boxes, so that many rows can be selected. Without this one row is, by clicking it.
    pub fn selectable(mut self) -> Self {
        self.selectable = true;
        self
    }

    /// Hold the selection yourself: the keys of the selected rows.
    pub fn selected<S: Into<SharedString>>(mut self, keys: impl IntoIterator<Item = S>) -> Self {
        self.selected = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    /// Called with the keys of the selected rows when the user changes them.
    pub fn on_select(
        mut self,
        f: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.events.on_select = Some(Rc::new(f));
        self
    }

    /// Report a selection (`on_select`) only for a click, not when the arrow keys move the
    /// highlight. Without it the arrows select too.
    pub fn select_on_click(mut self) -> Self {
        self.events.pointer_only = true;
        self
    }

    /// Hold the sort yourself.
    pub fn sort(mut self, sort: Option<GridSort>) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Called when a header asks for another sort. With this set the grid no longer sorts:
    /// the source is expected to give the rows in the new order.
    pub fn on_sort(
        mut self,
        f: impl Fn(&Option<GridSort>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.events.on_sort = Some(Rc::new(f));
        self
    }

    /// Show the rows in pages of this many; the grid keeps the page.
    pub fn page_size(mut self, size: usize) -> Self {
        self.page_size = Some(size.max(1));
        self
    }

    /// Remote pages: the source holds only page `page` (from 1) of `pages`.
    pub fn page(mut self, page: usize, pages: usize) -> Self {
        let pages = pages.max(1);
        self.page = Some((page.clamp(1, pages), pages));
        self
    }

    /// Called with the page (from 1) the user asks for.
    pub fn on_page(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_page = Some(Rc::new(f));
        self
    }

    /// Called with a row's key on double click or Enter.
    pub fn on_open(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.events.on_open = Some(Rc::new(f));
        self
    }

    /// Called with every column's key and width, in order, after a resize or a move.
    pub fn on_columns(
        mut self,
        f: impl Fn(&Vec<(SharedString, f32)>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.events.on_columns = Some(Rc::new(f));
        self
    }

    /// The rows of the menu opened by right-clicking a row.
    pub fn context_menu(
        mut self,
        f: impl Fn(&SharedString, &mut Window, &mut App) -> Vec<MenuItem> + 'static,
    ) -> Self {
        self.events.menus = Some(Rc::new(f));
        self
    }

    /// What to show when there are no rows.
    pub fn empty<E: IntoElement>(mut self, f: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self {
        self.events.empty = Some(Rc::new(move |window: &mut Window, cx: &mut App| {
            f(window, cx).into_any_element()
        }));
        self
    }

    /// Show placeholder rows while the data is on its way.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Ask for the next batch when the end comes near: set `more` while there is one.
    pub fn load_more(mut self, more: bool, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.has_more = more;
        self.events.on_load_more = Some(Rc::new(f));
        self
    }

    /// Say under the rows that the next batch is being fetched.
    pub fn loading_more(mut self, loading: bool) -> Self {
        self.loading_more = loading;
        self
    }

    /// Scroll to this row (position as shown) whenever the value changes.
    pub fn scroll_to(mut self, row: usize) -> Self {
        self.scroll_to = Some(row);
        self
    }
}

impl RenderOnce for DataGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        dress(cx);
        let t = cx.theme().clone();
        let id = self.id.clone();
        let source: Rc<dyn GridSource> = self.source.unwrap_or_else(|| {
            Rc::new(Rows {
                columns: self.columns.iter().map(|c| c.name().clone()).collect(),
                rows: self.rows,
            })
        });
        let pending = RefCell::new(Some(source.clone()));
        let holder = window.use_keyed_state(sub_id(&id, "grid"), cx, |window, cx| {
            let delegate = Delegate {
                id: id.clone(),
                source: pending.borrow_mut().take().expect("made once"),
                declared: Vec::new(),
                slots: Vec::new(),
                selectable: false,
                selected: BTreeSet::new(),
                controlled: false,
                order: None,
                ordered_for: None,
                window: (0, 0),
                sort: None,
                sort_controlled: false,
                loading: false,
                has_more: false,
                asked_at: None,
                events: Events::default(),
                menu: (false, Point::default(), Rc::default()),
                stale: true,
                quiet_clear: false,
                cursor: None,
                pointer: Rc::default(),
            };
            hold(delegate, window, cx)
        });
        let table = holder.read(cx).table.clone();

        let local_sort = self.events.on_sort.is_none();
        let size = self.page_size.filter(|_| self.page.is_none());
        let len = source.rows();
        let pages = size.map_or(1, |s| len.div_ceil(s).max(1));
        let local_page = holder.read(cx).page.min(pages - 1);
        let columns = self.columns;
        let selectable = self.selectable;
        let (selected, sort) = (self.selected, self.sort);
        let (events, loading, has_more) = (self.events, self.loading, self.has_more);
        table.update(cx, |table, cx| {
            let delegate = table.delegate_mut();
            delegate.source = source;
            delegate.events = events;
            delegate.loading = loading;
            delegate.has_more = has_more;
            delegate.controlled = selected.is_some();
            if let Some(keys) = selected {
                delegate.selected = keys.into_iter().collect();
            }
            delegate.sort_controlled = sort.is_some();
            if let Some(sort) = sort
                && delegate.sort != sort
            {
                delegate.sort = sort;
                delegate.stale = true;
            }
            let moved = delegate.set_columns(columns, selectable);
            let resorted = delegate.stale;
            delegate.arrange(local_sort, size.map(|s| (local_page, s)));
            // The cursor is a position: let go of it if another row is there now.
            let lost = delegate.cursor.is_some()
                && table.selected_row().and_then(|r| table.delegate().key_at(r)) != table.delegate().cursor;
            if moved || resorted {
                table.delegate_mut().stale = false;
                table.refresh(cx);
            }
            if lost && table.selected_row().is_some() {
                table.delegate_mut().quiet_clear = true;
                table.clear_selection(cx);
            }
        });
        if holder.read(cx).scrolled != self.scroll_to {
            if let Some(row) = self.scroll_to {
                table.update(cx, |table, cx| table.scroll_to_row(row, cx));
            }
            let to = self.scroll_to;
            holder.update(cx, |h, _| h.scrolled = to);
        }

        let (menu_open, menu_at, menu_items) = table.read(cx).delegate().menu.clone();
        let close: Handler = {
            let table = table.clone();
            Rc::new(move |window, cx| {
                table.update(cx, |table, cx| {
                    table.delegate_mut().menu.0 = false;
                    cx.notify();
                });
                window.refresh();
            })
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

        // The footer: counts, and the pager.
        let count = table.read(cx).delegate().selected.len();
        let remote = self.page;
        let pager = remote.or_else(|| size.map(|_| (local_page + 1, pages)));
        let footer = (pager.is_some() || selectable || self.loading_more).then(|| {
            let mut left = format!("{len} rows");
            if count > 0 {
                left = format!("{left}, {count} selected");
            }
            if self.loading_more {
                left = format!("{left}. Loading more\u{2026}");
            }
            let go = {
                let holder = holder.clone();
                let on_page = self.on_page.clone();
                Rc::new(move |page: usize, window: &mut Window, cx: &mut App| {
                    if remote.is_none() {
                        update(&holder, cx, |h| h.page = page - 1);
                    }
                    if let Some(f) = &on_page {
                        f(&page, window, cx);
                    }
                    window.refresh();
                })
            };
            div()
                .flex()
                .items_center()
                .justify_between()
                .px_3()
                .py_1()
                .text_size(px(12.0))
                .text_color(t.fg_muted)
                .child(left)
                .when_some(pager, |d, (page, pages)| {
                    let (back, next) = (go.clone(), go.clone());
                    d.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                Button::new(sub_id(&self.id, "prev"))
                                    .icon("chevron-left")
                                    .variant(ButtonVariant::Ghost)
                                    .size(Size::Sm)
                                    .disabled(page <= 1)
                                    .on_click(move |_, window, cx| back(page - 1, window, cx)),
                            )
                            .child(format!("Page {page} of {pages}"))
                            .child(
                                Button::new(sub_id(&self.id, "next"))
                                    .icon("chevron-right")
                                    .variant(ButtonVariant::Ghost)
                                    .size(Size::Sm)
                                    .disabled(page >= pages)
                                    .on_click(move |_, window, cx| next(page + 1, window, cx)),
                            ),
                    )
                })
        });

        let keys = table.clone();
        let pointer = table.read(cx).delegate().pointer.clone();
        let (press, release) = (pointer.clone(), pointer);
        let body = div()
            .id(sub_id(&self.id, "keys"))
            .capture_any_mouse_down(move |_, window, _| {
                press.set(true);
                // The selection event is handled before the next frame.
                let release = release.clone();
                window.on_next_frame(move |_, _| release.set(false));
            })
            .w_full()
            .h(px(self.height))
            .on_key_down(move |e: &KeyDownEvent, window, cx| {
                let key = e.keystroke.key.as_str();
                if key != "enter" && key != "space" {
                    return;
                }
                keys.update(cx, |table, cx| {
                    let Some(at) = table.selected_row() else {
                        return;
                    };
                    let delegate = table.delegate_mut();
                    let Some(row) = delegate.key_at(at) else {
                        return;
                    };
                    if key == "enter" {
                        if let Some(f) = delegate.events.on_open.clone() {
                            f(&row, window, cx);
                        }
                    } else if delegate.selectable {
                        delegate.toggle(row, window, cx);
                    }
                    cx.stop_propagation();
                    cx.notify();
                });
            })
            .child(
                KitTable::new(&table)
                    .bordered(false)
                    .stripe(self.striped)
                    .with_size(KitSize::Size(px(self.density.pick(30.0, 40.0, 52.0)))),
            );

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .overflow_hidden()
            .bg(t.surface)
            .when(self.bordered, |d| {
                d.rounded(px(t.radius)).border_1().border_color(t.border)
            })
            .child(body)
            .children(footer)
            .children(popup)
    }
}
