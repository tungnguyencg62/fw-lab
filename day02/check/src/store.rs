use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub id: u64,
    pub title: String,
}

pub trait NoteStore {
    fn insert(&mut self, title: &str) -> u64;
    fn get_by_id(&self, id: u64) -> Option<&Note>;
    fn get_all(&self) -> Vec<&Note>;
    fn remove(&mut self, id: u64) -> bool;
}

pub struct MemoryStore {
    notes: BTreeMap<u64, Note>,
    next_id: u64,
}

impl MemoryStore {
    pub fn new() -> Self {
        MemoryStore {
            notes: BTreeMap::new(),
            next_id: 1,
        }
    }
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl NoteStore for MemoryStore {
    fn insert(&mut self, title: &str) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let note = Note {
            id,
            title: title.to_string(),
        };
        self.notes.insert(id, note);
        id
    }

    fn get_by_id(&self, id: u64) -> Option<&Note> {
        self.notes.get(&id)
    }

    fn get_all(&self) -> Vec<&Note> {
        let mut list: Vec<&Note> = self.notes.values().collect();
        list.sort_by_key(|x| x.id);
        list
    }

    fn remove(&mut self, id: u64) -> bool {
        self.notes.remove(&id).is_some()
    }
}

pub struct FileStore {
    notes: Vec<Note>,
}

impl FileStore {
    pub fn new() -> Self {
        FileStore { notes: Vec::new() }
    }
}

impl Default for FileStore {
    fn default() -> Self {
        Self::new()
    }
}

impl NoteStore for FileStore {
    fn insert(&mut self, title: &str) -> u64 {
        let id = self.notes.len() as u64;
        let note = Note {
            id,
            title: title.to_string(),
        };
        self.notes.push(note);
        id
    }

    fn get_by_id(&self, id: u64) -> Option<&Note> {
        self.notes.get(id as usize)
    }

    fn get_all(&self) -> Vec<&Note> {
        let mut list: Vec<&Note> = self.notes.iter().collect();
        list.sort_by_key(|x| x.id);
        list
    }

    fn remove(&mut self, id: u64) -> bool {
        if (id as usize) < self.notes.len() {
            self.notes.remove(id as usize);
            true
        } else {
            false
        }
    }
}
