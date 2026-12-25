use crossterm::*;
use dotenvy::*;
use passwqrd::*;
use sqlite;
use std::io::{self, Write};

fn main() {
    let connection = sqlite::open("passwords.db").unwrap();
    dotenv().ok();

    let password = var("password").expect("err");
    println!("{}", password);

    println!(
        r"
        _____                                    _
       |  __ \                                  | |
       | |__) |_ _ ___ _____      _____  _ __ __| |
       |  ___/ _` / __/ __\ \ /\ / / _ \| '__/ _` |
       | |  | (_| \__ \__ \\ V  V / (_) | | | (_| |
       |_|   \__, |___/___/ \_/\_/ \___/|_|  \__,_|
                | |
                |_|

        Password manager made by me
        "
    );
    loop {
        println!(
            "
        (1) Add login
        (2) List logins
        (3) Remove login
        (4) Generate password"
        );

        let mut option = String::new();
        io::stdin().read_line(&mut option).unwrap();

        // TODO use key events instead of match for option
        if let event::Event::Key(key) = event::read().unwrap() {
            if key.code == event::KeyCode::Char('q') {
                break;
            }
        }

        match option.trim() {
            "1" => {
                let mut username = String::new();
                let mut password = String::new();
                let mut app = String::new();

                print!("Username: ");
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut username).unwrap();

                print!("Password: ");
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut password).unwrap();

                print!("App: ");
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut app).unwrap();

                let new_profile = Profile {
                    username: username.trim().to_string(),
                    password: password.trim().to_string(),
                    app: app.trim().to_string(),
                };

                match new_profile.add(&connection) {
                    Ok(()) => println!("Login added successfully!"),
                    Err(e) => println!("Error adding login: {}", e),
                }
            }

            "2" => {
                Profile::list(&connection).unwrap();
            }

            "3" => {
                let mut app = String::new();

                print!("App to remove: ");
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut app).unwrap();

                match Profile::remove(app.trim(), &connection) {
                    Ok(()) => println!("Login removed!"),
                    Err(e) => println!("Error removing login: {}", e),
                }
            }

            "4" => {
                let password = new_password();
                println!("Generated password: {}", password);
            }

            _ => println!("Invalid option"),
        }
    }
}
