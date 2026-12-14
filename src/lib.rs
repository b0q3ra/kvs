#![deny(missing_docs)]

//! A simple key/value store.

use std::{collections::HashMap, path::Path};

/// Wraps the standard `Result` with `std::io::Error`.
///
/// # Examples
///
/// ```
/// use kvs::Result;
///
/// let res: Result<&str> = Ok("hello");
///
/// assert!(res.is_ok());
/// assert_eq!(res.unwrap(), "hello");
/// ```
pub type Result<T> = std::result::Result<T, std::io::Error>;



/// Stores key/value pairs in memory.
///
/// # Examples
///
/// ```
/// # use kvs::KvStore;
/// let mut store = KvStore::new();
/// store.set("key".to_string(), "value".to_string());
/// assert_eq!(store.get("key".to_string()), Some("value".to_string()));
/// ```
///
/// The store can also be created with [`Default`]:
///
/// ```
/// # use kvs::KvStore;
/// let store = KvStore::default();
/// assert_eq!(store.get("missing".to_string()), None);
/// ```
#[derive(Default)]
pub struct KvStore {
    map: HashMap<String, String>,
}





impl KvStore {
    /// Creates a new, empty `KvStore`.
    pub fn new() -> Self {
        KvStore {
            map: HashMap::new(),
        }
    }

    /// Sets the value of a string key to a string.
    ///
    /// If the key already exists, its value is replaced.
    ///
    /// # Examples
    ///
    /// ```
    /// # use kvs::KvStore;
    /// let mut store = KvStore::new();
    /// store.set("key1".to_string(), "value1".to_string());
    /// store.set("key1".to_string(), "value2".to_string());
    /// assert_eq!(store.get("key1".to_string()), Some("value2".to_string()));
    /// ```
    pub fn set(&mut self, key: String, value: String) -> Result<()> {
        self.map.insert(key, value);
        return Ok(());
    }

    /// Gets the string value of a string key, or `None` if the key does not exist.
    ///
    /// # Examples
    ///
    /// ```
    /// # use kvs::KvStore;
    /// let mut store = KvStore::new();
    /// store.set("key".to_string(), "value".to_string());
    /// assert_eq!(store.get("key".to_string()), Some("value".to_string()));
    /// assert_eq!(store.get("other".to_string()), None);
    /// ```
    pub fn get(&self, key: String) -> Result<Option<String>> {
        return Ok(self.map.get(&key).cloned());
    }

    /// Removes a given key.
    ///
    /// If the key does not exist, this is a no-op.
    ///
    /// # Examples
    ///
    /// ```
    /// # use kvs::KvStore;
    /// let mut store = KvStore::new();
    /// store.set("key".to_string(), "value".to_string());
    /// store.remove("key".to_string());
    /// assert_eq!(store.get("key".to_string()), None);
    /// ```
    pub fn remove(&mut self, key: String) -> Result<()> {
        self.map.remove(&key);
        return Ok(());
    }

    /// Open file.
    ///
    /// If the file does not exist, return None
    ///
    /// # Examples
    ///
    /// ```
    /// ```
    pub fn open(path: &Path) -> Result<KvStore> {
        return Ok(KvStore::new())
    }
}



