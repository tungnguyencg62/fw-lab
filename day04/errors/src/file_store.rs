//! Bài 2. FileStore của Ngày 2, làm lại đúng cách.
//!
//! Đọc và ghi file có thể lỗi: file không có quyền, thư mục không tồn tại,
//! đĩa đầy, file bị sửa tay và hỏng. Ngày 2, trait không có chỗ để báo lỗi,
//! nên chỉ có hai lựa chọn tệ: `unwrap` (sập chương trình) hoặc lờ đi (mất dữ liệu).
//! Lần này các thao tác ghi trả `Result<_, StoreError>`.
//!
//! Đã cho sẵn: `StoreError`, trait `NoteStore`, `MemoryStore` (để tham khảo), và test.
//! Bạn viết: `FileStore` (các chỗ `todo!()`).
//! Chạy riêng bài này: cargo test file_store

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    pub title: String,
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    /// Lỗi đọc hoặc ghi file. `#[from]`: `?` tự đổi `std::io::Error` thành `StoreError::Io`.
    #[error("lỗi đọc hoặc ghi file")]
    Io(#[from] std::io::Error),
    /// Một dòng của file không phải JSON của `Note`. `line` đếm từ 1.
    /// Không có `#[from]`, vì cần thêm số dòng: tự tạo bằng `map_err`.
    #[error("file hỏng ở dòng {line}")]
    Corrupt {
        line: usize,
        #[source]
        source: serde_json::Error,
    },
}

/// Thao tác đọc (`get`, `list`) dùng dữ liệu đã nạp vào bộ nhớ nên không lỗi.
/// Thao tác ghi (`insert`, `remove`) có thể lỗi khi lưu xuống file.
pub trait NoteStore {
    fn insert(&mut self, title: &str) -> Result<u64, StoreError>;
    fn get(&self, id: u64) -> Option<&Note>;
    fn list(&self) -> Vec<&Note>;
    /// `Ok(true)`: đã xóa; `Ok(false)`: không có note đó.
    fn remove(&mut self, id: u64) -> Result<bool, StoreError>;
}

// ---------------------------------------------------------------------------
// MemoryStore: đã viết sẵn, để tham khảo. Không bao giờ lỗi, nhưng vẫn trả
// `Result` để cùng một trait với FileStore.
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct MemoryStore {
    notes: BTreeMap<u64, Note>,
    next_id: u64,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self {
            notes: BTreeMap::new(),
            next_id: 1,
        }
    }
}

impl NoteStore for MemoryStore {
    fn insert(&mut self, title: &str) -> Result<u64, StoreError> {
        let id = self.next_id;
        self.next_id += 1;
        self.notes.insert(
            id,
            Note {
                id,
                title: title.to_string(),
            },
        );
        Ok(id)
    }

    fn get(&self, id: u64) -> Option<&Note> {
        self.notes.get(&id)
    }

    fn list(&self) -> Vec<&Note> {
        self.notes.values().collect()
    }

    fn remove(&mut self, id: u64) -> Result<bool, StoreError> {
        Ok(self.notes.remove(&id).is_some())
    }
}

// ---------------------------------------------------------------------------
// FileStore: bạn viết.
//
// File: mỗi dòng một note dạng JSON, ví dụ {"id":1,"title":"sữa"}.
// Cách làm đơn giản nhất: giữ mọi note trong bộ nhớ (như MemoryStore), và
// sau mỗi lần insert hoặc remove thì ghi lại TOÀN BỘ file bằng `save()`.
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub struct FileStore {
    path: PathBuf,
    notes: BTreeMap<u64, Note>,
    next_id: u64,
}

impl FileStore {
    /// Mở store ở `path`.
    /// - File chưa có: store rỗng, `next_id` = 1. **Chưa** tạo file (chỉ tạo khi ghi lần đầu).
    /// - File có: đọc từng dòng, bỏ qua dòng trống. Dòng hỏng → `StoreError::Corrupt { line, .. }`.
    /// - `next_id` = id lớn nhất trong file + 1, để id không bao giờ trùng sau khi mở lại.
    /// - Lỗi đọc khác (không có quyền...) → `StoreError::Io`.
    ///
    /// Gợi ý API: `std::fs::read_to_string`, `std::io::ErrorKind::NotFound`,
    /// `serde_json::from_str::<Note>`, `.map_err(...)`.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();
        let content = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                if e.kind() == std::io::ErrorKind::NotFound {
                    return Ok(FileStore {
                        path,
                        notes: BTreeMap::new(),
                        next_id: 1,
                    });
                } else {
                    return Err(StoreError::Io(e));
                }
            }
        };
        let mut notes = BTreeMap::new();
        let mut max_id: u64 = 0;
        for (line_num, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let note: Note = serde_json::from_str(trimmed).map_err(|e| StoreError::Corrupt {
                line: line_num + 1,
                source: e,
            })?;

            max_id = max_id.max(note.id);

            notes.insert(note.id, note);
        }
        Ok(Self {
            path,
            notes,
            next_id: max_id + 1,
        })
    }
    /// Ghi toàn bộ note xuống file, mỗi dòng một JSON, theo thứ tự id.
    /// Gợi ý API: `serde_json::to_string`, `std::fs::write`.
    fn save(&self) -> Result<(), StoreError> {
        let mut buff = String::new();
        for note in self.notes.values() {
            let line = serde_json::to_string(note)
                .map_err(|e| StoreError::Io(std::io::Error::other(e)))?;
            buff.push_str(&line);
            buff.push('\n');
        }

        std::fs::write(&self.path, buff)?;
        Ok(())
    }
}

impl NoteStore for FileStore {
    fn insert(&mut self, title: &str) -> Result<u64, StoreError> {
        let id = self.next_id;
        let note = Note {
            id,
            title: title.to_string(),
        };
        self.notes.insert(id, note);

        if let Err(e) = self.save() {
            self.notes.remove(&id);
            return Err(e);
        }
        self.next_id += 1;
        Ok(id)
    }

    fn get(&self, id: u64) -> Option<&Note> {
        self.notes.get(&id)
    }

    fn list(&self) -> Vec<&Note> {
        self.notes.values().collect()
    }

    fn remove(&mut self, id: u64) -> Result<bool, StoreError> {
        let Some(removed) = self.notes.remove(&id) else {
            return Ok(false);
        };
        if let Err(e) = self.save() {
            self.notes.insert(removed.id, removed);
            return Err(e);
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Một bộ kiểm tra chung, chạy cho mọi store. Nhận `&mut dyn NoteStore`.
    /// Trong test, `?` dùng được vì hàm trả `Result`; lỗi làm test thất bại.
    fn check_store(store: &mut dyn NoteStore) -> Result<(), StoreError> {
        let a = store.insert("a")?;
        let b = store.insert("b")?;
        let c = store.insert("c")?;
        assert!(store.remove(a)?);
        assert!(!store.remove(a)?);
        let d = store.insert("d")?;
        assert!(d != b && d != c, "id {d} bị dùng lại");
        assert_eq!(store.get(b).map(|n| n.title.as_str()), Some("b"));
        assert_eq!(store.get(a), None);
        let ids: Vec<u64> = store.list().iter().map(|n| n.id).collect();
        assert_eq!(ids, vec![b, c, d]);
        Ok(())
    }

    #[test]
    fn memory_store_passes_the_common_checks() -> Result<(), StoreError> {
        check_store(&mut MemoryStore::new())
    }

    #[test]
    fn file_store_passes_the_common_checks() -> Result<(), StoreError> {
        let dir = tempfile::tempdir()?;
        check_store(&mut FileStore::open(dir.path().join("notes.jsonl"))?)
    }

    #[test]
    fn a_missing_file_is_an_empty_store_and_is_not_created() -> Result<(), StoreError> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("notes.jsonl");
        let store = FileStore::open(&path)?;
        assert!(store.list().is_empty());
        assert!(!path.exists(), "open() không được tạo file");
        Ok(())
    }

    #[test]
    fn notes_survive_reopening_and_ids_continue() -> Result<(), StoreError> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("notes.jsonl");
        {
            let mut store = FileStore::open(&path)?;
            store.insert("sữa")?;
            let two = store.insert("trứng")?;
            store.insert("muối")?;
            store.remove(two)?;
        } // store bị hủy ở đây; chỉ còn file
        let mut store = FileStore::open(&path)?;
        let titles: Vec<&str> = store.list().iter().map(|n| n.title.as_str()).collect();
        assert_eq!(titles, vec!["sữa", "muối"]);
        // id lớn nhất đang có là 3, nên id mới phải là 4.
        assert_eq!(store.insert("đường")?, 4);
        Ok(())
    }

    #[test]
    fn the_file_has_one_json_note_per_line() -> Result<(), StoreError> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("notes.jsonl");
        let mut store = FileStore::open(&path)?;
        store.insert("sữa")?;
        store.insert("trứng")?;
        let text = std::fs::read_to_string(&path)?;
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines,
            vec![r#"{"id":1,"title":"sữa"}"#, r#"{"id":2,"title":"trứng"}"#]
        );
        Ok(())
    }

    #[test]
    fn a_corrupt_line_is_reported_with_its_number() -> Result<(), StoreError> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("notes.jsonl");
        std::fs::write(&path, "{\"id\":1,\"title\":\"sữa\"}\n\nkhông phải json\n")?;
        match FileStore::open(&path) {
            Err(StoreError::Corrupt { line, .. }) => assert_eq!(line, 3),
            other => panic!("cần Corrupt ở dòng 3, nhận được {other:?}"),
        }
        Ok(())
    }

    #[test]
    fn a_write_error_is_returned_not_panicked() -> Result<(), StoreError> {
        let dir = tempfile::tempdir()?;
        // Thư mục cha không tồn tại: ghi file sẽ lỗi.
        let path = dir.path().join("khong-co-thu-muc-nay").join("notes.jsonl");
        let mut store = FileStore::open(&path)?;
        assert!(matches!(store.insert("sữa"), Err(StoreError::Io(_))));
        Ok(())
    }
}
