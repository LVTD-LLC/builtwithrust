use slint::{Model, ModelRc, VecModel};
use std::rc::Rc;

slint::slint! {
    #[edition = "1.19"]
    import { Button, CheckBox, LineEdit, ListView } from "std-widgets.slint";
    export struct Task { name: string, done: bool }
    export component Window1 inherits Window {
        title: "Tasks";
        preferred-width: 800px;
        preferred-height: 600px;
        in property <[Task]> tasks;
        in property <int> left;
        callback add(string);
        callback toggled(int, bool);
        VerticalLayout {
            padding: 12px; spacing: 8px;
            HorizontalLayout {
                spacing: 8px;
                draft := LineEdit { placeholder-text: "New task"; }
                Button { text: "Add"; clicked => { root.add(draft.text); draft.text = ""; } }
            }
            Text { text: root.left + " left"; }
            ListView {
                for task[i] in root.tasks: CheckBox {
                    text: task.name; checked: task.done;
                    toggled => { root.toggled(i, self.checked); }
                }
            }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let n: usize = std::env::var("TASKS").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
    let model = Rc::new(VecModel::from_iter((1..=n).map(|i| Task { name: format!("Task {i}").into(), done: false })));
    let ui = Window1::new()?;
    ui.set_tasks(ModelRc::from(model.clone()));
    ui.set_left(n as i32);
    let count = { let (ui, model) = (ui.as_weak(), model.clone()); move || ui.unwrap().set_left(model.iter().filter(|t| !t.done).count() as i32) };
    ui.on_add({ let (model, count) = (model.clone(), count.clone()); move |name| if !name.is_empty() { model.push(Task { name, done: false }); count(); } });
    ui.on_toggled(move |i, done| { let mut t = model.row_data(i as usize).unwrap(); t.done = done; model.set_row_data(i as usize, t); count(); });
    ui.run()
}
