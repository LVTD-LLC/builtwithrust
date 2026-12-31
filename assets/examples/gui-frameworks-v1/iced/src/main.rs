use iced::widget::{button, checkbox, column, row, scrollable, text, text_input};
use iced::{Element, Fill};

struct Tasks { items: Vec<(String, bool)>, draft: String }

#[derive(Debug, Clone)]
enum Message { Draft(String), Add, Toggle(usize, bool) }

fn update(state: &mut Tasks, message: Message) {
    match message {
        Message::Draft(s) => state.draft = s,
        Message::Add => if !state.draft.is_empty() { state.items.push((std::mem::take(&mut state.draft), false)) },
        Message::Toggle(i, done) => state.items[i].1 = done,
    }
}

fn view(state: &Tasks) -> Element<'_, Message> {
    let list = column(state.items.iter().enumerate().map(|(i, (name, done))| {
        checkbox(*done).label(name.as_str()).on_toggle(move |d| Message::Toggle(i, d)).into()
    })).spacing(6).width(Fill);
    column![
        row![text_input("New task", &state.draft).on_input(Message::Draft), button("Add").on_press(Message::Add)].spacing(8),
        text(format!("{} left", state.items.iter().filter(|t| !t.1).count())),
        scrollable(list).height(Fill),
    ].spacing(8).padding(12).into()
}

fn boot() -> Tasks {
    let n: usize = std::env::var("TASKS").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
    Tasks { items: (1..=n).map(|i| (format!("Task {i}"), false)).collect(), draft: String::new() }
}

fn main() -> iced::Result {
    iced::application(boot, update, view).title("Tasks").window_size((800.0, 600.0)).run()
}
