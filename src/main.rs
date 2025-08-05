use axum::{
    routing::{get, post}, Router,
};

mod tasks;
mod routes;

#[tokio::main]
async fn main() {
    tokio::spawn(tasks::clear_pastes_midnight());
    tokio::spawn(tasks::check_pastes_hourly());

    let app = Router::new()
    .route("/", get(routes::root::gett))
    .route("/paste/{id}", get(routes::paste::gett))
    .route("/paste", post(routes::paste::postt));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3077").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
