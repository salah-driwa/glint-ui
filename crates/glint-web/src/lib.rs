//! A real web page in a hidden window of its own process, read by the app.
//!
//! The app starts itself again with `--web-bridge`, so there is no second program to build and the
//! web view never shares an event loop with GPUI. The two talk in JSON lines: orders on the
//! child's stdin, events on its stdout.
//!
//! Everything a page posts is untrusted text. Parse it into plain structs and nothing else.

#![cfg(not(target_family = "wasm"))]

mod host;

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{ChildStdin, Command, Stdio};

use futures::channel::mpsc;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const FLAG: &str = "--web-bridge";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub url: String,
    /// Runs in every page before the page's own scripts. It answers with
    /// `window.ipc.postMessage(JSON.stringify(..))`.
    pub script: Option<PathBuf>,
    /// Cookies and cache live here, so a sign-in lasts.
    pub profile: PathBuf,
    /// Show the window, for signing in or watching a video.
    pub visible: bool,
    pub title: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "order", rename_all = "snake_case")]
enum Order {
    Navigate { url: String },
    Eval { js: String },
    Show,
    Hide,
    Quit,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "event", content = "value", rename_all = "snake_case")]
pub enum Event {
    /// A page finished loading.
    Loaded(String),
    /// What the page script posted.
    Data(Value),
    /// The bridge could not run.
    Failed(String),
    /// The bridge process ended.
    Closed,
}

/// The app's end of a running bridge. Dropping it asks the bridge to quit, which lets it save
/// its cookies first.
pub struct Bridge {
    orders: ChildStdin,
}

impl Bridge {
    pub fn open(config: Config) -> anyhow::Result<(Bridge, mpsc::UnboundedReceiver<Event>)> {
        let mut command = Command::new(std::env::current_exe()?);
        command
            .arg(FLAG)
            .arg(serde_json::to_string(&config)?)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt as _;
            // CREATE_NO_WINDOW: no console flashes up behind a release build.
            command.creation_flags(0x0800_0000);
        }
        let mut child = command.spawn()?;
        let orders = child.stdin.take().ok_or_else(|| anyhow::anyhow!("no stdin"))?;
        let stdout = child.stdout.take().ok_or_else(|| anyhow::anyhow!("no stdout"))?;
        let (events, received) = mpsc::unbounded();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if let Ok(event) = serde_json::from_str(&line)
                    && events.unbounded_send(event).is_err()
                {
                    break;
                }
            }
            let _ = events.unbounded_send(Event::Closed);
            let _ = child.wait();
        });
        Ok((Bridge { orders }, received))
    }

    pub fn navigate(&mut self, url: impl Into<String>) {
        self.send(Order::Navigate { url: url.into() });
    }

    /// Run a script in the current page, for example to scroll for more.
    pub fn eval(&mut self, js: impl Into<String>) {
        self.send(Order::Eval { js: js.into() });
    }

    pub fn show(&mut self) {
        self.send(Order::Show);
    }

    pub fn hide(&mut self) {
        self.send(Order::Hide);
    }

    fn send(&mut self, order: Order) {
        if let Ok(line) = serde_json::to_string(&order) {
            let _ = writeln!(self.orders, "{line}");
            let _ = self.orders.flush();
        }
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.send(Order::Quit);
    }
}

/// Call first in `main`. True when this process was the bridge and the app must not start.
pub fn run_host_if_requested() -> bool {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == FLAG {
            match serde_json::from_str::<Config>(&args.next().unwrap_or_default()) {
                Ok(config) => host::run(config),
                Err(error) => host::emit(&Event::Failed(error.to_string())),
            }
            return true;
        }
    }
    false
}

/// The app's private page reader `<folder>/readers/<site>.js`, when this machine has it. Pass
/// `env!("CARGO_MANIFEST_DIR")` as `folder`; `GLINT_READERS` names another readers folder.
pub fn reader(folder: &str, site: &str) -> Option<PathBuf> {
    let readers = std::env::var_os("GLINT_READERS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(folder).join("readers"));
    Some(readers.join(format!("{site}.js"))).filter(|file| file.is_file())
}
