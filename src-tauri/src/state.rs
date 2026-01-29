use crate::blue_client::BlueClient;
use tokio::sync::Mutex;

pub struct AppState {
    pub client: Mutex<Option<BlueClient>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            client: Mutex::new(None),
        }
    }
}
