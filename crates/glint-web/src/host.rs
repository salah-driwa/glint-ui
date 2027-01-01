//! The bridge process: one window holding one web view.

use std::io::{BufRead, Write};

use tao::dpi::LogicalSize;
use tao::event::{Event as WindowLoopEvent, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::{PageLoadEvent, WebContext, WebViewBuilder};

use crate::{Config, Event, Order};

pub(crate) fn emit(event: &Event) {
    if let Ok(line) = serde_json::to_string(event) {
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
    }
}

pub(crate) fn run(config: Config) {
    if let Err(error) = serve(config) {
        emit(&Event::Failed(format!("{error:#}")));
    }
}

fn serve(config: Config) -> anyhow::Result<()> {
    let events = EventLoopBuilder::<Order>::with_user_event().build();
    let orders = events.create_proxy();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if let Ok(order) = serde_json::from_str::<Order>(&line)
                && orders.send_event(order).is_err()
            {
                return;
            }
        }
        // The app is gone.
        let _ = orders.send_event(Order::Quit);
    });

    let window = WindowBuilder::new()
        .with_title(&config.title)
        .with_inner_size(LogicalSize::new(1100.0, 800.0))
        .with_visible(config.visible)
        .build(&events)?;

    let mut context = WebContext::new(Some(config.profile.clone()));
    let mut builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(&config.url)
        .with_ipc_handler(|request| {
            if let Ok(value) = serde_json::from_str(request.body()) {
                emit(&Event::Data(value));
            }
        })
        .with_on_page_load_handler(|state, url| {
            if matches!(state, PageLoadEvent::Finished) {
                emit(&Event::Loaded(url));
            }
        });
    if let Some(script) = &config.script {
        builder = builder.with_initialization_script(std::fs::read_to_string(script)?);
    }
    let webview = builder.build(&window)?;

    events.run(move |event, _, flow| {
        // The context has to outlive the web view.
        let _keep = &context;
        *flow = ControlFlow::Wait;
        match event {
            WindowLoopEvent::UserEvent(order) => match order {
                Order::Navigate { url } => {
                    if let Err(error) = webview.load_url(&url) {
                        emit(&Event::Failed(error.to_string()));
                    }
                }
                Order::Eval { js } => {
                    let _ = webview.evaluate_script(&js);
                }
                Order::Show => {
                    window.set_visible(true);
                    window.set_focus();
                }
                Order::Hide => window.set_visible(false),
                Order::Quit => *flow = ControlFlow::Exit,
            },
            // Closing the window only hides it; the app decides when the bridge ends.
            WindowLoopEvent::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => window.set_visible(false),
            _ => {}
        }
    })
}
