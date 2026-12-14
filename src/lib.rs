mod error;

use std::{collections::HashMap, path::Path};

pub use error::{KVSError, Result};

#[derive(Default)]
pub struct KvStore {
    map: HashMap<String, String>,
}

impl KvStore {
    pub fn new() -> Self {
        KvStore {
            map: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: String, value: String) -> Result<()> {
        self.map.insert(key, value);
        Ok(())
    }

    pub fn get(&self, key: String) -> Result<Option<String>> {
        Ok(self.map.get(&key).cloned())
    }

    pub fn remove(&mut self, key: String) -> Result<()> {
        self.map.remove(&key).ok_or(KVSError::KeyNotFound)?;
        Ok(())
    }

    pub fn open(_path: &Path) -> Result<KvStore> {
        Ok(KvStore::new())
    }
}
