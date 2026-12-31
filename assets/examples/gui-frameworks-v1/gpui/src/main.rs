use gpui_kit::component::{button::Button, checkbox::Checkbox, h_flex, input::{Input, InputState}, v_flex};
use gpui_kit::*;

struct Tasks { items: Vec<(SharedString, bool)>, draft: Entity<InputState> }

impl Tasks {
    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.draft.read(cx).value();
        if name.is_empty() { return; }
        self.items.push((name, false));
        self.draft.update(cx, |d, cx| d.set_value("", window, cx));
        cx.notify();
    }
}

impl Render for Tasks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let left = self.items.iter().filter(|t| !t.1).count();
        v_flex().size_full().p_3().gap_2()
            .child(h_flex().gap_2()
                .child(Input::new(&self.draft))
                .child(Button::new("add").label("Add").on_click(cx.listener(|this, _, window, cx| this.add(window, cx)))))
            .child(format!("{left} left"))
            .child(uniform_list("tasks", self.items.len(), cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                range.map(|i| {
                    let (name, done) = this.items[i].clone();
                    div().py_1().child(Checkbox::new(i).label(name).checked(done).on_click(cx.listener(move |this, done, _, cx| { this.items[i].1 = *done; cx.notify(); })))
                }).collect::<Vec<_>>()
            })).flex_1())
    }
}

fn main() {
    let n: usize = std::env::var("TASKS").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);
        let bounds = Bounds::centered(None, size(px(800.), px(600.)), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), titlebar: Some(TitlebarOptions { title: Some("Tasks".into()), ..Default::default() }), ..Default::default() };
        gpui_kit::open_window(options, cx, move |window, cx| {
            let draft = cx.new(|cx| InputState::new(window, cx).placeholder("New task"));
            cx.new(|_| Tasks { items: (1..=n).map(|i| (format!("Task {i}").into(), false)).collect(), draft })
        }).detach_and_log_err(cx);
    });
}
