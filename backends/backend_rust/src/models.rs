use std::sync::Mutex;
use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Serialize)]
pub struct AppState {
    pub submissions: Mutex<Vec<TestSubmission>>,
}

#[derive(Deserialize, Debug, Serialize, Clone)]
pub struct TestSubmission {
    pub username: String,
    pub q1: u8,
}
