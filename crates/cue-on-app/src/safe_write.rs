//! The one path for writes to DJ app files: running-app guard, backup, atomic replace, verify.
use crate::{FileStore, RunningAppProbe};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// What a write left behind, recorded in its event so the write can be undone.
#[derive(Debug, PartialEq)]
pub struct WriteRecord {
    pub backup: Option<PathBuf>,
    pub before_sha256: Option<String>,
    pub after_sha256: String,
}

pub struct SafeWriter<'a> {
    pub files: &'a dyn FileStore,
    pub probe: &'a dyn RunningAppProbe,
    /// `<cue-on data>/backups`; a run's backup lives in `<root>/<app>/<stamp>/`.
    pub backup_root: PathBuf,
    /// Names this run's backup folder; unique per run.
    pub stamp: String,
}

impl SafeWriter<'_> {
    /// Refuses when `target` exists and `app` runs; `verb` completes "Close <app> before <verb>".
    /// A new target is written without the guard (ADR-0011). Otherwise backs up the old file,
    /// replaces it atomically and reads the result back.
    pub fn write(
        &self,
        target: &Path,
        bytes: &[u8],
        app: &str,
        verb: &str,
    ) -> Result<WriteRecord, String> {
        let before = if self.files.exists(target) {
            Some(self.files.read(target)?)
        } else {
            None
        };
        if before.is_some() && self.probe.running()?.iter().any(|a| a == app) {
            return Err(format!("Close {app} before {verb}"));
        }
        let (backup, before_sha256) = match &before {
            Some(old) => (Some(self.backup(target, old, app)?), Some(sha256(old))),
            None => (None, None),
        };
        self.files.write_atomic(target, bytes)?;
        if self.files.read(target)? != bytes {
            return Err(format!("{}: write verification failed", target.display()));
        }
        Ok(WriteRecord {
            backup,
            before_sha256,
            after_sha256: sha256(bytes),
        })
    }

    /// Copies `old` into the run folder, verifies the copy, and writes the manifest last so an
    /// unfinished backup has no manifest.
    fn backup(&self, target: &Path, old: &[u8], app: &str) -> Result<PathBuf, String> {
        let name = target.file_name().ok_or("target has no file name")?;
        let dir = self.backup_root.join(app.to_lowercase()).join(&self.stamp);
        let file = dir.join("files").join(name);
        self.files.write_atomic(&file, old)?;
        if self.files.read(&file)? != old {
            return Err(format!("{}: backup verification failed", file.display()));
        }
        let manifest = json!({
            "app": app,
            "source": target.to_string_lossy(),
            "files": [{"name": name.to_string_lossy(), "bytes": old.len(), "sha256": sha256(old)}],
        });
        self.files
            .write_atomic(&dir.join("manifest.json"), manifest.to_string().as_bytes())?;
        Ok(file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FixedProbe;
    use crate::testkit::MemFiles;

    fn writer<'a>(files: &'a MemFiles, probe: &'a FixedProbe) -> SafeWriter<'a> {
        SafeWriter {
            files,
            probe,
            backup_root: "backups".into(),
            stamp: "run".into(),
        }
    }

    #[test]
    fn refuses_an_existing_target_while_its_app_runs() {
        let files = MemFiles::with("out.xml", b"old");
        let probe = FixedProbe(vec!["Rekordbox".into()]);
        let err = writer(&files, &probe)
            .write(Path::new("out.xml"), b"new", "Rekordbox", "exporting")
            .unwrap_err();
        assert_eq!(err, "Close Rekordbox before exporting");
        assert_eq!(files.get("out.xml").unwrap(), b"old");
        assert!(files.get("backups/rekordbox/run/files/out.xml").is_none());
    }

    #[test]
    fn a_new_target_skips_the_guard() {
        let files = MemFiles::default();
        let probe = FixedProbe(vec!["Rekordbox".into()]);
        let rec = writer(&files, &probe)
            .write(Path::new("out.xml"), b"new", "Rekordbox", "exporting")
            .unwrap();
        assert_eq!(rec.backup, None);
        assert_eq!(rec.before_sha256, None);
        assert_eq!(files.get("out.xml").unwrap(), b"new");
    }

    #[test]
    fn a_probe_failure_refuses_an_existing_target() {
        struct Broken;
        impl RunningAppProbe for Broken {
            fn running(&self) -> Result<Vec<String>, String> {
                Err("no process list".into())
            }
        }
        let files = MemFiles::with("out.xml", b"old");
        let err = SafeWriter {
            files: &files,
            probe: &Broken,
            backup_root: "backups".into(),
            stamp: "run".into(),
        }
        .write(Path::new("out.xml"), b"new", "Rekordbox", "exporting")
        .unwrap_err();
        assert_eq!(err, "no process list");
        assert_eq!(files.get("out.xml").unwrap(), b"old");
    }

    #[test]
    fn backs_up_the_old_bytes_with_a_manifest_and_replaces_the_target() {
        let files = MemFiles::with("out.xml", b"old");
        let probe = FixedProbe(vec![]);
        let rec = writer(&files, &probe)
            .write(Path::new("out.xml"), b"new", "Rekordbox", "exporting")
            .unwrap();
        let backup = "backups/rekordbox/run/files/out.xml";
        assert_eq!(rec.backup, Some(PathBuf::from(backup)));
        assert_eq!(rec.before_sha256, Some(sha256(b"old")));
        assert_eq!(rec.after_sha256, sha256(b"new"));
        assert_eq!(files.get(backup).unwrap(), b"old");
        let manifest =
            String::from_utf8(files.get("backups/rekordbox/run/manifest.json").unwrap()).unwrap();
        assert!(manifest.contains(&sha256(b"old")), "{manifest}");
        assert_eq!(files.get("out.xml").unwrap(), b"new");
    }
}
