use axum::{
    Router,
    extract::Path,
    http::StatusCode,
    routing::{delete, get, put},
};
const PORT: u16 = 42000;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/{key}", get(read_key))
        .route("/{key}", put(write_key))
        .route("/{key}", delete(delete_key));
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{PORT}"))
        .await
        .unwrap();
    println!("Server listening port: {PORT}");
    axum::serve(listener, app).await.unwrap();
}

async fn read_key(Path(key): Path<String>) -> (StatusCode, String) {
    println!("read_key: key={:?}", key);
    (StatusCode::FOUND, format!("key={key}"))
}

async fn write_key(Path(key): Path<String>, value: String) -> (StatusCode, String) {
    println!("write_key: key={key}, value={value}");
    (StatusCode::CREATED, format!("key={key}, value={value}"))
}

async fn delete_key(Path(key): Path<String>) -> (StatusCode, String) {
    println!("delete_key: key={:?}", key);
    (StatusCode::OK, format!("key={key}"))
}
