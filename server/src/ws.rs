use crate::room::Room;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::Response;
use shared::protocol::{ClientMsg, ServerMsg};
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;

/// shortcut: one shared room, add a room registry when players need separate games.
#[derive(Clone)]
pub struct App {
    pub room: Arc<Mutex<Room>>,
    pub frames: broadcast::Sender<String>,
}

pub async fn handler(ws: WebSocketUpgrade, State(app): State<App>) -> Response {
    ws.max_message_size(1024).on_upgrade(move |socket| session(socket, app))
}

pub fn encode(msg: &ServerMsg) -> String {
    serde_json::to_string(msg).expect("ServerMsg serializes")
}

async fn send(socket: &mut WebSocket, text: String) -> bool {
    socket.send(Message::Text(text.into())).await.is_ok()
}

fn parse(msg: Message) -> Option<ClientMsg> {
    match msg {
        Message::Text(t) => serde_json::from_str(&t).ok(),
        _ => None,
    }
}

async fn session(mut socket: WebSocket, app: App) {
    let Some(Ok(first)) = socket.recv().await else { return };
    let Some(ClientMsg::Join { name, gender }) = parse(first) else {
        send(&mut socket, encode(&ServerMsg::Error { message: "send Join first".into() })).await;
        return;
    };
    let mut frames = app.frames.subscribe();
    let joined = app.room.lock().unwrap().join(&name, gender);
    let Some(id) = joined else {
        send(&mut socket, encode(&ServerMsg::Error { message: "room is full".into() })).await;
        return;
    };
    if send(&mut socket, encode(&ServerMsg::Welcome { id })).await {
        loop {
            tokio::select! {
                frame = frames.recv() => match frame {
                    Ok(text) => if !send(&mut socket, text).await { break },
                    // A slow client just skips old snapshots.
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(_) => break,
                },
                msg = socket.recv() => match msg {
                    Some(Ok(m)) => match parse(m) {
                        Some(ClientMsg::Input { dir }) => app.room.lock().unwrap().input(id, dir),
                        Some(ClientMsg::Choose { skill }) => app.room.lock().unwrap().choose(id, skill),
                        _ => {}
                    },
                    _ => break,
                },
            }
        }
    }
    app.room.lock().unwrap().leave(id);
}
