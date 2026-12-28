use opentui::prelude::*;

fn main() -> opentui::Result<()> {
    let app = App::new(AppOptions::default())?;
    let status = Text::new(&app, "Pick a task").fg(app.theme().muted);
    let list = Select::new(&app)
        .options(["Build", "Test", "Ship"])
        .grow(1.0);
    app.root()
        .add(
            &View::new(&app)
                .border(BorderStyle::Rounded)
                .title(" Tasks ")
                .padding(1)
                .grow(1.0)
                .child(&list),
        )
        .add(&status);
    list.on_select(move |_cx, _index, option| {
        status.set_text(format!("Selected {}", option.name));
    });
    app.on_key(|cx, key| {
        if key.matches("q") {
            cx.quit();
        }
    });
    list.focus();
    app.run()
}
