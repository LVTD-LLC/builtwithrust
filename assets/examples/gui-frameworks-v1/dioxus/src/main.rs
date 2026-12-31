use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;

const CSS: &str = "html,body,#main{height:100%;margin:0}#main{font:14px sans-serif}.app{display:flex;flex-direction:column;gap:8px;height:100%;box-sizing:border-box;padding:12px}.new{display:flex;gap:8px}.new input{flex:1}.list{flex:1;overflow:auto}label{display:block;padding:3px 0}";

fn app() -> Element {
    let mut items = use_signal(|| {
        let n: usize = std::env::var("TASKS").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
        (1..=n).map(|i| (format!("Task {i}"), false)).collect::<Vec<_>>()
    });
    let mut draft = use_signal(String::new);
    let left = use_memo(move || items.read().iter().filter(|t| !t.1).count());
    rsx! {
        style { {CSS} }
        div { class: "app",
            div { class: "new",
                input { placeholder: "New task", value: "{draft}", oninput: move |e| draft.set(e.value()) }
                button { onclick: move |_| if !draft.read().is_empty() { items.write().push((draft.take(), false)) }, "Add" }
            }
            div { "{left} left" }
            div { class: "list",
                for (i, (name, done)) in items.read().iter().enumerate() {
                    label { key: "{i}",
                        input { r#type: "checkbox", checked: *done, onchange: move |e| items.write()[i].1 = e.checked() }
                        " {name}"
                    }
                }
            }
        }
    }
}

fn main() {
    let window = WindowBuilder::new().with_title("Tasks").with_inner_size(LogicalSize::new(800.0, 600.0));
    LaunchBuilder::desktop().with_cfg(Config::new().with_window(window).with_menu(None)).launch(app);
}
