use opentui::prelude::*;
use passwqrd::*;
use std::io::{self, Write};

fn main() -> opentui::Result<()> {
    let connection = sqlite::open("passwords.db").unwrap();

    let app = App::new(AppOptions::default())?;
    let title = Text::new(&app, "Welcome to Passwqrd").fg(app.theme().muted);
    let list = Select::new(&app)
        .options([
            "Add login",
            "List logins",
            "Remove Login",
            "Generate Password",
            "Quit",
        ])
        .grow(1.0);

    app.root()
        .add(
            &View::new(&app)
                .border(BorderStyle::Rounded)
                .title("Logins")
                .padding(1)
                .grow(1.0)
                .child(&list),
        )
        .add(&title);
    list.on_select(move |cx, index, _option| match index {
        0 => {
            let username = String::new();
            let password = String::new();
            let application = String::new();

            // TODO username input

            // TODO password input

            // TODO application input

            let new_profile = Profile {
                username: username.trim().to_string(),
                password: password.trim().to_string(),
                app: application.trim().to_string(),
            };

            match new_profile.add(&connection) {
                Ok(()) => println!("Login added successfully!"),
                Err(e) => println!("Error adding login: {}", e),
            }
        }

        1 => {
            Profile::list(&connection).unwrap();
        }

        2 => {
            let mut app = String::new();

            print!("App to remove: ");
            io::stdout().flush().unwrap();
            io::stdin().read_line(&mut app).unwrap();

            match Profile::remove(app.trim(), &connection) {
                Ok(()) => println!("Login removed!"),
                Err(e) => println!("Error removing login: {}", e),
            }
        }

        3 => {
            let password = new_password();
            println!("Generated password: {}", password);
        }

        4 => cx.quit(),

        _ => println!("Invalid option"),
    });

    app.run()
}
