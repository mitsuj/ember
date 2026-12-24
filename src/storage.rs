use std::collections::HashMap;

#[derive(Default)]
pub struct Cache {
    entries: HashMap<String, Vec<u8>>,
}

impl Cache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, key: String, value: Vec<u8>) {
        self.entries.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<&[u8]> {
        self.entries.get(key).map(Vec::as_slice)
    }

    pub fn delete(&mut self, key: &str) -> bool {
        self.entries.remove(key).is_some()
    }

    pub fn exists(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}
