use sycamore::prelude::*;

/// How many tasks to start with: `?5000` in the address, or 20.
fn count() -> usize {
    let search = web_sys::window().unwrap().location().search().unwrap();
    search.trim_start_matches('?').parse().unwrap_or(20)
}

#[derive(Clone, PartialEq)]
struct Task {
    id: usize,
    name: String,
    done: Signal<bool>,
}

#[component]
fn App() -> View {
    let task = |id, name| Task { id, name, done: create_signal(false) };
    let items = create_signal((1..=count()).map(|i| task(i, format!("Task {i}"))).collect::<Vec<_>>());
    let draft = create_signal(String::new());
    let left = create_memo(move || items.with(|all| all.iter().filter(|t| !t.done.get()).count()));
    let add = move |_| {
        if draft.with_untracked(|d| !d.is_empty()) {
            let id = items.with_untracked(Vec::len) + 1;
            items.update(|all| all.push(task(id, draft.take())));
        }
    };
    view! {
        div(class="app") {
            div(class="new") {
                input(placeholder="New task", bind:value=draft)
                button(on:click=add) { "Add" }
            }
            div { (left.get()) " left" }
            div(class="list") {
                Keyed(
                    list=items,
                    key=|t| t.id,
                    view=|t| view! { label { input(r#type="checkbox", bind:checked=t.done) " " (t.name) } },
                )
            }
        }
    }
}

fn main() {
    sycamore::render(App);
}
