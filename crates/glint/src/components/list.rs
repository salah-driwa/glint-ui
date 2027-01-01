//! [`List`]: a virtualised list with sections, search and keyboard selection.
//!
//! Only the rows in view are drawn. The virtualisation is `gpui-component`'s virtual list
//! (Apache-2.0).

use std::rc::Rc;

use gpui::{KeyDownEvent, ScrollStrategy};
use gpui_kit::component::{
    VirtualListScrollHandle,
    input::{Enter, MoveDown, MoveUp},
    v_virtual_list,
};

use crate::input::{Input, text_state};
use crate::prelude::*;
use crate::scroll::{Scrollbar, ScrollbarStyle};
use crate::state::{keyed, sub_id, update};

/// One row of a [`List`].
#[derive(Clone)]
pub struct ListRow {
    key: SharedString,
    label: SharedString,
    detail: Option<SharedString>,
    icon: Option<SharedString>,
    keywords: Option<SharedString>,
    disabled: bool,
    height: Option<f32>,
}

impl ListRow {
    /// A row known by `key` in events, showing `label`.
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        ListRow {
            key: key.into(),
            label: label.into(),
            detail: None,
            icon: None,
            keywords: None,
            disabled: false,
            height: None,
        }
    }

    /// Small text at the end of the row.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Words the search also finds this row by.
    pub fn keywords(mut self, words: impl Into<SharedString>) -> Self {
        self.keywords = Some(words.into());
        self
    }

    /// A height of its own for this row, for rows of different sizes such as a two line entry
    /// beside a one line one. Without it the list's `row_height` applies.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Shown faded; cannot be picked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The key.
    pub fn key(&self) -> &SharedString {
        &self.key
    }

    /// The label.
    pub fn label(&self) -> &SharedString {
        &self.label
    }

    fn matches(&self, query: &str) -> bool {
        let has = |s: &SharedString| s.to_lowercase().contains(query);
        has(&self.label)
            || self.detail.as_ref().is_some_and(has)
            || self.keywords.as_ref().is_some_and(has)
    }
}

#[derive(Clone)]
enum Source {
    Held(Rc<Vec<ListRow>>),
    Made(usize, Rc<dyn Fn(usize) -> ListRow>),
}

impl Source {
    fn len(&self) -> usize {
        match self {
            Source::Held(rows) => rows.len(),
            Source::Made(count, _) => *count,
        }
    }

    fn get(&self, ix: usize) -> ListRow {
        match self {
            Source::Held(rows) => rows[ix].clone(),
            Source::Made(_, make) => make(ix),
        }
    }
}

struct Section {
    title: Option<SharedString>,
    source: Source,
}

/// The sections as they are shown: which rows of each pass the search.
struct Shown {
    sections: Vec<Section>,
    /// `None`: every row of the section.
    passed: Vec<Option<Vec<usize>>>,
    /// Where each section starts among all lines, headers included.
    starts: Vec<usize>,
    lines: usize,
}

enum Line {
    Header(SharedString),
    Row(ListRow),
}

impl Shown {
    fn new(sections: Vec<Section>, query: &str) -> Self {
        let passed: Vec<Option<Vec<usize>>> = sections
            .iter()
            .map(|s| {
                (!query.is_empty()).then(|| {
                    (0..s.source.len())
                        .filter(|&ix| s.source.get(ix).matches(query))
                        .collect()
                })
            })
            .collect();
        let mut starts = Vec::with_capacity(sections.len());
        let mut lines = 0;
        for (section, passed) in sections.iter().zip(&passed) {
            starts.push(lines);
            let rows = passed.as_ref().map_or(section.source.len(), Vec::len);
            if rows > 0 {
                lines += rows + usize::from(section.title.is_some());
            }
        }
        Shown {
            sections,
            passed,
            starts,
            lines,
        }
    }

    /// The section holding `line` and the line's place within it.
    fn place(&self, line: usize) -> (usize, usize) {
        // Empty sections share their start with the next one: take the last.
        let section = self.starts.partition_point(|&s| s <= line) - 1;
        (section, line - self.starts[section])
    }

    fn line(&self, line: usize) -> Line {
        let (section, mut at) = self.place(line);
        let s = &self.sections[section];
        if let Some(title) = &s.title {
            if at == 0 {
                return Line::Header(title.clone());
            }
            at -= 1;
        }
        let ix = self.passed[section].as_ref().map_or(at, |p| p[at]);
        Line::Row(s.source.get(ix))
    }

    /// A row's own height, looked up without making rows of a lazy source.
    fn height_at(&self, line: usize) -> Option<f32> {
        let (section, mut at) = self.place(line);
        let s = &self.sections[section];
        if s.title.is_some() {
            at = at.checked_sub(1)?;
        }
        let ix = self.passed[section].as_ref().map_or(at, |p| p[at]);
        match &s.source {
            Source::Held(rows) => rows.get(ix)?.height,
            Source::Made(..) => None,
        }
    }

    fn is_header(&self, line: usize) -> bool {
        let (section, at) = self.place(line);
        at == 0 && self.sections[section].title.is_some()
    }

    /// The first row that can be picked, looking from `from` in steps of `step`.
    fn pickable(&self, from: isize, step: isize) -> Option<(usize, ListRow)> {
        let mut line = from;
        while line >= 0 && (line as usize) < self.lines {
            if let Line::Row(row) = self.line(line as usize)
                && !row.disabled
            {
                return Some((line as usize, row));
            }
            line += step;
        }
        None
    }

    fn find(&self, key: &SharedString) -> Option<usize> {
        (0..self.lines).find(|&l| matches!(self.line(l), Line::Row(r) if &r.key == key))
    }
}

struct ListState {
    handle: VirtualListScrollHandle,
    /// The line under the cursor and its key.
    cursor: Option<(usize, SharedString)>,
    query: String,
}

type RowDraw = Rc<dyn Fn(&ListRow, bool, &mut Window, &mut App) -> AnyElement>;

struct Lines {
    shown: Shown,
    state: Entity<ListState>,
    id: ElementId,
    selected: Option<SharedString>,
    controlled: bool,
    on_select: Option<ValueHandler<SharedString>>,
    on_confirm: Option<ValueHandler<SharedString>>,
    draw: Option<RowDraw>,
    row_height: f32,
    header_height: f32,
}

impl Lines {
    fn cursor_line(&self, cx: &App) -> Option<usize> {
        let key = match &self.selected {
            Some(key) if self.controlled => key.clone(),
            _ => self.state.read(cx).cursor.as_ref()?.1.clone(),
        };
        // The remembered line is right unless the rows changed.
        if let Some((line, k)) = &self.state.read(cx).cursor
            && *k == key
            && *line < self.shown.lines
            && matches!(self.shown.line(*line), Line::Row(r) if r.key == key)
        {
            return Some(*line);
        }
        self.shown.find(&key)
    }

    fn pick(&self, line: usize, key: SharedString, window: &mut Window, cx: &mut App) {
        let handle = self.state.read(cx).handle.clone();
        // Keep the header in view with the first row of a section.
        let top = if line > 0 && self.shown.is_header(line - 1) {
            line - 1
        } else {
            line
        };
        handle.scroll_to_item(top, ScrollStrategy::Top);
        let changed = self.cursor_line(cx) != Some(line);
        update(&self.state, cx, |s| s.cursor = Some((line, key.clone())));
        if changed && let Some(f) = &self.on_select {
            f(&key, window, cx);
        }
        window.refresh();
    }

    fn step(&self, delta: isize, window: &mut Window, cx: &mut App) {
        let last = self.shown.lines.saturating_sub(1) as isize;
        let step = delta.signum();
        let from = match self.cursor_line(cx) {
            Some(at) => (at as isize + delta).clamp(0, last),
            None if step > 0 => 0,
            None => last,
        };
        let found = self
            .shown
            .pickable(from, step)
            // At an end, or on a header there: look back.
            .or_else(|| (delta.abs() > 1 || self.cursor_line(cx).is_none()).then(|| self.shown.pickable(from, -step)).flatten());
        if let Some((line, row)) = found {
            self.pick(line, row.key, window, cx);
        }
    }

    fn confirm(&self, window: &mut Window, cx: &mut App) {
        let Some(line) = self.cursor_line(cx) else {
            return;
        };
        if let (Line::Row(row), Some(f)) = (self.shown.line(line), &self.on_confirm) {
            f(&row.key, window, cx);
        }
    }
}

struct ListView;

impl Render for ListView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}

/// A list of any length with section headers, search and keyboard selection.
///
/// Up, Down, Home and End move the cursor, Enter confirms. The cursor is remembered by the
/// list unless you hold it ([`List::selected`]).
#[derive(IntoElement)]
pub struct List {
    id: ElementId,
    sections: Vec<Section>,
    height: f32,
    row_height: f32,
    header_height: f32,
    bordered: bool,
    searchable: bool,
    selected: Option<Option<SharedString>>,
    on_select: Option<ValueHandler<SharedString>>,
    on_confirm: Option<ValueHandler<SharedString>>,
    draw: Option<RowDraw>,
    empty: SharedString,
    scrollbar: ScrollbarStyle,
}

impl List {
    /// An empty list.
    pub fn new(id: impl Into<ElementId>) -> Self {
        List {
            id: id.into(),
            sections: Vec::new(),
            height: 280.0,
            row_height: 34.0,
            header_height: 26.0,
            bordered: true,
            searchable: false,
            selected: None,
            on_select: None,
            on_confirm: None,
            draw: None,
            empty: "Nothing to show".into(),
            scrollbar: ScrollbarStyle::default(),
        }
    }

    /// Add rows without a header.
    pub fn rows(mut self, rows: impl IntoIterator<Item = ListRow>) -> Self {
        self.sections.push(Section {
            title: None,
            source: Source::Held(Rc::new(rows.into_iter().collect())),
        });
        self
    }

    /// Add rows under a header.
    pub fn section(
        mut self,
        title: impl Into<SharedString>,
        rows: impl IntoIterator<Item = ListRow>,
    ) -> Self {
        self.sections.push(Section {
            title: Some(title.into()),
            source: Source::Held(Rc::new(rows.into_iter().collect())),
        });
        self
    }

    /// Add `count` rows made as they are needed, under an optional header. Searching asks
    /// for every one of them.
    pub fn lazy(
        mut self,
        title: Option<SharedString>,
        count: usize,
        make: impl Fn(usize) -> ListRow + 'static,
    ) -> Self {
        self.sections.push(Section {
            title,
            source: Source::Made(count, Rc::new(make)),
        });
        self
    }

    /// Height of the rows' area.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Height of every row.
    pub fn row_height(mut self, height: f32) -> Self {
        self.row_height = height;
        self
    }

    /// Height of every section header.
    pub fn header_height(mut self, height: f32) -> Self {
        self.header_height = height;
        self
    }

    /// A frame around the list (on by default).
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// A search box above the rows, matching label, detail and keywords.
    pub fn searchable(mut self) -> Self {
        self.searchable = true;
        self
    }

    /// Hold the selection yourself.
    pub fn selected(mut self, key: Option<impl Into<SharedString>>) -> Self {
        self.selected = Some(key.map(Into::into));
        self
    }

    /// Called as the cursor moves to another row, by click or keys.
    pub fn on_select(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    /// Called on Enter and on double click.
    pub fn on_confirm(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(f));
        self
    }

    /// Draw a row yourself; the second value says whether it is under the cursor.
    pub fn render_row<E: IntoElement>(
        mut self,
        f: impl Fn(&ListRow, bool, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.draw = Some(Rc::new(move |row: &ListRow, on, window: &mut Window, cx: &mut App| {
            f(row, on, window, cx).into_any_element()
        }));
        self
    }

    /// What to say when there is nothing, or nothing is found.
    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
        self
    }

    /// How the scrollbar looks.
    pub fn scrollbar(mut self, style: ScrollbarStyle) -> Self {
        self.scrollbar = style;
        self
    }
}

impl RenderOnce for List {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let search = self
            .searchable
            .then(|| text_state(sub_id(&self.id, "search"), "Search", window, cx));
        let query = search
            .as_ref()
            .map(|s| s.read(cx).value().to_lowercase())
            .unwrap_or_default();
        let state = keyed(sub_id(&self.id, "list"), window, cx, || ListState {
            handle: VirtualListScrollHandle::new(),
            cursor: None,
            query: String::new(),
        });
        if state.read(cx).query != query {
            state.read(cx).handle.scroll_to_item(0, ScrollStrategy::Top);
            let query = query.clone();
            state.update(cx, |s, _| {
                s.query = query;
                s.cursor = None;
            });
        }
        let focus = keyed(sub_id(&self.id, "focus"), window, cx, || None);
        let focus = match focus.read(cx).clone() {
            Some(handle) => handle,
            None => {
                let handle: FocusHandle = cx.focus_handle().tab_stop(true);
                focus.update(cx, |f, _| *f = Some(handle.clone()));
                handle
            }
        };
        let view = keyed(sub_id(&self.id, "view"), window, cx, || ListView);
        let handle = state.read(cx).handle.clone();

        let lines = Rc::new(Lines {
            shown: Shown::new(self.sections, &query),
            state: state.clone(),
            id: self.id.clone(),
            controlled: self.selected.is_some(),
            selected: self.selected.flatten(),
            on_select: self.on_select,
            on_confirm: self.on_confirm,
            draw: self.draw,
            row_height: self.row_height,
            header_height: self.header_height,
        });
        // A search starts on its first match, so that Enter takes it.
        if !query.is_empty()
            && state.read(cx).cursor.is_none()
            && let Some((line, row)) = lines.shown.pickable(0, 1)
        {
            state.update(cx, |s, _| s.cursor = Some((line, row.key)));
        }

        let sizes: Rc<Vec<gpui::Size<Pixels>>> = Rc::new(
            (0..lines.shown.lines)
                .map(|l| {
                    let h = if lines.shown.is_header(l) {
                        lines.header_height
                    } else {
                        lines.shown.height_at(l).unwrap_or(lines.row_height)
                    };
                    size(px(0.0), px(h))
                })
                .collect(),
        );

        let drawn = lines.clone();
        let click_focus = focus.clone();
        let rows = v_virtual_list(view, sub_id(&self.id, "rows"), sizes, move |_, range, window, cx| {
            let cursor = drawn.cursor_line(cx);
            let t = cx.theme().clone();
            range
                .map(|line| match drawn.shown.line(line) {
                    Line::Header(title) => div()
                        .flex()
                        .items_end()
                        .w_full()
                        .h(px(drawn.header_height))
                        .px_3()
                        .pb_1()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.fg_subtle)
                        .child(title)
                        .into_any_element(),
                    Line::Row(row) => {
                        let on = cursor == Some(line);
                        let content = match &drawn.draw {
                            Some(draw) => draw(&row, on, window, cx),
                            None => div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .w_full()
                                .when_some(row.icon.clone(), |d, name| {
                                    let color = if on { t.accent } else { t.fg_muted };
                                    d.child(Icon::new(name).size(14.0).color(color))
                                })
                                .child(div().flex_1().min_w_0().truncate().child(row.label.clone()))
                                .when_some(row.detail.clone(), |d, detail| {
                                    d.child(div().text_size(px(11.0)).text_color(t.fg_subtle).child(detail))
                                })
                                .into_any_element(),
                        };
                        let lines = drawn.clone();
                        let key = row.key.clone();
                        let focus = click_focus.clone();
                        div()
                            .id(ElementId::Name(format!("{}-row-{}", drawn.id, row.key).into()))
                            .w_full()
                            .h(px(row.height.unwrap_or(drawn.row_height)))
                            .px_1()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .size_full()
                                    .px_2()
                                    .rounded(px(6.0))
                                    .when(on, |d| d.bg(t.soft(Tone::Accent)))
                                    .when(row.disabled, |d| d.opacity(0.45))
                                    .when(!row.disabled, |d| d.cursor_pointer())
                                    .when(!on && !row.disabled, |d| d.hover(|s| s.bg(t.surface_raised)))
                                    .child(content),
                            )
                            .when(!row.disabled, |d| {
                                d.on_click(move |e, window, cx| {
                                    window.focus(&focus, cx);
                                    lines.pick(line, key.clone(), window, cx);
                                    if e.click_count() == 2 {
                                        lines.confirm(window, cx);
                                    }
                                })
                            })
                            .into_any_element()
                    }
                })
                .collect()
        })
        .track_scroll(&handle);

        let (keys, up, down, enter) = (lines.clone(), lines.clone(), lines.clone(), lines.clone());
        let empty = lines.shown.lines == 0;
        div()
            .id(sub_id(&self.id, "frame"))
            .track_focus(&focus)
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .overflow_hidden()
            .bg(t.surface)
            .when(self.bordered, |d| {
                d.rounded(px(t.radius)).border_1().border_color(t.border)
            })
            // The search box takes these keys as actions; get them first.
            .capture_action(move |_: &MoveUp, window, cx| up.step(-1, window, cx))
            .capture_action(move |_: &MoveDown, window, cx| down.step(1, window, cx))
            .capture_action(move |_: &Enter, window, cx| enter.confirm(window, cx))
            .on_key_down(move |e: &KeyDownEvent, window, cx| {
                let all = keys.shown.lines as isize;
                match e.keystroke.key.as_str() {
                    "up" => keys.step(-1, window, cx),
                    "down" => keys.step(1, window, cx),
                    "home" => keys.step(-all, window, cx),
                    "end" => keys.step(all, window, cx),
                    "enter" => keys.confirm(window, cx),
                    _ => return,
                }
                cx.stop_propagation();
            })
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
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(self.height))
                    .child(rows)
                    .when(empty, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top_0()
                                .left_0()
                                .size_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_color(t.fg_subtle)
                                .child(self.empty),
                        )
                    })
                    .child(
                        Scrollbar::new(sub_id(&self.id, "scrollbar"), handle.base_handle())
                            .style(self.scrollbar),
                    ),
            )
    }
}
