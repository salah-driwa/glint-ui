//! The library also runs in a browser, where reading the standard library's clock panics
//! and takes the whole app down. Native tests cannot see that, so the source is checked.

use std::{fs, path::Path};

fn check(dir: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            check(&path, found);
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        // `use std::{ ..., time::{Duration, Instant} };` as well as the full path.
        let imported = source.split("use std::").skip(1).any(|rest| {
            let item = &rest[..rest.find(';').unwrap_or(rest.len())];
            item.contains("Instant") || item.contains("SystemTime")
        });
        if imported || source.contains("std::time::Instant::now") {
            found.push(path.display().to_string());
        }
    }
}

#[test]
fn clocks_come_from_web_time() {
    let mut found = Vec::new();
    for dir in ["src", "../gallery/src"] {
        check(&Path::new(env!("CARGO_MANIFEST_DIR")).join(dir), &mut found);
    }
    assert!(found.is_empty(), "use web_time instead of std::time in {found:?}");
}
