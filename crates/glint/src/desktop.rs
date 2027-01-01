//! What a desktop app needs around its window: opening it, a disk cache for web pictures, the data
//! folder and saved JSON. Behind the `desktop` feature; not built for the web.

use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};

use futures::channel::oneshot;
use futures::future::BoxFuture;
use gpui::http_client::{AsyncBody, HttpClient, Response, Url, http};
use gpui::{
    AppContext as _, Bounds, Context, Render, TaskExt as _, Window, WindowBounds, WindowOptions, px, size,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use web_time::SystemTime;

use crate::components::pictures::draw_art;
use crate::components::workbench::TitleBar;
use crate::theme::{Accent, Mode};

/// How much [`run`] lets cached pictures take.
pub const CACHE_LIMIT: u64 = 512 * 1024 * 1024;

/// Start an app. `id` names its data folder; `build` makes the root view.
///
/// Dark mode and the accent are set, web pictures load through a [`PictureCache`], and the app
/// quits when its window closes.
pub fn run<V: Render + 'static>(
    id: &'static str,
    accent: Accent,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) {
    gpui_platform::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            crate::init(cx);
            crate::theme::set_mode(Mode::Dark, cx);
            crate::theme::set_accent(accent, cx);
            let pictures = PictureCache::new(data_dir(id).join("images"), CACHE_LIMIT);
            cx.set_http_client(Arc::new(pictures));
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            let bounds = Bounds::centered(None, size(px(1280.0), px(820.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..TitleBar::window_options()
            };
            gpui_kit::open_window(options, cx, move |window, cx| cx.new(|cx| build(window, cx)))
                .detach_and_log_err(cx);
            cx.activate(true);
        });
}

/// An app's cookies, cached pictures and saved data: `<local app data>/glint-apps/<app>`.
/// `GLINT_DATA` replaces everything before `<app>`.
pub fn data_dir(app: &str) -> PathBuf {
    let root = std::env::var_os("GLINT_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
                .unwrap_or_else(std::env::temp_dir)
                .join("glint-apps")
        });
    root.join(app)
}

/// Keep the last data an app saw, so the next launch can show it at once. Failures are ignored.
pub fn save<T: Serialize>(app: &str, name: &str, value: &T) {
    let folder = data_dir(app).join("saved");
    if fs::create_dir_all(&folder).is_ok()
        && let Ok(json) = serde_json::to_vec(value)
    {
        let _ = fs::write(folder.join(format!("{name}.json")), json);
    }
}

/// What [`save`] kept, if it is there and still has this shape.
pub fn load<T: DeserializeOwned>(app: &str, name: &str) -> Option<T> {
    let file = data_dir(app).join("saved").join(format!("{name}.json"));
    serde_json::from_slice(&fs::read(file).ok()?).ok()
}

/// Why [`load_checked`] found nothing.
#[derive(Debug)]
pub enum LoadError {
    /// The file could not be read for another reason.
    Unreadable(std::io::Error),
    /// The file is there but is not what `T` expects: damaged, or from another version.
    Broken(serde_json::Error),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Unreadable(e) => write!(f, "could not read the saved file: {e}"),
            LoadError::Broken(e) => write!(f, "the saved file is not usable: {e}"),
        }
    }
}

impl std::error::Error for LoadError {}

/// Like [`load`], but tells a missing file (`Ok(None)`, normal on the first launch) from a
/// broken one (`Err`), so an app can warn or start over instead of silently losing data.
pub fn load_checked<T: DeserializeOwned>(app: &str, name: &str) -> Result<Option<T>, LoadError> {
    let file = data_dir(app).join("saved").join(format!("{name}.json"));
    match fs::read(file) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(LoadError::Broken),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(LoadError::Unreadable(e)),
    }
}

/// Pictures fetched at once.
const WORKERS: usize = 8;

type Job = (String, oneshot::Sender<anyhow::Result<Vec<u8>>>);

/// An HTTP client that only serves `GET` for pictures: generated art, then the disk cache, then
/// the network.
pub struct PictureCache {
    jobs: mpsc::Sender<Job>,
}

impl PictureCache {
    /// Cache in `folder`, dropping the pictures unused longest once it passes `limit` bytes.
    pub fn new(folder: PathBuf, limit: u64) -> Self {
        let (jobs, queue) = mpsc::channel::<Job>();
        let queue = Arc::new(Mutex::new(queue));
        let disk = Arc::new(Disk::new(folder, limit));
        for _ in 0..WORKERS {
            let (queue, disk) = (queue.clone(), disk.clone());
            std::thread::spawn(move || {
                loop {
                    let job = queue.lock().map(|queue| queue.recv());
                    let Ok(Ok((url, reply))) = job else { break };
                    let _ = reply.send(fetch(&disk, &url));
                }
            });
        }
        PictureCache { jobs }
    }
}

/// The cache folder and how much is in it.
struct Disk {
    folder: PathBuf,
    limit: u64,
    used: AtomicU64,
}

impl Disk {
    fn new(folder: PathBuf, limit: u64) -> Self {
        let disk = Disk {
            folder,
            limit,
            used: AtomicU64::new(0),
        };
        disk.trim();
        disk
    }

    fn file(&self, url: &str) -> PathBuf {
        let mut hasher = DefaultHasher::new();
        url.hash(&mut hasher);
        self.folder.join(format!("{:016x}", hasher.finish()))
    }

    fn read(&self, file: &Path) -> Option<Vec<u8>> {
        let bytes = fs::read(file).ok()?;
        // The modification time records the last use.
        if let Ok(file) = fs::File::options().write(true).open(file) {
            let _ = file.set_modified(SystemTime::now());
        }
        Some(bytes)
    }

    fn write(&self, file: &Path, bytes: &[u8]) {
        if fs::create_dir_all(&self.folder).is_err() {
            return;
        }
        let part = file.with_extension("part");
        if fs::write(&part, bytes).is_ok() && fs::rename(&part, file).is_ok() {
            let size = bytes.len() as u64;
            if self.used.fetch_add(size, Ordering::Relaxed) + size > self.limit {
                self.trim();
            }
        }
    }

    /// Count the folder and, over the limit, delete down to four fifths of it, oldest first.
    fn trim(&self) {
        let Ok(entries) = fs::read_dir(&self.folder) else {
            return;
        };
        let mut files: Vec<_> = entries
            .flatten()
            .filter_map(|entry| {
                let meta = entry.metadata().ok()?;
                Some((meta.modified().ok()?, meta.len(), entry.path()))
            })
            .collect();
        let mut used: u64 = files.iter().map(|(_, size, _)| size).sum();
        if used > self.limit {
            files.sort();
            for (_, size, path) in files {
                if used <= self.limit / 5 * 4 {
                    break;
                }
                if fs::remove_file(path).is_ok() {
                    used -= size;
                }
            }
        }
        self.used.store(used, Ordering::Relaxed);
    }
}

fn fetch(disk: &Disk, url: &str) -> anyhow::Result<Vec<u8>> {
    if let Some(art) = draw_art(url) {
        return Ok(art?);
    }
    // Addresses come from web pages: nothing but the web is allowed.
    anyhow::ensure!(
        url.starts_with("https://") || url.starts_with("http://"),
        "not a web address"
    );
    let file = disk.file(url);
    if let Some(bytes) = disk.read(&file) {
        return Ok(bytes);
    }
    // Name the formats GPUI can decode, so a server that has a choice does not send AVIF.
    let bytes = ureq::get(url)
        .header("Accept", "image/webp,image/png,image/jpeg,image/gif")
        .call()?
        .body_mut()
        .read_to_vec()?;
    disk.write(&file, &bytes);
    Ok(bytes)
}

impl HttpClient for PictureCache {
    fn user_agent(&self) -> Option<&http::HeaderValue> {
        None
    }

    fn proxy(&self) -> Option<&Url> {
        None
    }

    fn send(
        &self,
        request: http::Request<AsyncBody>,
    ) -> BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
        let (reply, answer) = oneshot::channel();
        let queued = self.jobs.send((request.uri().to_string(), reply));
        Box::pin(async move {
            queued.map_err(|_| anyhow::anyhow!("the picture loader stopped"))?;
            let bytes = answer.await??;
            Ok(Response::builder().status(200).body(AsyncBody::from(bytes))?)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cache_stays_under_its_limit() {
        let folder = std::env::temp_dir().join(format!("glint-cache-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let disk = Disk::new(folder.clone(), 1000);
        for n in 0..10 {
            let file = disk.file(&n.to_string());
            disk.write(&file, &[0; 300]);
            assert!(file.exists(), "the newest picture is kept");
            // File times are coarse.
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let used: u64 = fs::read_dir(&folder)
            .unwrap()
            .map(|e| e.unwrap().metadata().unwrap().len())
            .sum();
        assert!(used <= 1000, "{used}");
        assert!(!disk.file("0").exists());
        let _ = fs::remove_dir_all(&folder);
    }
}
