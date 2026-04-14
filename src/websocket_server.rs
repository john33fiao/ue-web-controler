use crate::input_manager::{update_input, InputManager, InputState};
use crate::state_manager::StateSnapshot;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::Response,
    routing::get,
    Router,
};
use futures::{SinkExt, StreamExt};
use serde::Deserialize;
use tokio::sync::broadcast;
use tracing::{info, warn};

#[derive(Clone)]
struct WsAppState {
    input: InputManager,
    tx: broadcast::Sender<StateSnapshot>,
}

#[derive(Debug, Deserialize)]
struct WsInputMsg {
    #[serde(rename = "move")]
    mov: [i8; 3],
    rotate: [i8; 3],
}

pub fn ws_router(input: InputManager, tx: broadcast::Sender<StateSnapshot>) -> Router {
    let state = WsAppState { input, tx };

    Router::new().route("/ws", get(ws_upgrade)).with_state(state)
}

async fn ws_upgrade(ws: WebSocketUpgrade, State(state): State<WsAppState>) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: WsAppState) {
    let mut rx = state.tx.subscribe();
    let (mut sender, mut receiver) = socket.split();

    info!("WebSocket client connected");

    loop {
        tokio::select! {
            snapshot = rx.recv() => {
                match snapshot {
                    Ok(snapshot) => {
                        let payload = match serde_json::to_string(&snapshot) {
                            Ok(payload) => payload,
                            Err(error) => {
                                warn!(%error, "Failed to serialize state snapshot");
                                continue;
                            }
                        };

                        if let Err(error) = sender.send(Message::Text(payload.into())).await {
                            warn!(%error, "Failed to send WebSocket message");
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(skipped)) => {
                        warn!(skipped, "WebSocket client lagged behind broadcast channel");
                    }
                    Err(broadcast::error::RecvError::Closed) => {
                        break;
                    }
                }
            }
            incoming = receiver.next() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        match serde_json::from_str::<WsInputMsg>(text.as_str()) {
                            Ok(msg) => {
                                let new_state = InputState {
                                    mov: msg.mov,
                                    rotate: msg.rotate,
                                };

                                update_input(&state.input, new_state).await;
                            }
                            Err(error) => {
                                warn!(%error, "Failed to parse WebSocket input message");
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) => {
                        break;
                    }
                    Some(Ok(_)) => {}
                    Some(Err(error)) => {
                        warn!(%error, "WebSocket receive error");
                        break;
                    }
                    None => {
                        break;
                    }
                }
            }
        }
    }

    info!("WebSocket client disconnected");
}
