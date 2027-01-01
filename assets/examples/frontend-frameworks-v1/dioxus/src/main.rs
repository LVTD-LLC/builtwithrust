use dioxus::prelude::*;

/// How many tasks to start with: `?5000` in the address, or 20.
fn count() -> usize {
    let search = web_sys::window().unwrap().location().search().unwrap();
    search.trim_start_matches('?').parse().unwrap_or(20)
}

fn app() -> Element {
    let mut items = use_signal(|| (1..=count()).map(|i| (format!("Task {i}"), false)).collect::<Vec<_>>());
    let mut draft = use_signal(String::new);
    let left = use_memo(move || items.read().iter().filter(|t| !t.1).count());
    rsx! {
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
    dioxus::launch(app);
}
