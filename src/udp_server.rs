use crate::state_manager::{StateManager, StateSnapshot};
use serde::Deserialize;
use tokio::net::UdpSocket;
use tokio::sync::broadcast::Sender;
use tracing::{info, warn};

#[derive(Debug, Deserialize)]
pub struct UdpStateMsg {
    #[serde(rename = "type")]
    pub type_field: String,
    pub seq: u32,
    pub ts: u64,
    pub gps: [f64; 3],
    pub rot: [f32; 3],
}

#[derive(Debug, Deserialize)]
struct UdpMessageHeader {
    #[serde(rename = "type")]
    type_field: String,
}

pub async fn run_udp_server(
    state: StateManager,
    tx: Sender<StateSnapshot>,
) -> std::io::Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:7000").await?;
    info!("UDP server bound to 0.0.0.0:7000");

    let mut buf = [0u8; 65_535];

    loop {
        let (len, addr) = socket.recv_from(&mut buf).await?;
        let payload = &buf[..len];

        let header: UdpMessageHeader = match serde_json::from_slice(payload) {
            Ok(header) => header,
            Err(error) => {
                warn!(%addr, %error, "Failed to parse UDP packet as JSON");
                continue;
            }
        };

        if header.type_field != "state" {
            continue;
        }

        let msg: UdpStateMsg = match serde_json::from_slice(payload) {
            Ok(msg) => msg,
            Err(error) => {
                warn!(%addr, %error, "Failed to parse UDP state message");
                continue;
            }
        };

        let snapshot = StateSnapshot {
            seq: msg.seq,
            ts: msg.ts,
            gps: msg.gps,
            rot: msg.rot,
        };

        {
            let mut guard = state.write().await;
            *guard = Some(snapshot.clone());
        }

        info!(
            %addr,
            seq = snapshot.seq,
            ts = snapshot.ts,
            "Received UDP state message"
        );

        let _ = tx.send(snapshot);
    }
}
