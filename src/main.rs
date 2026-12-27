use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use dotenvy::*;
use passwqrd::*;
use sqlite;
use std::io::{self, Write};
use std::process::Command;

fn main() {
    dotenv().ok();

    let password = var("password").expect("err");
    let db_dir = var("db_dir").expect("err");
    let connection = sqlite::open(&db_dir).unwrap();

    connection
        .execute(
            "CREATE TABLE IF NOT EXISTS apps (
            app TEXT NOT NULL,
            username TEXT NOT NULL,
            password TEXT NOT NULL UNIQUE
        )",
        )
        .unwrap();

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
        (4) Generate password
        (5) Lock/Unlock Database
        (q) Quit
        "
        );

        enable_raw_mode().unwrap();

        let option = loop {
            if let Event::Key(key) = event::read().unwrap() {
                match key.code {
                    KeyCode::Char(c) => break c.to_string(),
                    _ => continue,
                }
            }
        };

        disable_raw_mode().unwrap();

        match option.as_str() {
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

            "5" => {
                let output = Command::new("ccrypt")
                    .arg(&db_dir)
                    .output()
                    .expect("Failed to encrypy");

                if output.status.success() {
                    // println!("Database encrypted");
                    println!("{}", String::from_utf8_lossy(&output.stdout));
                } else {
                    eprintln!(
                        "Encryption Failed: {}",
                        String::from_utf8_lossy(&output.stderr)
                    );
                }
            }

            "q" => break,

            _ => println!("Invalid option"),
        }
    }
}
