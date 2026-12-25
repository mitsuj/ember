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

#[cfg(test)]

mod tests {
    use super::*;

    #[test]
    fn cache_initialization() {
        let cache = Cache::new();
        assert!(cache.is_empty());
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn cache_insertion_and_retrieval() {
        let mut cache = Cache::new();
        cache.set("Tony".to_string(), b"Stark".to_vec());
        assert_eq!(cache.get("Tony"), Some("Stark".as_bytes()));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn overwrite_existing_key() {
        let mut cache = Cache::new();
        cache.set("Tony".to_string(), b"Stark".to_vec());
        cache.set("Tony".to_string(), b"Iron Man".to_vec());
        assert_eq!(cache.get("Tony"), Some("Iron Man".as_bytes()));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn nonexistent_key() {
        let cache = Cache::new();
        assert_eq!(cache.get("Tony"), None);
        assert!(!cache.exists("Tony"));
    }

    #[test]
    fn empty_value() {
        let mut cache = Cache::new();
        cache.set("Bruce".to_string(), b"".to_vec());
        assert_eq!(cache.get("Bruce"), Some("".as_bytes()));
        assert!(cache.exists("Bruce"));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn non_utf_8_binary_value() {
        let mut cache = Cache::new();
        cache.set("Tony".to_string(), vec![0x00, 0xFF, 0x80, 0x42]);
        assert_eq!(cache.get("Tony"), Some([0x00, 0xFF, 0x80, 0x42].as_slice()));
    }

    #[test]
    fn multiple_entries() {
        let mut cache = Cache::new();
        cache.set("Tony".to_string(), b"Stark".to_vec());
        cache.set("Bruce".to_string(), b"Banner".to_vec());
        cache.set("Spider".to_string(), b"Man".to_vec());
        assert_eq!(cache.get("Tony"), Some("Stark".as_bytes()));
        assert_eq!(cache.get("Bruce"), Some("Banner".as_bytes()));
        assert_eq!(cache.get("Spider"), Some("Man".as_bytes()));
        assert_eq!(cache.len(), 3);
    }

    #[test]
    fn delete_existing_key() {
        let mut cache = Cache::new();
        cache.set("Bruce".to_string(), b"Banner".to_vec());
        cache.set("Captain".to_string(), b"America".to_vec());
        assert!(cache.delete("Bruce"));
        assert_eq!(cache.len(), 1);
        assert!(!cache.delete("Bruce"));
        assert_eq!(cache.get("Bruce"), None);
        assert_eq!(cache.get("Captain"), Some("America".as_bytes()));
        assert!(cache.delete("Captain"));
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn delete_nonexistent_key() {
        let mut cache = Cache::new();
        cache.set("Bruce".to_string(), b"Banner".to_vec());
        assert!(!cache.delete("Tony"));
        assert_eq!(cache.get("Bruce"), Some("Banner".as_bytes()));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn clear_nonempty_cache() {
        let mut cache = Cache::new();
        cache.set("Tony".to_string(), b"Stark".to_vec());
        cache.set("Captain".to_string(), b"America".to_vec());
        assert_eq!(cache.len(), 2);
        cache.clear();
        assert_eq!(cache.len(), 0);
        assert!(cache.is_empty());
        assert_eq!(cache.get("Tony"), None);
        assert_eq!(cache.get("Captain"), None);
    }

    #[test]
    fn clear_empty_cache() {
        let mut cache = Cache::new();
        cache.clear();
        assert!(cache.is_empty());
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn insert_after_clear() {
        let mut cache = Cache::new();
        cache.set("Tony".to_string(), b"Stark".to_vec());
        cache.clear();
        cache.set("Bruce".to_string(), b"Banner".to_vec());
        assert_eq!(cache.get("Bruce"), Some("Banner".as_bytes()));
        assert_eq!(cache.get("Tony"), None);
        assert_eq!(cache.len(), 1);
    }
}
