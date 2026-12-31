use std::sync::Mutex;
use tauri::State;

type Items = Mutex<Vec<(String, bool)>>;

#[tauri::command]
fn tasks(items: State<Items>) -> Vec<(String, bool)> { items.lock().unwrap().clone() }

#[tauri::command]
fn add(name: String, items: State<Items>) { items.lock().unwrap().push((name, false)); }

#[tauri::command]
fn toggle(index: usize, done: bool, items: State<Items>) { items.lock().unwrap()[index].1 = done; }

fn main() {
    let n: usize = std::env::var("TASKS").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
    let items: Vec<(String, bool)> = (1..=n).map(|i| (format!("Task {i}"), false)).collect();
    tauri::Builder::default()
        .manage(Mutex::new(items))
        .invoke_handler(tauri::generate_handler![tasks, add, toggle])
        .run(tauri::generate_context!())
        .expect("tauri failed");
}
