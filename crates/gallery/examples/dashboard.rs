//! A small sales dashboard: the starting point the Glint skill hands to agents.
//! `cargo run -p gallery --example dashboard`

use glint::components::charts::{LineChart, Series};
use glint::components::data::{Column, ColumnAlign, Stat, Table};
use glint::components::layout::{Card, Grid};
use glint::prelude::*;
use glint::scroll::ScrollView;
use gpui::WindowOptions;

struct Dashboard;

impl gpui::Render for Dashboard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme().clone();
        let stats = Grid::new(3)
            .child(
                Stat::new("revenue", "Revenue")
                    .number(48_200.0, |v| format!("${v:.0}"))
                    .delta(12.5),
            )
            .child(
                Stat::new("orders", "Orders")
                    .number(318.0, |v| format!("{v:.0}"))
                    .delta(4.0),
            )
            .child(Stat::new("refunds", "Refunds").value("7").delta(-2.0));
        let sales = Card::new("sales").title("Sales by month").child(
            LineChart::new("sales-chart")
                .labels(["Jan", "Feb", "Mar", "Apr"])
                .series(Series::new("Sales", vec![120.0, 180.0, 150.0, 240.0])),
        );
        let mut table = Table::new("recent")
            .column(Column::new("Customer").sortable())
            .column(
                Column::new("Total")
                    .width(120.0)
                    .align(ColumnAlign::Right)
                    .sortable(),
            );
        for (name, total) in [("Acme", "$1,200"), ("Globex", "$640"), ("Initech", "$310")] {
            table = table.row([name.into(), total.into()]);
        }

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(t.bg)
            .text_color(t.fg)
            .text_size(px(13.0))
            .font_family(t.font_family.clone())
            .child(
                ScrollView::new("page").child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .p_6()
                        .child(stats)
                        .child(sales)
                        .child(table),
                ),
            )
    }
}

fn main() {
    gpui_platform::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            glint::init(cx);
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Dashboard))
                .detach_and_log_err(cx);
            cx.activate(true);
        });
}
