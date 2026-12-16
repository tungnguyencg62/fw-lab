//! Bài 3. Một kiểu lỗi chung cho cả "API", giống `AppError` của framework
//! (`rust-backend-framework/crates/kernel/src/error.rs`).
//!
//! Mỗi tầng có lỗi riêng: parse có `OrderError`, store có `StoreError`.
//! Tầng trên cùng (handler HTTP) cần một kiểu duy nhất để biết:
//! - trả mã HTTP nào (404, 422, 500),
//! - `code` nào cho frontend (`not_found`, `validation_failed`, `internal_error`),
//! - có cần log mức `error` không (chỉ lỗi 5xx: lỗi của server, không phải của người dùng).
//!
//! Đây là lỗi số 6 của code cũ (`design.md` mục 14): log mọi lỗi ở mức `error`,
//! kể cả 401 và 404, nên log đầy lỗi giả và lỗi thật bị chìm.
//!
//! Bạn viết các chỗ `todo!()`. Không sửa enum và phần test.
//! Chạy riêng bài này: cargo test app_error

use crate::file_store::{NoteStore, StoreError};
use crate::parse::{OrderError, parse_order};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("không tìm thấy")]
    NotFound,
    /// Lỗi của người dùng: input sai.
    #[error(transparent)]
    Validation(#[from] OrderError),
    /// Lỗi của server: đĩa, file. Người dùng không làm gì sai.
    #[error("lỗi hệ thống")]
    Store(#[from] StoreError),
}

impl AppError {
    /// 404, 422 hoặc 500.
    pub fn status(&self) -> u16 {
        match self {
            AppError::NotFound => 404,
            AppError::Validation(_) => 422,
            AppError::Store(_) => 500,
        }
    }

    /// `"not_found"`, `"validation_failed"` hoặc `"internal_error"`.
    pub fn code(&self) -> &'static str {
        match self {
            AppError::NotFound => "not_found",
            AppError::Validation(_) => "validation_failed",
            AppError::Store(_) => "internal_error",
        }
    }

    /// Lỗi của server (5xx) hay không.
    pub fn is_server_error(&self) -> bool {
        // if let AppError::Store(_) = self {
        //     true
        // } else {
        //     false
        // }
        matches!(self, AppError::Store(_))
    }

    /// Thông báo trả cho người dùng.
    /// - Lỗi của người dùng: chi tiết, để họ sửa (`"dòng 3: số lượng phải lớn hơn 0"`).
    /// - Lỗi của server: chỉ `"lỗi hệ thống"`. **Không** lộ đường dẫn file hay chi tiết bên trong.
    pub fn public_message(&self) -> String {
        match self {
            AppError::NotFound => "Không tìm thấy".to_string(),
            AppError::Validation(order_error) => order_error.to_string(),
            AppError::Store(_) => "lỗi hệ thống".to_string(),
        }
    }
}

/// Tiêu đề của note `id`; không có thì `AppError::NotFound`.
/// Gợi ý: `Option::ok_or`.
pub fn title_of(store: &dyn NoteStore, id: u64) -> Result<String, AppError> {
    store
        .get(id)
        .map(|note| note.title.clone())
        .ok_or(AppError::NotFound)
}

/// Đọc đơn hàng và thêm một note cho mỗi dòng, tiêu đề dạng `"sữa x 2"`.
/// Trả về id của các note đã thêm.
///
/// Đọc **toàn bộ** đơn trước; đơn sai thì không thêm note nào.
/// Dùng `?` cho cả lỗi parse và lỗi store: nhờ `#[from]`, không cần `match` hay `map_err`.
pub fn import_order(store: &mut dyn NoteStore, text: &str) -> Result<Vec<u64>, AppError> {
    let items = parse_order(text)?;

    let titles: Vec<String> = items
        .into_iter()
        .map(|item| format!("{} x {}", item.0, item.1))
        .collect();
    let mut ids = Vec::with_capacity(titles.len());

    for title in &titles {
        ids.push(store.insert(title)?);
    }
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_store::{FileStore, MemoryStore};

    #[test]
    fn import_adds_one_note_per_line() {
        let mut store = MemoryStore::new();
        let ids = import_order(&mut store, "sữa x 2\ntrứng x 10").unwrap();
        assert_eq!(ids.len(), 2);
        assert_eq!(title_of(&store, ids[1]).unwrap(), "trứng x 10");
    }

    #[test]
    fn a_bad_order_is_a_422_and_adds_nothing() {
        let mut store = MemoryStore::new();
        let err = import_order(&mut store, "sữa x 2\nmuối").unwrap_err();
        assert_eq!(err.status(), 422);
        assert_eq!(err.code(), "validation_failed");
        assert!(!err.is_server_error());
        assert_eq!(
            err.public_message(),
            "dòng 2: thiếu ' x ' giữa tên và số lượng"
        );
        assert!(store.list().is_empty(), "đơn sai thì không thêm note nào");
    }

    #[test]
    fn a_missing_note_is_a_404() {
        let store = MemoryStore::new();
        let err = title_of(&store, 42).unwrap_err();
        assert_eq!(err.status(), 404);
        assert_eq!(err.code(), "not_found");
        assert!(!err.is_server_error());
    }

    #[test]
    fn a_disk_error_is_a_500_without_details() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("khong-co-thu-muc-nay").join("notes.jsonl");
        let mut store = FileStore::open(&path).unwrap();
        let err = import_order(&mut store, "sữa x 2").unwrap_err();
        assert_eq!(err.status(), 500);
        assert_eq!(err.code(), "internal_error");
        assert!(err.is_server_error());
        assert_eq!(err.public_message(), "lỗi hệ thống");
        assert!(!err.public_message().contains("khong-co-thu-muc-nay"));
    }
}
