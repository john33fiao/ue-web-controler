mod config;
mod input_manager;
mod state_manager;
mod udp_server;
mod websocket_server;

use crate::config::{DEFAULT_HTTP_BIND_ADDR, UDP_SEND_TARGET_ADDR};
use crate::input_manager::{new_input_manager, InputState};
use crate::state_manager::{new_state_manager, StateSnapshot};
use crate::udp_server::run_udp_server;
use crate::websocket_server::ws_router;
use serde::Serialize;
use std::{
    env,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::net::{TcpListener, UdpSocket};
use tokio::sync::broadcast;
use tower_http::services::ServeDir;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

#[derive(Serialize)]
struct UdpInputMsg {
    #[serde(rename = "type")]
    type_: &'static str,
    seq: u32,
    ts: u64,
    #[serde(rename = "move")]
    move_: [i8; 3],
    rotate: [i8; 3],
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let (tx, rx) = broadcast::channel::<StateSnapshot>(16);
    drop(rx);

    let state = new_state_manager();
    let input = new_input_manager();

    tokio::spawn(run_udp_server(state.clone(), tx.clone()));
    tokio::spawn(run_input_tick_loop(input.clone()));

    let router = axum::Router::new()
        .merge(ws_router(input.clone(), tx.clone()))
        .fallback_service(ServeDir::new("static"));

    let http_bind_addr =
        env::var("HTTP_BIND_ADDR").unwrap_or_else(|_| DEFAULT_HTTP_BIND_ADDR.to_string());
    let listener = TcpListener::bind(&http_bind_addr).await?;
    info!(addr = %http_bind_addr, "HTTP server listening");

    axum::serve(listener, router).await?;

    Ok(())
}

async fn run_input_tick_loop(
    input: crate::input_manager::InputManager,
) -> Result<(), std::io::Error> {
    let socket = UdpSocket::bind("0.0.0.0:0").await?;
    let mut interval = tokio::time::interval(Duration::from_millis(100));
    let mut seq = 0u32;

    loop {
        interval.tick().await;

        let InputState { mov, rotate } = input.read().await.clone();
        let message = UdpInputMsg {
            type_: "input",
            seq,
            ts: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
            move_: mov,
            rotate,
        };

        let payload = match serde_json::to_vec(&message) {
            Ok(payload) => payload,
            Err(error) => {
                warn!(%error, seq, "Failed to serialize UDP input message");
                seq = seq.wrapping_add(1);
                continue;
            }
        };

        if let Err(error) = socket.send_to(&payload, UDP_SEND_TARGET_ADDR).await {
            warn!(%error, seq, "Failed to send UDP input message");
        }

        seq = seq.wrapping_add(1);
    }
}
