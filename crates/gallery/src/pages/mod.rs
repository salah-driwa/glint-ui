//! The sidebar: groups of pages, one page per component category.

use crate::demo::Demo;

mod actions;
mod ai;
mod backgrounds;
mod charts;
mod controls;
mod dashboard;
mod data;
mod datetime;
mod feedback;
mod inputs;
mod layout;
mod motion_fx;
mod navigation;
mod overlays;
mod pickers;
mod text_fx;

pub struct Page {
    pub group: &'static str,
    pub title: &'static str,
    pub demos: fn() -> Vec<Demo>,
}

const fn page(group: &'static str, title: &'static str, demos: fn() -> Vec<Demo>) -> Page {
    Page { group, title, demos }
}

pub const PAGES: &[Page] = &[
    page("Basics", "Actions", actions::demos),
    page("Basics", "Controls", controls::demos),
    page("Forms", "Inputs", inputs::demos),
    page("Forms", "Pickers", pickers::demos),
    page("Forms", "Date and time", datetime::demos),
    page("Structure", "Layout", layout::demos),
    page("Structure", "Navigation", navigation::demos),
    page("Structure", "Overlays", overlays::demos),
    page("Data", "Dashboards", dashboard::demos),
    page("Data", "Data display", data::demos),
    page("Data", "Charts", charts::demos),
    page("Data", "Feedback", feedback::demos),
    page("Motion", "Text effects", text_fx::demos),
    page("Motion", "Motion and cards", motion_fx::demos),
    page("Motion", "Backgrounds", backgrounds::demos),
    page("Apps", "AI and chat", ai::demos),
];
