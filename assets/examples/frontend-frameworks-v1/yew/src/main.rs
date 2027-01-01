use web_sys::HtmlInputElement;
use yew::prelude::*;

/// How many tasks to start with: `?5000` in the address, or 20.
fn count() -> usize {
    let search = web_sys::window().unwrap().location().search().unwrap();
    search.trim_start_matches('?').parse().unwrap_or(20)
}

#[component]
fn App() -> Html {
    let items = use_state(|| (1..=count()).map(|i| (AttrValue::from(format!("Task {i}")), false)).collect::<Vec<_>>());
    let draft = use_state(String::new);
    let left = items.iter().filter(|t| !t.1).count();
    let oninput = {
        let draft = draft.clone();
        move |e: InputEvent| draft.set(e.target_unchecked_into::<HtmlInputElement>().value())
    };
    let add = {
        let (items, draft) = (items.clone(), draft.clone());
        move |_: MouseEvent| {
            if !draft.is_empty() {
                let mut next = (*items).clone();
                next.push(((*draft).clone().into(), false));
                items.set(next);
                draft.set(String::new());
            }
        }
    };
    let rows = items.iter().enumerate().map(|(i, (name, done))| {
        let items = items.clone();
        let onchange = move |_: Event| {
            let mut next = (*items).clone();
            next[i].1 = !next[i].1;
            items.set(next);
        };
        html! { <label key={i}><input type="checkbox" checked={*done} {onchange} />{ " " }{ name }</label> }
    });
    html! {
        <div class="app">
            <div class="new">
                <input placeholder="New task" value={(*draft).clone()} {oninput} />
                <button onclick={add}>{ "Add" }</button>
            </div>
            <div>{ left }{ " left" }</div>
            <div class="list">{ for rows }</div>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
