//! Skeletons shaped like whole screens, to show while one loads.

use crate::components::feedback::Skeleton;
use crate::prelude::*;

fn part(name: &str, i: usize, piece: &str) -> SharedString {
    format!("skeleton-{name}-{i}-{piece}").into()
}

fn line(name: &str, i: usize, piece: &str, width: f32) -> Skeleton {
    Skeleton::new(part(name, i, piece)).width(width).height(11.0)
}

/// A wrapping grid of picture cards with a round avatar and two lines under each.
pub fn cards(count: usize, width: f32) -> AnyElement {
    let height = (width * 9.0 / 16.0).round();
    div()
        .flex()
        .flex_wrap()
        .gap(px(16.0))
        .children((0..count).map(|i| {
            div()
                .w(px(width))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    Skeleton::new(part("card", i, "picture"))
                        .width(width)
                        .height(height)
                        .radius(10.0),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(10.0))
                        .child(Skeleton::new(part("card", i, "avatar")).circle(32.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .child(line("card", i, "title", width - 70.0))
                                .child(line("card", i, "meta", width * 0.45)),
                        ),
                )
        }))
        .into_any_element()
}

/// Rows of an avatar and two lines: lists, comments, notifications.
pub fn rows(count: usize) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .children((0..count).map(|i| {
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(Skeleton::new(part("row", i, "avatar")).circle(40.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(line("row", i, "name", 160.0))
                        .child(line("row", i, "text", 320.0)),
                )
        }))
        .into_any_element()
}

/// Feed posts: author, text and a picture.
pub fn posts(count: usize, width: f32) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(24.0))
        .children((0..count).map(|i| {
            div()
                .w(px(width))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(Skeleton::new(part("post", i, "avatar")).circle(40.0))
                        .child(line("post", i, "name", 150.0)),
                )
                .child(line("post", i, "first", width))
                .child(line("post", i, "second", width * 0.7))
                .child(
                    Skeleton::new(part("post", i, "picture"))
                        .width(width)
                        .height((width * 0.56).round())
                        .radius(12.0),
                )
        }))
        .into_any_element()
}

/// A large avatar with a name and numbers, over a grid of squares.
pub fn profile(squares: usize) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(24.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(20.0))
                .child(Skeleton::new("skeleton-profile-avatar").circle(96.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(line("profile", 0, "name", 200.0))
                        .child(line("profile", 1, "numbers", 260.0))
                        .child(line("profile", 2, "about", 340.0)),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(4.0))
                .children((0..squares).map(|i| {
                    Skeleton::new(part("profile", i, "square"))
                        .width(200.0)
                        .height(200.0)
                        .radius(4.0)
                })),
        )
        .into_any_element()
}

/// A row of number tiles.
pub fn stats(count: usize) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .gap(px(16.0))
        .children((0..count).map(|i| {
            Skeleton::new(part("stat", i, "tile"))
                .width(220.0)
                .height(96.0)
                .radius(12.0)
        }))
        .into_any_element()
}

/// A table's header and rows, filling the width.
pub fn table(rows: usize) -> AnyElement {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(Skeleton::new("skeleton-table-head").height(34.0).radius(8.0))
        .children((0..rows).map(|i| Skeleton::new(part("table", i, "row")).height(28.0).radius(6.0)))
        .into_any_element()
}
