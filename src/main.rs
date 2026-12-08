mod handlers;
mod models;
mod routes;
mod state;
use crate::state::AppState;
#[tokio::main]
async fn main() {
    let app = routes::app(state);
    let state = AppState::new();
    let listener = tokio::net::tcplistener::bind("0.0.0.0:3000").await.unwrap();
    println!("tasks are running on http://:localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
