mod common;
mod media;
mod mining;
mod publisher;
mod selector;

use iced::widget::{button, column, container, text};
use iced::{Element, Task};
use rusqlite::Connection;

const SCHEMA: &str = include_str!("../assets/schema.sql");

#[derive(Debug, Clone)]
enum Message {
    InitDb,
    DbReady(String),
    DbError(String),
    SeedTopics,
    Seeded(String),
}

struct App {
    status: String,
}

impl Default for App {
    fn default() -> Self {
        Self { status: "Ready".into() }
    }
}

fn init_db() -> Result<String, String> {
    std::fs::create_dir_all("data").map_err(|e| e.to_string())?;
    let conn = Connection::open("data/realish.db").map_err(|e| e.to_string())?;
    conn.execute_batch(SCHEMA).map_err(|e| e.to_string())?;
    Ok("DB initialized".into())
}

fn seed_topics() -> Result<String, String> {
    let conn = Connection::open("data/realish.db").map_err(|e| e.to_string())?;
    let topics = [
        ("movie_vs_real", "Phim Mỹ vs Thực tế", "Khi tôi cày phim Mỹ quá nhiều...", "movie_vs_real"),
        ("school_vs_real", "Tiếng Anh trường vs Thực tế", "Khi tôi học tiếng Anh ở trường quá nhiều...", "school_vs_real"),
    ];
    for (slug, name, hook, mode) in topics {
        conn.execute(
            "INSERT OR IGNORE INTO topics (slug,name_vi,hook_vi,mode) VALUES (?,?,?,?)",
            rusqlite::params![slug, name, hook, mode],
        ).map_err(|e| e.to_string())?;
    }
    Ok("Topics seeded".into())
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::InitDb => Task::perform(async { init_db() }, |r| match r {
            Ok(s) => Message::DbReady(s),
            Err(e) => Message::DbError(e),
        }),
        Message::DbReady(s) => { app.status = s; Task::none() }
        Message::DbError(e) => { app.status = format!("Error: {}", e); Task::none() }
        Message::SeedTopics => Task::perform(async { seed_topics() }, |r| match r {
            Ok(s) => Message::Seeded(s),
            Err(e) => Message::DbError(e),
        }),
        Message::Seeded(s) => { app.status = s; Task::none() }
    }
}

fn view(app: &App) -> Element<'_, Message> {
    let content = column![
        text("Realish Pipeline").size(24),
        text(&app.status),
        button("Init Database").on_press(Message::InitDb),
        button("Seed Topics").on_press(Message::SeedTopics),
    ]
    .spacing(10);
    container(content).padding(20).into()
}

fn main() -> iced::Result {
    iced::run("Realish", update, view)
}
