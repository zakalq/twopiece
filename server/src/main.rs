mod room;
mod ws;

use axum::{routing::get, Router};
use shared::protocol::ServerMsg;
use tower_http::services::ServeDir;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const TICK: Duration = Duration::from_millis(50);

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = ws::App {
        room: Arc::new(Mutex::new(room::Room::new())),
        frames: tokio::sync::broadcast::channel(4).0,
    };

    let game = app.clone();
    tokio::spawn(async move {
        let mut timer = tokio::time::interval(TICK);
        loop {
            timer.tick().await;
            let state = {
                let mut room = game.room.lock().unwrap();
                room.tick(TICK.as_secs_f32());
                room.state()
            };
            // Err only means nobody is connected.
            let _ = game.frames.send(ws::encode(&ServerMsg::State(state)));
        }
    });

    let addr = std::env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("listening on ws://{addr}/ws");
    println!("play at http://{addr}");
    let web = ServeDir::new("client/web");
    // A file in assets/custom replaces the default one with the same relative path.
    let assets = ServeDir::new("assets/custom").fallback(ServeDir::new("assets"));
    let router = Router::new().route("/ws", get(ws::handler)).nest_service("/assets", assets).fallback_service(web).with_state(app);
    axum::serve(listener, router).await
}
