use anyhow::Result;
use serde::Deserialize;
use std::sync::mpsc::{self, Sender};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::WindowBuilder;
use wry::dpi::{LogicalPosition, LogicalSize as WrySize};
use wry::{Rect, WebView, WebViewBuilder};

#[derive(Debug, Clone, Deserialize)]
pub struct NativeBrowserCmd {
    pub action: String, // "navigate" | "bounds" | "hide" | "back" | "forward" | "reload"
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub width: f64,
    #[serde(default)]
    pub height: f64,
}

#[derive(Clone)]
pub struct DesktopBridge {
    tx: Sender<NativeBrowserCmd>,
    proxy: EventLoopProxy<()>,
}

impl DesktopBridge {
    pub fn send(&self, cmd: NativeBrowserCmd) {
        let _ = self.tx.send(cmd);
        let _ = self.proxy.send_event(());
    }
}

/// Launch the 100% native Rust desktop window backed by Windows WebView2 (zero Electron),
/// with support for a real native Chromium child WebView docked inside the Browser pane.
pub fn launch_native_window_with_bridge<F>(start_server: F) -> Result<()>
where
    F: FnOnce(Option<DesktopBridge>) -> Result<String>,
{
    let event_loop = EventLoopBuilder::<()>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let (tx, rx) = mpsc::channel::<NativeBrowserCmd>();

    let bridge = DesktopBridge { tx, proxy };
    let url = start_server(Some(bridge))?;

    let window = WindowBuilder::new()
        .with_title("Orbiter Harness — Antigravity AI Harness")
        .with_inner_size(LogicalSize::new(1240.0, 780.0))
        .with_min_inner_size(LogicalSize::new(680.0, 520.0))
        .build(&event_loop)?;

    let _main_webview = WebViewBuilder::new()
        .with_url(&url)
        .with_devtools(cfg!(debug_assertions))
        .build(&window)?;

    let mut browser_child: Option<WebView> = None;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(()) => {
                while let Ok(cmd) = rx.try_recv() {
                    let rect = Rect {
                        position: LogicalPosition::new(cmd.x.max(0.0), cmd.y.max(0.0)).into(),
                        size: WrySize::new(cmd.width.max(120.0), cmd.height.max(120.0)).into(),
                    };
                    match cmd.action.as_str() {
                        "navigate" => {
                            let target = cmd
                                .url
                                .as_deref()
                                .unwrap_or("https://www.google.com");
                            if let Some(ref child) = browser_child {
                                let _ = child.set_bounds(rect);
                                let _ = child.set_visible(true);
                                let _ = child.load_url(target);
                            } else if let Ok(child) = WebViewBuilder::new()
                                .with_url(target)
                                .with_bounds(rect)
                                .build_as_child(&window)
                            {
                                browser_child = Some(child);
                            }
                        }
                        "bounds" => {
                            if let Some(ref child) = browser_child {
                                let _ = child.set_bounds(rect);
                                let _ = child.set_visible(true);
                            }
                        }
                        "hide" => {
                            if let Some(ref child) = browser_child {
                                let _ = child.set_visible(false);
                            }
                        }
                        "back" => {
                            if let Some(ref child) = browser_child {
                                let _ = child.evaluate_script("history.back()");
                            }
                        }
                        "forward" => {
                            if let Some(ref child) = browser_child {
                                let _ = child.evaluate_script("history.forward()");
                            }
                        }
                        "reload" => {
                            if let Some(ref child) = browser_child {
                                let _ = child.evaluate_script("location.reload()");
                            }
                        }
                        _ => {}
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}
