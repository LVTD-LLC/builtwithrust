//! Existing listing enrichment; every byte is rendered through the public page cache.
use maud::{Markup, html};

const WINIT_030: &str = "https://github.com/rust-windowing/winit/tree/e9809ef54b18499bb4f2cac945719ecc2a61061b";
const WINIT_031_CHANGELOG: &str = "https://github.com/rust-windowing/winit/blob/b3ae182325380e092d003f72c9268cda182df0b5/winit/src/changelog/v0.31.md";
const HANDLER_DOCS: &str = "https://docs.rs/winit/0.30.13/winit/application/trait.ApplicationHandler.html";

const CARGO_030: &str = "cargo add winit
# Cargo.toml: winit = \"0.30.13\"";

const MAIN_030: &str = r#"use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

#[derive(Default)]
struct App {
    window: Option<Window>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let attrs = Window::default_attributes().with_title("winit 0.30");
            self.window = Some(event_loop.create_window(attrs).unwrap());
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                // Draw here with your renderer (wgpu, softbuffer, glutin...).
            }
            _ => {}
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.run_app(&mut App::default()).unwrap();
}"#;

const DEPRECATED: &str =
    "warning: use of deprecated method `winit::event_loop::EventLoop::<T>::run`: use `EventLoop::run_app` instead";

const NO_DISPLAY: &str = "neither WAYLAND_DISPLAY nor WAYLAND_SOCKET nor DISPLAY is set.";

const MAIN_031: &str = r#"use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowAttributes, WindowId};

#[derive(Default)]
struct App {
    window: Option<Box<dyn Window>>,
}

impl ApplicationHandler for App {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        if self.window.is_none() {
            let attrs = WindowAttributes::default().with_title("winit 0.31 beta");
            self.window = Some(event_loop.create_window(attrs).unwrap());
        }
    }

    fn window_event(&mut self, event_loop: &dyn ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                // Draw here with your renderer (wgpu, softbuffer, glutin...).
            }
            _ => {}
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.run_app(Box::new(App::default())).unwrap();
}"#;

pub fn context() -> Markup {
    html! {
        section class="task-guide prose winit-context" aria-labelledby="winit-rust" {
            h2 id="winit-rust" { "Winit in Rust: a minimal app that compiles today" }
            p {
                "Winit opens the window and hands your code its events. It does not draw anything: you pair it with a renderer such as "
                a href="/?stack=wgpu" { "wgpu" } ", softbuffer or glutin."
            }
            p {
                "On December 11, 2026, " code { "cargo add winit" } " installs "
                a href=(WINIT_030) { "0.30.13" } ", released March 2, 2026. That is the current stable version. "
                "Version 0.31 is still in beta (0.31.0-beta.5 came out December 8, 2026), and Cargo does not choose a beta unless you name it exactly."
            }
            pre { code { (CARGO_030) } }

            h3 id="winit-030-example" { "A minimal Winit 0.30 app" }
            p {
                "Since 0.30, your app implements "
                a href=(HANDLER_DOCS) { code { "ApplicationHandler" } }
                " and passes it to " code { "run_app" } ". Create the window inside " code { "resumed" }
                ", once the event loop is running, not before it starts:"
            }
            pre { code { (MAIN_030) } }
            p {
                "Many older tutorials pass a closure to " code { "EventLoop::run" } " instead. That still compiles on 0.30, with this warning:"
            }
            pre { code { (DEPRECATED) } }
            p {
                "If the program panics with an error that ends like the one below, nothing is wrong with your code. "
                "It is running somewhere without an X11 or Wayland session, such as a CI runner, a container or an SSH shell:"
            }
            pre { code { (NO_DISPLAY) } }

            h3 id="winit-031-beta" { "What changes in the 0.31 beta" }
            p {
                "The same program fails to compile against 0.31.0-beta.5, with six errors. These are the changes behind them, from the "
                a href=(WINIT_031_CHANGELOG) { "0.31 changelog" } ":"
            }
            ul {
                li {
                    "Create windows in " code { "can_create_surfaces" } ". "
                    code { "resumed" } " and " code { "suspended" } " are now sent only on iOS, Web and Android."
                }
                li {
                    code { "ActiveEventLoop" } " and " code { "Window" } " are traits now. Handlers take "
                    code { "&dyn ActiveEventLoop" } ", " code { "create_window" } " returns " code { "Box<dyn Window>" }
                    ", and you build attributes with " code { "WindowAttributes::default()" } "."
                }
                li { "In beta.5, " code { "run_app" } " takes a boxed handler: " code { "run_app(Box::new(app))" } "." }
                li {
                    "Size names refer to the surface: " code { "WindowEvent::Resized" } " is now " code { "SurfaceResized" }
                    ", and " code { "inner_size" } " is now " code { "surface_size" } "."
                }
                li {
                    code { "user_event" } " is replaced by " code { "user_wake_up" }
                    ", which carries no data. Send the data separately, for example over a channel."
                }
                li { "The minimum Rust version goes from 1.70 (0.30.13) to 1.88 (0.31.0-beta.5)." }
            }
            p { "The 0.30 example above, ported to 0.31.0-beta.5:" }
            pre { code { (MAIN_031) } }
            p {
                "Unless you need something only the beta has, stay on 0.30. Every app in this directory listed with Winit is on 0.30: "
                a href="/projects/alacritty" { "Alacritty" } " (0.30.9), "
                a href="/projects/neothesia" { "Neothesia" } " and "
                a href="/projects/vange-rs" { "vange-rs" } ". "
                "If you also use a crate that integrates with Winit, such as an egui or glutin integration, use the Winit version that crate depends on. "
                "Otherwise Cargo builds two copies of Winit, and their types do not mix. See "
                a href="/?stack=winit" { "all projects built with Winit" } "."
            }
            p class="muted" {
                "Checked "
                time datetime="2026-12-11" { "December 11, 2026" }
                " against winit 0.30.13 and 0.31.0-beta.5 from crates.io, with Rust 1.99.1 on Linux. "
                "Both examples compiled without warnings. We ran them only on a machine without a display, which produced the panic shown above, so we did not see a window open. "
                "App versions are read from each project's Cargo.toml on the same day."
            }
        }
    }
}
