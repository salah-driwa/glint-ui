//! What the browser build reads from its address.

/// The value of `?name=` in the page address.
pub fn query(name: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    web_sys::UrlSearchParams::new_with_str(&search).ok()?.get(name)
}

/// The folder the app is served from. Icons are fetched from `assets/icons` under it.
pub fn base_url() -> String {
    let location = web_sys::window().map(|w| w.location());
    let origin = location
        .as_ref()
        .and_then(|l| l.origin().ok())
        .unwrap_or_default();
    let path = location.and_then(|l| l.pathname().ok()).unwrap_or_default();
    let folder = path.rfind('/').map_or("", |end| &path[..end]);
    format!("{origin}{folder}")
}
