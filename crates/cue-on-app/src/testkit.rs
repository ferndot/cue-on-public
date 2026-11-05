//! In-memory ports for unit tests.
use crate::{EventStore, FileStore};
use cue_on_domain::library::Event;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct MemStore(pub Vec<Event>);

impl EventStore for MemStore {
    fn append(&mut self, _: &str, _: u64, events: &[Event]) -> Result<(), String> {
        self.0.extend_from_slice(events);
        Ok(())
    }
    fn load_all(&self) -> Result<Vec<Event>, String> {
        Ok(self.0.clone())
    }
}

#[derive(Default)]
pub struct MemFiles(pub RefCell<BTreeMap<PathBuf, Vec<u8>>>);

impl MemFiles {
    pub fn with(path: &str, bytes: &[u8]) -> Self {
        let files = Self::default();
        files.0.borrow_mut().insert(path.into(), bytes.to_vec());
        files
    }

    pub fn get(&self, path: &str) -> Option<Vec<u8>> {
        self.0.borrow().get(Path::new(path)).cloned()
    }
}

impl FileStore for MemFiles {
    fn exists(&self, path: &Path) -> bool {
        self.0.borrow().contains_key(path)
    }
    fn read(&self, path: &Path) -> Result<Vec<u8>, String> {
        self.get(&path.to_string_lossy())
            .ok_or_else(|| format!("{}: not found", path.display()))
    }
    fn write_atomic(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        self.0.borrow_mut().insert(path.into(), bytes.to_vec());
        Ok(())
    }
}

/// Records what was trashed; `present` files exist until trashed.
#[derive(Default)]
pub struct MemTrash {
    pub present: RefCell<Vec<PathBuf>>,
    pub trashed: RefCell<Vec<PathBuf>>,
}

impl crate::Trash for MemTrash {
    fn exists(&self, path: &Path) -> bool {
        self.present.borrow().iter().any(|p| p == path)
    }
    fn trash(&self, path: &Path) -> Result<(), String> {
        self.present.borrow_mut().retain(|p| p != path);
        self.trashed.borrow_mut().push(path.into());
        Ok(())
    }
}
