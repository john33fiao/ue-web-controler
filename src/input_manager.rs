use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone, Debug)]
pub struct InputState {
    pub mov: [i8; 3],
    pub rotate: [i8; 3],
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            mov: [0, 0, 0],
            rotate: [0, 0, 0],
        }
    }
}

pub type InputManager = Arc<RwLock<InputState>>;

pub fn new_input_manager() -> InputManager {
    Arc::new(RwLock::new(InputState::default()))
}

pub async fn update_input(manager: &InputManager, new_state: InputState) {
    *manager.write().await = new_state;
}
