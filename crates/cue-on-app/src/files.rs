//! Port: file access for writes that must be backed up (ADR-0012). Adapters live in cue-on-fs.
use std::path::Path;

pub trait FileStore {
    fn exists(&self, path: &Path) -> bool;
    fn read(&self, path: &Path) -> Result<Vec<u8>, String>;
    /// Creates or replaces `path` (with its parent folders) so readers see old or new bytes, never a mix.
    fn write_atomic(&self, path: &Path, bytes: &[u8]) -> Result<(), String>;
}

/// Port: moves a file to the system trash (Recycle Bin, Trash) so the user can restore it.
pub trait Trash {
    fn exists(&self, path: &Path) -> bool;
    fn trash(&self, path: &Path) -> Result<(), String>;
}
