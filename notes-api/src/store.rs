//! "Database" tạm thời: các note nằm trong bộ nhớ. ĐÃ VIẾT SẴN, chỉ đọc.
//!
//! Ngày 25 sẽ thay file này bằng PostgreSQL; handler gần như không đổi, chỉ thêm `.await`.
//! Đọc kỹ cách dùng `RwLock` và `AtomicU64` (Ngày 7 và 11):
//!   - `RwLock`: nhiều request đọc cùng lúc được; ghi thì độc quyền.
//!   - Khóa luôn được mở **trước khi** hàm trả về, và không có `.await` nào trong lúc giữ khóa.
//!   - `AtomicU64`: cấp id mới mà không cần khóa; hai request đồng thời không bao giờ cùng id.

use std::collections::BTreeMap;
use std::sync::RwLock;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::models::Note;

#[derive(Debug, Default)]
pub struct Store {
    notes: RwLock<BTreeMap<u64, Note>>,
    last_id: AtomicU64,
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    /// Thêm note mới. id bắt đầu từ 1, tăng dần, không bao giờ dùng lại.
    pub fn insert(&self, title: &str, body: &str) -> Note {
        let id = self.last_id.fetch_add(1, Ordering::SeqCst) + 1;
        let note = Note {
            id,
            title: title.to_string(),
            body: body.to_string(),
        };
        self.notes.write().unwrap().insert(id, note.clone());
        note
    }

    /// Mọi note, theo id tăng dần.
    pub fn list(&self) -> Vec<Note> {
        self.notes.read().unwrap().values().cloned().collect()
    }

    pub fn get(&self, id: u64) -> Option<Note> {
        self.notes.read().unwrap().get(&id).cloned()
    }

    /// Sửa các trường có giá trị (`Some`). `None` nếu không có note đó.
    pub fn update(&self, id: u64, title: Option<&str>, body: Option<&str>) -> Option<Note> {
        let mut notes = self.notes.write().unwrap();
        let note = notes.get_mut(&id)?;
        if let Some(title) = title {
            note.title = title.to_string();
        }
        if let Some(body) = body {
            note.body = body.to_string();
        }
        Some(note.clone())
    }

    /// `true` nếu đã xóa, `false` nếu không có note đó.
    pub fn remove(&self, id: u64) -> bool {
        self.notes.write().unwrap().remove(&id).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_start_at_one_and_are_never_reused() {
        let store = Store::new();
        let a = store.insert("a", "");
        let b = store.insert("b", "");
        assert_eq!((a.id, b.id), (1, 2));
        assert!(store.remove(a.id));
        assert_eq!(store.insert("c", "").id, 3);
    }

    #[test]
    fn update_changes_only_the_given_fields() {
        let store = Store::new();
        let note = store.insert("cũ", "nội dung");
        let updated = store.update(note.id, Some("mới"), None).unwrap();
        assert_eq!(updated.title, "mới");
        assert_eq!(updated.body, "nội dung");
        assert_eq!(store.update(99, Some("x"), None), None);
    }

    #[test]
    fn list_is_ordered_by_id() {
        let store = Store::new();
        store.insert("b", "");
        store.insert("a", "");
        let titles: Vec<String> = store.list().into_iter().map(|n| n.title).collect();
        assert_eq!(titles, ["b", "a"]);
    }
}
