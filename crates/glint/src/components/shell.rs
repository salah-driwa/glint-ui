//! An app's frame: title bar, side menu, theme switch and the screen.

use crate::state::sub_id;
use std::rc::Rc;

use crate::components::actions::IconButton;
use crate::components::appearance::{appearance_button, arrangement};
use crate::components::navigation::{NavItem, Side, Sidebar, SidebarMode};
use crate::components::sidenav::{NavHover, NavIndicator, SideNav, SideNavStyle};
use crate::components::workbench::TitleBar;
use crate::prelude::*;
use crate::scroll::ScrollView;
use crate::theme::set_mode;

/// How a new screen arrives when the side menu changes it.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum PageTransition {
    /// Swapped at once.
    #[default]
    None,
    /// Fades in.
    Fade,
    /// Fades in while rising a little.
    Rise,
    /// Fades in while sliding in from the side.
    Slide,
    /// Fades in from further down, for a heavier feel.
    Drift,
}

impl PageTransition {
    pub const ALL: [PageTransition; 5] = [
        PageTransition::None,
        PageTransition::Fade,
        PageTransition::Rise,
        PageTransition::Slide,
        PageTransition::Drift,
    ];

    pub fn name(self) -> &'static str {
        match self {
            PageTransition::None => "None",
            PageTransition::Fade => "Fade",
            PageTransition::Rise => "Rise",
            PageTransition::Slide => "Slide",
            PageTransition::Drift => "Drift",
        }
    }

    fn offset(self) -> (f32, f32) {
        match self {
            PageTransition::None | PageTransition::Fade => (0.0, 0.0),
            PageTransition::Rise => (0.0, 14.0),
            PageTransition::Slide => (36.0, 0.0),
            PageTransition::Drift => (0.0, 40.0),
        }
    }
}

/// Wrap a screen so it arrives with `kind` whenever `key` changes (and on first show). The old
/// screen is replaced at once: the new one eases in over `ms` milliseconds.
pub fn transition(
    id: impl Into<ElementId>,
    key: impl std::fmt::Display,
    kind: PageTransition,
    ms: u64,
    children: impl IntoIterator<Item = AnyElement>,
) -> AnyElement {
    use gpui::AnimationExt as _;
    let body = div().relative().flex().flex_col().flex_1().min_h_0().h_full().children(children);
    if kind == PageTransition::None {
        return body.into_any_element();
    }
    let id = crate::state::sub_id(&id.into(), key);
    let (dx, dy) = kind.offset();
    body.with_animation(id, crate::motion::once(ms), move |el, t| {
        el.left(px(dx * (1.0 - t))).top(px(dy * (1.0 - t))).opacity(t)
    })
    .into_any_element()
}

type Select = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// The measures of the bar under the window's title bar, in pixels (before density).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Header {
    pub height: f32,
    /// Space at each end.
    pub pad: f32,
    /// Space between the controls.
    pub gap: f32,
    /// The widest the search box grows.
    pub search_width: f32,
}

impl Default for Header {
    fn default() -> Self {
        Header { height: 60.0, pad: 24.0, gap: 12.0, search_width: 440.0 }
    }
}

/// Padding and gap of every [`page`], before density. Set once with [`set_page_spacing`].
#[derive(Clone, Copy)]
struct PageSpacing {
    pad: f32,
    gap: f32,
}

impl gpui::Global for PageSpacing {}

/// The padding around a screen and the gap between its blocks, for every page of the app.
pub fn set_page_spacing(pad: f32, gap: f32, cx: &mut App) {
    cx.set_global(PageSpacing { pad, gap });
    cx.refresh_windows();
}

/// A whole window: fills its parent with a title bar, a side menu and the children as the screen.
#[derive(IntoElement)]
pub struct Shell {
    name: SharedString,
    icon: SharedString,
    status: Option<SharedString>,
    search: Option<AnyElement>,
    items: Vec<(SharedString, SharedString)>,
    design: Option<SideNavStyle>,
    hover: NavHover,
    indicator: NavIndicator,
    custom: Option<AnyElement>,
    selected: usize,
    on_select: Option<Select>,
    mode: Option<SidebarMode>,
    side: Option<Side>,
    settings: bool,
    preview: bool,
    transition: (PageTransition, u64),
    header: Header,
    key: SharedString,
    content: Vec<AnyElement>,
}

impl Shell {
    /// `icon` is a lucide name.
    pub fn new(name: impl Into<SharedString>, icon: impl Into<SharedString>) -> Self {
        Shell {
            name: name.into(),
            icon: icon.into(),
            status: None,
            search: None,
            items: Vec::new(),
            design: None,
            hover: NavHover::Fill,
            indicator: NavIndicator::Pill,
            custom: None,
            selected: 0,
            on_select: None,
            mode: None,
            side: None,
            settings: false,
            preview: false,
            transition: (PageTransition::None, 280),
            header: Header::default(),
            key: "shell".into(),
            content: Vec::new(),
        }
    }

    /// Tells two shells in one window apart. Only needed when there is more than one.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.key = id.into();
        self
    }

    /// Height, padding, gap and search width of the bar under the title bar.
    pub fn header(mut self, header: Header) -> Self {
        self.header = header;
        self
    }

    /// Quiet text in the title bar, such as where the data comes from.
    pub fn status(mut self, status: impl Into<SharedString>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Something in the middle of the title bar.
    pub fn search(mut self, search: impl IntoElement) -> Self {
        self.search = Some(search.into_any_element());
        self
    }

    /// A side menu entry, by lucide icon name.
    pub fn item(mut self, icon: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.items.push((icon.into(), label.into()));
        self
    }

    /// The side menu entry drawn as current.
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }

    /// Use a `SideNav` design for the menu instead of the classic `Sidebar`; without it the
    /// app-wide choice of the appearance panel applies. `Drawer` gets a menu button in the
    /// title bar.
    pub fn design(mut self, style: SideNavStyle) -> Self {
        self.design = Some(style);
        self
    }

    /// What the pointer does to a menu row (with `design`).
    pub fn nav_hover(mut self, hover: NavHover) -> Self {
        self.hover = hover;
        self
    }

    /// How the current menu row is marked (with `design`).
    pub fn nav_indicator(mut self, indicator: NavIndicator) -> Self {
        self.indicator = indicator;
        self
    }

    /// Plug in any menu of your own, replacing the entries given with `item`. It sits where
    /// the side menu would; an element that positions itself absolutely overlays the page.
    pub fn nav(mut self, nav: impl IntoElement) -> Self {
        self.custom = Some(nav.into_any_element());
        self
    }

    /// How much of the side menu shows. Without it the shell follows the app-wide choice that
    /// an `AppearancePanel` changes.
    pub fn sidebar_mode(mut self, mode: SidebarMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// The edge of the side menu; by default the app-wide choice.
    pub fn sidebar_side(mut self, side: Side) -> Self {
        self.side = Some(side);
        self
    }

    /// How a screen arrives when the selected menu entry changes, and on first show.
    pub fn transition(mut self, kind: PageTransition, ms: u64) -> Self {
        self.transition = (kind, ms);
        self
    }

    /// A control in the title bar that forces every screen into Normal, Loading, Empty or
    /// Error. Screens opt in with `loading::screen`.
    pub fn preview(mut self) -> Self {
        self.preview = true;
        self
    }

    /// A button in the title bar that opens the appearance settings.
    pub fn settings(mut self) -> Self {
        self.settings = true;
        self
    }

    /// Called with the position of the clicked entry.
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl ParentElement for Shell {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(elements);
    }
}

impl RenderOnce for Shell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().clone();
        let uid: ElementId = ElementId::from(self.key.clone());
        let look = arrangement(cx);
        let (mode, side) = (self.mode.unwrap_or(look.sidebar), self.side.unwrap_or(look.side));
        let dark = t.is_dark();
        let switch = IconButton::new(sub_id(&uid, "theme"), if dark { "sun" } else { "moon" })
            .on_click(move |_, cx| set_mode(if dark { Mode::Light } else { Mode::Dark }, cx));
        let brand = self.name.clone();
        let bar = TitleBar::new(sub_id(&uid, "title-bar")).icon(self.icon).title(self.name);
        let mut tools = vec![switch.into_any_element()];
        if self.preview {
            tools.insert(0, crate::components::loading::preview_control(cx).into_any_element());
        }
        if self.settings {
            tools.push(appearance_button(sub_id(&uid, "appearance")).into_any_element());
        }
        let (status, search) = (self.status.clone(), self.search);

        let design = self.design.or(look.design);
        let drawer_open = crate::state::keyed(sub_id(&uid, "drawer"), window, cx, || false);
        let is_drawer = design == Some(SideNavStyle::Drawer) && self.custom.is_none();
        let opened = *drawer_open.read(cx);
        if is_drawer {
            let state = drawer_open.clone();
            tools.push(
                IconButton::new(sub_id(&uid, "menu-button"), "menu")
                    .on_click(move |_, cx| crate::state::update(&state, cx, |o| *o = !*o))
                    .into_any_element(),
            );
        }
        let mut menu_design = None;
        if let (Some(style), None) = (design, &self.custom) {
            let mut nav = SideNav::new(sub_id(&uid, "nav"), style)
                .selected(self.selected)
                .hover(self.hover)
                .indicator(self.indicator)
                .right(side == Side::Right)
                .open(opened)
                .title(brand)
                .collapsed(mode != SidebarMode::Expanded);
            for (icon, label) in &self.items {
                nav = nav.item(NavItem::new(icon.clone(), label.clone()));
            }
            let (select, close) = (self.on_select.clone(), drawer_open.clone());
            nav = nav.on_select(move |ix, window, cx| {
                if let Some(select) = &select {
                    select(*ix, window, cx);
                }
                crate::state::update(&close, cx, |o| *o = false);
            });
            let close = drawer_open.clone();
            nav = nav.on_dismiss(move |_, cx| crate::state::update(&close, cx, |o| *o = false));
            menu_design = Some(nav.into_any_element());
        }
        let mut menu = Sidebar::new(sub_id(&uid, "menu")).selected(self.selected).mode(mode).side(side);
        for (icon, label) in self.items {
            menu = menu.item(NavItem::new(icon, label));
        }
        if let Some(select) = self.on_select {
            menu = menu.on_select(move |ix, window, cx| select(*ix, window, cx));
        }

        // What sits in the side column, and what floats over the page.
        let (column, overlay) = match (self.custom, menu_design) {
            (Some(custom), _) => (custom, None),
            (None, Some(nav)) if is_drawer => (div().into_any_element(), Some(nav)),
            (None, Some(nav)) => (nav, None),
            (None, None) => (menu.into_any_element(), None),
        };

        let h = self.header;
        let header = (search.is_some() || status.is_some() || !tools.is_empty()).then(|| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .h(px(t.space(h.height)))
                .px(px(t.space(h.pad)))
                .gap(px(t.space(h.gap)))
                .border_b_1()
                .border_color(t.border)
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .items_center()
                        .gap(px(t.space(h.gap)))
                        .children(search.map(|s| div().w_full().min_w(px(120.0)).max_w(px(h.search_width)).child(s)))
                        .children(status.map(|s| div().min_w_0().truncate().text_size(px(12.0)).text_color(t.fg_subtle).child(s))),
                )
                .child(div().flex().flex_none().items_center().gap(px(t.space(h.gap / 2.0))).children(tools))
        });
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(t.bg)
            .text_color(t.fg)
            .text_size(px(13.0))
            .font_family(t.font_family.clone())
            .child(bar)
            .child(
                div()
                    .flex()
                    .when(side == Side::Right, |d| d.flex_row_reverse())
                    .flex_1()
                    .min_h_0()
                    .child(div().h_full().flex_none().child(column))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .children(header)
                            .child(div().flex_1().min_h_0().child(transition(
                                sub_id(&uid, "page"),
                                self.selected,
                                self.transition.0,
                                self.transition.1,
                                self.content,
                            ))),
                    ),
            )
            .children(overlay)
    }
}

/// A padded screen that scrolls. Give each screen its own `id` so each keeps its place.
pub fn page(id: impl Into<ElementId>, children: impl IntoIterator<Item = AnyElement>) -> AnyElement {
    PageHost {
        id: id.into(),
        children: children.into_iter().collect(),
    }
    .into_any_element()
}

/// Reads the density when drawn, so the padding follows the setting.
#[derive(IntoElement)]
struct PageHost {
    id: ElementId,
    children: Vec<AnyElement>,
}

impl RenderOnce for PageHost {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let base = cx.try_global::<PageSpacing>().copied().unwrap_or(PageSpacing { pad: 24.0, gap: 16.0 });
        let (gap, pad) = (t.space(base.gap), t.space(base.pad));
        ScrollView::new(self.id).child(
            div()
                .flex()
                .flex_col()
                .gap(px(gap))
                .p(px(pad))
                .children(self.children),
        )
    }
}
