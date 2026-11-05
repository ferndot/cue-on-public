//! Driven adapter: FileStore over std::fs. Replacement is temp file plus rename (no unsafe ReplaceFileW).
use cue_on_app::FileStore;
use std::fs;
use std::path::Path;

pub struct StdFs;

impl FileStore for StdFs {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, String> {
        fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn write_atomic(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        let dir = path.parent().filter(|p| !p.as_os_str().is_empty());
        if let Some(dir) = dir {
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let name = path.file_name().ok_or("path has no file name")?;
        let temp = path.with_file_name(format!("{}.cueon-tmp", name.to_string_lossy()));
        let staged = || -> std::io::Result<()> {
            use std::io::Write;
            let mut f = fs::File::create(&temp)?;
            f.write_all(bytes)?;
            f.sync_all()?;
            fs::rename(&temp, path)
        };
        staged()
            .inspect_err(|_| {
                let _ = fs::remove_file(&temp);
            })
            .map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// Driven adapter: Trash over the `trash` crate (Recycle Bin, macOS Trash, freedesktop trash).
pub struct SystemTrash;

impl cue_on_app::Trash for SystemTrash {
    fn exists(&self, path: &Path) -> bool {
        path.is_file()
    }

    // Only files: a folder path never reaches the trash.
    fn trash(&self, path: &Path) -> Result<(), String> {
        trash::delete(path).map_err(|e| format!("{}: {e}", path.display()))
    }
}
