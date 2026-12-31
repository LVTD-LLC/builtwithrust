use eframe::egui;

struct Tasks { items: Vec<(String, bool)>, draft: String }

impl eframe::App for Tasks {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.draft);
                if ui.button("Add").clicked() && !self.draft.is_empty() {
                    self.items.push((std::mem::take(&mut self.draft), false));
                }
            });
            ui.label(format!("{} left", self.items.iter().filter(|t| !t.1).count()));
            let row = ui.spacing().interact_size.y;
            egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, row, self.items.len(), |ui, range| {
                for (name, done) in &mut self.items[range] { ui.checkbox(done, name.as_str()); }
            });
        });
    }
}

fn main() -> eframe::Result {
    let n: usize = std::env::var("TASKS").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
    let items = (1..=n).map(|i| (format!("Task {i}"), false)).collect();
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]), ..Default::default() };
    eframe::run_native("Tasks", options, Box::new(|_| Ok(Box::new(Tasks { items, draft: String::new() }))))
}
