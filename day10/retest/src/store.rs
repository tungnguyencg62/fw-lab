//! Bài 3. Đề: `DE_BAI.md`, Bài 3. Không sửa chữ ký của các mục `pub`.
//! Được thêm field, biến thể lỗi, hàm riêng tư tùy ý.
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Note {
    pub id: u64,
    pub title: String,
}

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("Lỗi hệ thống file: {0}")]
    Io(#[from] std::io::Error),

    #[error("Dữ liệu file bị hỏng hoặc không đúng định dạng")]
    CorruptData,
}

pub trait NoteStore {
    fn insert(&mut self, title: &str) -> Result<u64, StoreError>;
    fn get(&self, id: u64) -> Option<&Note>;
    fn list(&self) -> Vec<&Note>;
    fn remove(&mut self, id: u64) -> Result<bool, StoreError>;
}

pub struct MemoryStore {
    next_id: u64,
    notes: BTreeMap<u64, Note>,
}
impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryStore {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            notes: BTreeMap::new(),
        }
    }
    pub(crate) fn load_notes(&mut self, notes: Vec<Note>) {
        let mut max_id = 0;
        for note in notes {
            if note.id > max_id {
                max_id = note.id;
            }
            self.notes.insert(note.id, note);
        }
        if max_id >= self.next_id {
            self.next_id = max_id + 1;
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

pub struct FileStore {
    path: PathBuf,
    memory: MemoryStore,
}

impl FileStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();

        if !path.exists() {
            return Ok(Self {
                path,
                memory: MemoryStore::new(),
            });
        }

        let content = fs::read_to_string(&path)?;

        let notes: Vec<Note> =
            serde_json::from_str(&content).map_err(|_| StoreError::CorruptData)?;

        let mut memory = MemoryStore::new();
        memory.load_notes(notes);

        Ok(Self { path, memory })
    }

    fn save_to_disk(&self) -> Result<(), StoreError> {
        let notes_vec: Vec<&Note> = self.memory.list();
        let json = serde_json::to_string(&notes_vec).map_err(|_| StoreError::CorruptData)?;
        fs::write(&self.path, json)?;
        Ok(())
    }
}

impl NoteStore for FileStore {
    fn insert(&mut self, title: &str) -> Result<u64, StoreError> {
        let id = self.memory.insert(title)?;

        if let Err(e) = self.save_to_disk() {
            self.memory.notes.remove(&id);

            return Err(e);
        }

        Ok(id)
    }

    fn get(&self, id: u64) -> Option<&Note> {
        self.memory.get(id)
    }

    fn list(&self) -> Vec<&Note> {
        self.memory.list()
    }

    fn remove(&mut self, id: u64) -> Result<bool, StoreError> {
        let note_opt = self.memory.notes.remove(&id);
        if note_opt.is_none() {
            return Ok(false);
        }

        if let Err(e) = self.save_to_disk() {
            let note = note_opt.unwrap();
            self.memory.notes.insert(note.id, note);
            return Err(e);
        }

        Ok(true)
    }
}

pub fn titles<S: NoteStore>(store: &S) -> Vec<String> {
    store
        .list()
        .into_iter()
        .map(|note| note.title.clone())
        .collect()
}

pub fn add_many(store: &mut dyn NoteStore, titles: &[&str]) -> Result<Vec<u64>, StoreError> {
    let mut ids = Vec::new();
    for title in titles {
        let id = store.insert(title)?;
        ids.push(id);
    }
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn test_store_common(store: &mut dyn NoteStore) {
        let id1 = store.insert("Note 1").unwrap();
        let id2 = store.insert("Note 2").unwrap();
        assert_eq!(store.get(id1).unwrap().title, "Note 1");

        let list = store.list();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, id1);
        assert_eq!(list[1].id, id2);

        assert!(store.remove(id1).unwrap());
        assert!(!store.remove(id1).unwrap());

        let id3 = store.insert("Note 3").unwrap();
        assert_ne!(id3, id1);
        assert_eq!(id3, id2 + 1);
    }

    #[test]
    fn test_memory_store_common() {
        let mut store = MemoryStore::new();
        test_store_common(&mut store);
    }

    #[test]
    fn test_file_store_common() {
        let temp_path = "test_common.json";
        let mut store = FileStore::open(temp_path).unwrap();
        test_store_common(&mut store);
        fs::remove_file(temp_path).ok();
    }

    #[test]
    fn test_file_store_reopen_and_continue_id() {
        let path = "test_reopen.json";

        let _ = std::fs::remove_file(path);

        {
            let mut store = FileStore::open(path).unwrap();
            store.insert("A").unwrap();
            store.insert("B").unwrap();
        }

        {
            let mut store = FileStore::open(path).unwrap();

            assert_eq!(store.list().len(), 2);

            let id3 = store.insert("C").unwrap();

            assert_eq!(id3, 3);
        }

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn test_file_store_missing_file_no_create() {
        let path = "this_file_does_not_exist_12345.json";
        let _ = fs::remove_file(path);

        let store = FileStore::open(path).unwrap();
        assert_eq!(store.list().len(), 0);
        assert!(!std::path::Path::new(path).exists());

        fs::remove_file(path).ok();
    }

    #[test]
    fn test_file_store_corrupt_data() {
        let path = "test_corrupt.json";
        fs::write(path, "đây không phải là json hợp lệ { { {").unwrap();

        let result = FileStore::open(path);
        assert!(matches!(result, Err(StoreError::CorruptData)));

        fs::remove_file(path).ok();
    }

    #[test]
    fn test_file_store_write_error_no_panic() {
        let path = "/khong_co_thu_muc_nay/test_error.json";
        let mut store = FileStore::open(path).unwrap();

        let result = store.insert("Note");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), StoreError::Io(_)));
    }

    #[test]
    fn test_titles_and_add_many() {
        let mut store = MemoryStore::new();

        let ids = add_many(&mut store, &["First", "Second"]).unwrap();
        assert_eq!(ids, vec![1, 2]);

        let titles_list = titles(&store);
        assert_eq!(titles_list, vec!["First".to_string(), "Second".to_string()]);
    }
}
