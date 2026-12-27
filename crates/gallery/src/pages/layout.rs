use glint::{components::button::*, components::layout::*, prelude::*, state::keyed, state::update};

use crate::demo::{Demo, column, demo, label, row};

pub fn demos() -> Vec<Demo> {
    vec![
        demo("Card", "A surface that lifts under the pointer", card),
        demo("Panel", "Header bar with a foldable body", panel),
        demo("Stack", "Even gaps in one direction", stack),
        demo("Grid", "Equal columns", grid),
        demo("BentoGrid", "Tiles of mixed sizes that light up", bento),
        demo("Masonry", "Unequal blocks balanced across columns", masonry),
        demo("Divider", "Plain, dashed, labelled and fading", divider),
        demo("AspectRatio", "Height follows width", aspect),
        demo("ScrollArea", "A slim thumb that widens on hover", scroll_area),
        demo("ScrollShadow", "Edge fades while there is more", scroll_shadow),
        demo("Splitter", "Drag the bar; double click to reset", splitter),
        demo("Resizable", "Pull the corner", resizable),
        demo("Accordion", "Rows that unfold smoothly", accordion),
        demo("Collapsible", "Any content, opened and closed", collapsible),
        demo("Spoiler", "Show more, show less", spoiler),
        demo("DeviceFrame", "A phone and a browser window", device),
    ]
}

const LOREM: &str = "Glint components move on springs, so fast repeated clicks stay smooth. \
    Content is measured as it is drawn, which lets panels unfold to exactly their own height \
    without anyone having to say how tall they are.";

/// A plain filled box to stand for content.
fn block(text: impl Into<SharedString>, height: f32, cx: &App) -> gpui::Div {
    let t = cx.theme();
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(height))
        .px_3()
        .rounded(px(t.radius))
        .bg(t.surface_raised)
        .child(text.into())
}

fn card(_window: &mut Window, _cx: &mut App) -> AnyElement {
    row()
        .items_start()
        .child(
            Card::new("plain")
                .width(240.0)
                .title("Plain card")
                .subtitle("Title, body and footer")
                .child("A quiet surface.")
                .footer("Updated today"),
        )
        .child(
            Card::new("hover")
                .width(240.0)
                .title("Hover me")
                .subtitle("Lifts and glows")
                .action(Icon::new("arrow-up-right"))
                .on_click(|_, _, _| {})
                .child("The whole card is clickable."),
        )
        .into_any_element()
}

fn panel(_window: &mut Window, _cx: &mut App) -> AnyElement {
    column()
        .child(
            Panel::new("p1", "Build settings")
                .icon("settings")
                .collapsible()
                .child(LOREM),
        )
        .child(Panel::new("p2", "Always open").child("This one does not fold."))
        .into_any_element()
}

fn stack(_window: &mut Window, cx: &mut App) -> AnyElement {
    column()
        .child(label("horizontal, spread", cx))
        .child(
            Stack::horizontal()
                .between()
                .child(block("One", 36.0, cx))
                .child(block("Two", 36.0, cx))
                .child(block("Three", 36.0, cx)),
        )
        .child(label("vertical", cx))
        .child(
            Stack::vertical()
                .gap(6.0)
                .align(StackAlign::Start)
                .child(block("First", 28.0, cx))
                .child(block("Second, a little longer", 28.0, cx)),
        )
        .into_any_element()
}

fn grid(_window: &mut Window, cx: &mut App) -> AnyElement {
    let mut grid = Grid::new(4).gap(8.0);
    for n in 1..=8 {
        grid = grid.child(block(n.to_string(), 48.0, cx));
    }
    grid.into_any_element()
}

fn bento(_window: &mut Window, _cx: &mut App) -> AnyElement {
    BentoGrid::new("bento")
        .cell(
            BentoCell::new("Fast by default")
                .icon("zap")
                .description("Drawn on the GPU every frame")
                .span(2, 1),
        )
        .cell(
            BentoCell::new("Themes")
                .icon("palette")
                .description("Six accents")
                .span(1, 2),
        )
        .cell(BentoCell::new("Keyboard").icon("keyboard"))
        .cell(BentoCell::new("Motion").icon("sparkles").description("Springs"))
        .into_any_element()
}

fn masonry(_window: &mut Window, cx: &mut App) -> AnyElement {
    let mut masonry = Masonry::new(4).gap(8.0);
    for (ix, height) in [90.0, 50.0, 130.0, 70.0, 60.0, 110.0, 50.0, 80.0]
        .into_iter()
        .enumerate()
    {
        masonry = masonry.item(height, block((ix + 1).to_string(), height, cx));
    }
    masonry.into_any_element()
}

fn divider(_window: &mut Window, _cx: &mut App) -> AnyElement {
    column()
        .child(Divider::horizontal())
        .child(Divider::horizontal().dashed())
        .child(Divider::horizontal().label("OR"))
        .child(Divider::horizontal().fade().label("fading"))
        .child(
            row()
                .h(px(28.0))
                .child("Left")
                .child(Divider::vertical())
                .child("Right"),
        )
        .into_any_element()
}

fn aspect(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .items_start()
        .child(
            div()
                .w(px(240.0))
                .child(AspectRatio::new(16.0 / 9.0).child(block("16:9", 135.0, cx))),
        )
        .child(
            div()
                .w(px(135.0))
                .child(AspectRatio::new(1.0).child(block("1:1", 135.0, cx))),
        )
        .into_any_element()
}

fn rows(cx: &App) -> Vec<gpui::Div> {
    (1..=24)
        .map(|n| {
            div()
                .flex_none()
                .px_3()
                .py_2()
                .border_b_1()
                .border_color(cx.theme().border)
                .child(format!("Line {n}"))
        })
        .collect()
}

fn scroll_area(_window: &mut Window, cx: &mut App) -> AnyElement {
    div()
        .w(px(280.0))
        .child(ScrollArea::new("area").height(180.0).children(rows(cx)))
        .into_any_element()
}

fn scroll_shadow(_window: &mut Window, cx: &mut App) -> AnyElement {
    div()
        .w(px(280.0))
        .child(ScrollShadow::new("shadowed").height(180.0).children(rows(cx)))
        .into_any_element()
}

fn splitter(_window: &mut Window, cx: &mut App) -> AnyElement {
    column()
        .child(
            Splitter::new("across")
                .height(160.0)
                .initial(0.35)
                .first(div().p_3().child("Sidebar"))
                .second(div().p_3().child("Content")),
        )
        .child(label("vertical", cx))
        .child(
            Splitter::new("down")
                .vertical()
                .height(180.0)
                .first(div().p_3().child("Editor"))
                .second(div().p_3().child("Terminal")),
        )
        .into_any_element()
}

fn resizable(_window: &mut Window, _cx: &mut App) -> AnyElement {
    Resizable::new("box")
        .initial(300.0, 160.0)
        .max(700.0, 360.0)
        .child(div().p_3().child(LOREM))
        .into_any_element()
}

fn accordion(_window: &mut Window, _cx: &mut App) -> AnyElement {
    Accordion::new("faq")
        .default_open(0)
        .item(
            AccordionItem::new("What is Glint?")
                .icon("sparkles")
                .child("Animated components for GPUI."),
        )
        .item(
            AccordionItem::new("How does it open so smoothly?")
                .icon("waves-horizontal")
                .description("Height is measured, then sprung")
                .child(LOREM),
        )
        .item(
            AccordionItem::new("Can it nest?").icon("layers").child(
                Accordion::new("inner")
                    .multiple()
                    .item(AccordionItem::new("First inside").child("Yes."))
                    .item(AccordionItem::new("Second inside").child(LOREM)),
            ),
        )
        .into_any_element()
}

fn collapsible(window: &mut Window, cx: &mut App) -> AnyElement {
    let open = keyed("open", window, cx, || false);
    let value = *open.read(cx);
    column()
        .items_start()
        .child(
            Button::new("toggle")
                .label(if value { "Hide details" } else { "Show details" })
                .variant(ButtonVariant::Outline)
                .on_click(move |_, _, cx| update(&open, cx, |o| *o = !*o)),
        )
        .child(
            Collapsible::new("details")
                .open(value)
                .child(block("Details", 60.0, cx))
                .child(div().pt_2().child(LOREM)),
        )
        .into_any_element()
}

fn spoiler(_window: &mut Window, _cx: &mut App) -> AnyElement {
    Spoiler::new("more")
        .max_height(56.0)
        .child(LOREM)
        .child(LOREM)
        .child(LOREM)
        .into_any_element()
}

fn device(_window: &mut Window, cx: &mut App) -> AnyElement {
    row()
        .items_start()
        .gap_6()
        .child(
            DeviceFrame::phone().size(220.0, 420.0).child(
                column()
                    .p_3()
                    .child(block("Header", 40.0, cx))
                    .child(block("Card", 110.0, cx))
                    .child(block("Card", 110.0, cx)),
            ),
        )
        .child(
            DeviceFrame::browser("glint.local/preview")
                .size(420.0, 260.0)
                .child(column().p_3().child(block("Page", 180.0, cx))),
        )
        .into_any_element()
}
