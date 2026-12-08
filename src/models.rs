use serde::{Deserialise, Serialize};
#[derive(Serialize, Clone)]
pub struct Task {
    id: u32,
    title: String,
    done: bool,
}

#[derive(Deserialize)]
pub struct CreateTask {
    pub title: String,
}

#[derive(Deserialize)]
pub struct UpadteTask {
    pub title: Option<String>,
    pub done: Option<bool>,
}
