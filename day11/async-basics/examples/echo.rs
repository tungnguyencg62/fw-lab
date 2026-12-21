//! Chạy server echo ở cổng 7878 để thử bằng tay: `cargo run --example echo`,
//! rồi ở terminal khác: `nc 127.0.0.1 7878`. Ctrl-C để dừng server.

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:7878").await?;
    println!("echo server listening on {}", listener.local_addr()?);
    async_basics::echo::serve(listener).await
}
