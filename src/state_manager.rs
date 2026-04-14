use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StateSnapshot {
    pub seq: u32,
    pub ts: u64,
    pub gps: [f64; 3],
    pub rot: [f32; 3],
}

pub type StateManager = Arc<RwLock<Option<StateSnapshot>>>;

pub fn new_state_manager() -> StateManager {
    Arc::new(RwLock::new(None))
}
