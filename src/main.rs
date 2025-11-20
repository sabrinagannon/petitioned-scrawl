use clap::Parser;
use rusqlite::{params, Connection, Result};

#[derive(Parser)]
struct Cli {
    name: String,
    email: String,
}

fn main() -> Result<()> {
    let args = Cli::parse();
    let connection = Connection::open("petitioned-scrawl.db")?;
    connection.execute(
        "create table if not exists users (
            id integer primary key,
            name text not null,
            email text not null
        )",
        (),
    )?;

    connection.execute(
        "INSERT INTO users (name, email) values (?1, ?2)",
        params![args.name, args.email],
    )?;

    Ok(())
}
