//! Bài 3. Server TCP đầu tiên: mỗi kết nối một task.
//!
//! Client gửi từng dòng chữ; server trả lại dòng đó viết hoa. Gửi `quit` thì server đóng
//! kết nối. Nhiều client cùng lúc, mỗi client một task: client chậm không làm client khác chờ.
//! Một server HTTP (axum, từ Ngày 16) có đúng cấu trúc này, chỉ thêm phần đọc HTTP.
//!
//! Thử bằng tay sau khi xong (cần `nc`, có sẵn trên Linux):
//!   - Terminal 1: `cargo run --example echo` (file `examples/echo.rs` đã viết sẵn)
//!   - Terminal 2: `nc 127.0.0.1 7878`, gõ `xin chào`, Enter → `XIN CHÀO`; gõ `quit` để thoát
//!
//! THỨ TỰ LÀM:
//!   1. `handle_connection`: cargo test one_client
//!   2. `serve`: cargo test -- many_clients quit
//!
//!   Cuối cùng: cargo test echo

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

/// MỤC ĐÍCH: phục vụ **một** kết nối tới khi client đóng hoặc gửi `quit`.
///
/// VIỆC CẦN LÀM:
///   1. Tách kết nối thành đầu đọc và đầu ghi: `let (reader, mut writer) = stream.into_split();`
///   2. Đọc theo dòng: `let mut lines = BufReader::new(reader).lines();`
///   3. Lặp: `while let Some(line) = lines.next_line().await? { ... }`.
///      `next_line` trả `Ok(None)` khi client đóng kết nối, nên vòng lặp dừng. Trong vòng lặp:
///      - `line.trim() == "quit"` → `break;`
///      - ngược lại, ghi dòng viết hoa kèm xuống dòng:
///        `writer.write_all(format!("{}\n", line.to_uppercase()).as_bytes()).await?;`
///   4. Trả `Ok(())`. Khi hàm kết thúc, `writer` bị hủy → kết nối được đóng.
///
/// VỀ `?`: lỗi mạng (client mất kết nối giữa chừng) trả về cho người gọi, như Ngày 4.
///
/// TEST: `one_client_gets_its_lines_back_in_upper_case`
pub async fn handle_connection(stream: TcpStream) -> std::io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    while let Some(line) = lines.next_line().await? {
        if line.trim() == "quit" {
            break;
        }
        writer
            .write_all(format!("{}\n", line.to_uppercase()).as_bytes())
            .await?;
    }
    Ok(())
}

/// MỤC ĐÍCH: nhận kết nối mãi mãi; mỗi kết nối một task.
///
/// VIỆC CẦN LÀM:
///   1. Vòng lặp vô tận: `loop { ... }`
///   2. Chờ kết nối mới: `let (stream, _addr) = listener.accept().await?;`
///   3. Giao cho một task riêng, để quay lại `accept` ngay:
///      ```text
///      tokio::spawn(async move {
///          if let Err(e) = handle_connection(stream).await {
///              eprintln!("connection error: {e}");
///          }
///      });
///      ```
///      Lỗi của **một** kết nối chỉ được ghi ra, không làm dừng cả server.
///
/// CẠM BẪY: viết `handle_connection(stream).await?;` thẳng trong vòng lặp (không `spawn`) thì
///   vẫn chạy, nhưng server phục vụ **từng client một**: client thứ hai chờ tới khi client đầu
///   thoát. Test `many_clients_are_served_at_the_same_time` sẽ treo. Thử một lần cho biết.
///
/// Kiểu trả về `std::io::Result<()>`: chỉ trả về khi `accept` lỗi (hiếm).
///
/// TEST: `many_clients_are_served_at_the_same_time`, `quit_closes_only_that_connection`
pub async fn serve(listener: TcpListener) -> std::io::Result<()> {
    loop {
        let (stream, _addr) = listener.accept().await?;
        tokio::spawn(async move {
            if let Err(e) = handle_connection(stream).await {
                eprintln!("connection error: {e}");
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::Lines;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};

    /// Mở server ở một cổng trống (cổng 0: hệ điều hành tự chọn), trả địa chỉ.
    async fn start_server() -> std::net::SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(serve(listener));
        addr
    }

    async fn connect(
        addr: std::net::SocketAddr,
    ) -> (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf) {
        let (r, w) = TcpStream::connect(addr).await.unwrap().into_split();
        (BufReader::new(r).lines(), w)
    }

    async fn send(w: &mut OwnedWriteHalf, line: &str) {
        w.write_all(format!("{line}\n").as_bytes()).await.unwrap();
    }

    #[tokio::test]
    async fn one_client_gets_its_lines_back_in_upper_case() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            handle_connection(stream).await.unwrap();
        });
        let (mut lines, mut w) = connect(addr).await;
        send(&mut w, "xin chào").await;
        assert_eq!(
            lines.next_line().await.unwrap().as_deref(),
            Some("XIN CHÀO") // Some("xin chào")
        );
        send(&mut w, "đi chợ").await;
        assert_eq!(lines.next_line().await.unwrap().as_deref(), Some("ĐI CHỢ"));
    }

    #[tokio::test]
    async fn many_clients_are_served_at_the_same_time() {
        let addr = start_server().await;
        let (mut lines_a, mut a) = connect(addr).await;
        let (mut lines_b, mut b) = connect(addr).await;
        // A kết nối trước nhưng chưa gửi gì; B vẫn phải được phục vụ ngay.
        send(&mut b, "b trước").await;
        assert_eq!(
            lines_b.next_line().await.unwrap().as_deref(),
            Some("B TRƯỚC")
        );
        send(&mut a, "a sau").await;
        assert_eq!(lines_a.next_line().await.unwrap().as_deref(), Some("A SAU"));
    }

    #[tokio::test]
    async fn quit_closes_only_that_connection() {
        let addr = start_server().await;
        let (mut lines_a, mut a) = connect(addr).await;
        let (mut lines_b, mut b) = connect(addr).await;
        send(&mut a, "quit").await;
        // Server đóng kết nối của A: đọc tiếp nhận `None` (hết dữ liệu).
        assert_eq!(lines_a.next_line().await.unwrap(), None);
        // B vẫn chạy bình thường.
        send(&mut b, "vẫn ở đây").await;
        assert_eq!(
            lines_b.next_line().await.unwrap().as_deref(),
            Some("VẪN Ở ĐÂY")
        );
    }
}
