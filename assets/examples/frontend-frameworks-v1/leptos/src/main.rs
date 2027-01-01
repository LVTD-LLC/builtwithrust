use leptos::prelude::*;

/// How many tasks to start with: `?5000` in the address, or 20.
fn count() -> usize {
    let search = web_sys::window().unwrap().location().search().unwrap();
    search.trim_start_matches('?').parse().unwrap_or(20)
}

#[derive(Clone)]
struct Task {
    id: usize,
    name: String,
    done: RwSignal<bool>,
}

#[component]
fn App() -> impl IntoView {
    let task = |id, name| Task { id, name, done: RwSignal::new(false) };
    let items = RwSignal::new((1..=count()).map(|i| task(i, format!("Task {i}"))).collect::<Vec<_>>());
    let draft = RwSignal::new(String::new());
    let left = Memo::new(move |_| items.read().iter().filter(|t| !t.done.get()).count());
    let add = move |_| {
        if !draft.read_untracked().is_empty() {
            let id = items.read_untracked().len() + 1;
            items.write().push(task(id, std::mem::take(&mut *draft.write())));
        }
    };
    view! {
        <div class="app">
            <div class="new">
                <input placeholder="New task" bind:value=draft />
                <button on:click=add>"Add"</button>
            </div>
            <div>{left} " left"</div>
            <div class="list">
                <For each=move || items.get() key=|t| t.id let:t>
                    <label><input type="checkbox" bind:checked=t.done />" " {t.name}</label>
                </For>
            </div>
        </div>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
