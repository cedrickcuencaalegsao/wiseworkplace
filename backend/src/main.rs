#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("Backend running on http://127.0.0.1:3000");
    axum::serve(listener, backend::app()).await
}