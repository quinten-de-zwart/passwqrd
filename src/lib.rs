#![allow(dead_code)]
#![allow(unused)]

use rand::Rng;
use sqlite::Connection;

pub struct Profile {
    pub username: String,
    pub password: String,
    pub app: String,
}

impl Profile {
    pub fn add(&self, connection: &Connection) -> Result<(), sqlite::Error> {
        println!("-------------------");
        connection.execute(format!(
            "INSERT INTO apps (username, password, app)
                 VALUES ('{}', '{}', '{}')",
            self.username.replace('\'', "''"),
            self.password.replace('\'', "''"),
            self.app.replace('\'', "''")
        ))?;
        println!("-------------------");

        Ok(())
    }

    pub fn remove(app: &str, connection: &Connection) -> Result<(), sqlite::Error> {
        println!("-------------------");
        connection.execute(format!(
            "DELETE FROM apps WHERE app = '{}'",
            app.replace('\'', "''")
        ))?;
        println!("-------------------");
        Ok(())
    }

    pub fn list(connection: &Connection) -> Result<(), sqlite::Error> {
        let mut statement = connection.prepare("SELECT username, password, app FROM apps")?;
        println!("-------------------");
        while let sqlite::State::Row = statement.next()? {
            let username = statement.read::<String, _>("username")?;
            let password = statement.read::<String, _>("password")?;
            let app = statement.read::<String, _>("app")?;

            println!("App: {}", app);
            println!("Username: {}", username);
            println!("Password: {}", password);
            println!("-------------------");
        }

        Ok(())
    }
}

pub fn new_password() -> String {
    println!("-------------------");

    let len: usize = 15;
    rand::rng()
        .sample_iter(rand::distr::Alphanumeric)
        .take(len)
        .map(char::from)
        .collect()
}
