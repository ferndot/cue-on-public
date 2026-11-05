//! `cue-on undo`: restores the last applied write from its backup and records WriteUndone (ADR-0011).
use crate::{EventStore, SafeWriter, append_event, safe_write::sha256};
use cue_on_domain::library::Event;
use std::path::{Path, PathBuf};

/// Writes applied and not yet undone, oldest first. An undo pops the latest one.
pub fn pending_writes(events: &[Event]) -> Vec<&Event> {
    let mut stack = Vec::new();
    for e in events {
        match e {
            Event::WriteApplied { .. } => stack.push(e),
            Event::WriteUndone { .. } => {
                stack.pop();
            }
            _ => {}
        }
    }
    stack
}

/// Restores the byte-identical backup of the last write. Refuses when the file changed since
/// that write, or when the app runs (checked by `SafeWriter::write`).
pub fn undo_last_write(store: &mut dyn EventStore, writer: &SafeWriter) -> Result<PathBuf, String> {
    let events = store.load_all()?;
    let Some(Event::WriteApplied {
        target,
        app,
        backup,
        before_sha256,
        after_sha256,
    }) = pending_writes(&events).last().copied()
    else {
        return Err("nothing to undo".into());
    };
    let (Some(backup), Some(before)) = (backup, before_sha256) else {
        return Err(format!(
            "{target} was created by the write; nothing to restore"
        ));
    };
    let saved = writer.files.read(Path::new(backup))?;
    if sha256(&saved) != *before {
        return Err(format!("backup {backup} is damaged; not undone"));
    }
    let path = Path::new(target);
    if sha256(&writer.files.read(path)?) != *after_sha256 {
        return Err(format!("{target} changed since the write; not undone"));
    }
    writer.write(path, &saved, app, "undoing")?;
    append_event(
        store,
        &Event::WriteUndone {
            target: target.clone(),
        },
    )?;
    Ok(path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{MemFiles, MemStore};
    use crate::{FileStore, FixedProbe, SafeWriter, sha256};

    const BACKUP: &str = "backups/rekordbox/run/files/out.xml";

    fn applied(after: &[u8]) -> Event {
        Event::WriteApplied {
            target: "out.xml".into(),
            app: "Rekordbox".into(),
            backup: Some(BACKUP.into()),
            before_sha256: Some(sha256(b"old")),
            after_sha256: sha256(after),
        }
    }

    /// The state after an export that replaced "old" with "new".
    fn exported() -> (MemStore, MemFiles) {
        let files = MemFiles::with("out.xml", b"new");
        files.write_atomic(Path::new(BACKUP), b"old").unwrap();
        (MemStore(vec![applied(b"new")]), files)
    }

    #[test]
    fn pending_writes_pop_on_undo() {
        let events = [
            applied(b"a"),
            applied(b"b"),
            Event::WriteUndone {
                target: "out.xml".into(),
            },
        ];
        assert_eq!(pending_writes(&events), vec![&events[0]]);
    }

    #[test]
    fn restores_the_backup_bytes_and_records_the_undo() {
        let (mut store, files) = exported();
        let probe = FixedProbe(vec![]);
        let writer = SafeWriter {
            files: &files,
            probe: &probe,
            backup_root: "backups".into(),
            stamp: "undo".into(),
        };
        assert_eq!(
            undo_last_write(&mut store, &writer).unwrap(),
            PathBuf::from("out.xml")
        );
        assert_eq!(files.get("out.xml").unwrap(), b"old");
        assert_eq!(
            store.0.last(),
            Some(&Event::WriteUndone {
                target: "out.xml".into()
            })
        );
        assert!(pending_writes(&store.0).is_empty());
    }

    #[test]
    fn refuses_when_the_file_changed_since_the_write() {
        let (mut store, files) = exported();
        files.write_atomic(Path::new("out.xml"), b"edited").unwrap();
        let probe = FixedProbe(vec![]);
        let writer = SafeWriter {
            files: &files,
            probe: &probe,
            backup_root: "backups".into(),
            stamp: "undo".into(),
        };
        assert_eq!(
            undo_last_write(&mut store, &writer).unwrap_err(),
            "out.xml changed since the write; not undone"
        );
        assert_eq!(files.get("out.xml").unwrap(), b"edited");
        assert_eq!(store.0.len(), 1);
    }

    #[test]
    fn refuses_while_the_app_runs() {
        let (mut store, files) = exported();
        let probe = FixedProbe(vec!["Rekordbox".into()]);
        let writer = SafeWriter {
            files: &files,
            probe: &probe,
            backup_root: "backups".into(),
            stamp: "undo".into(),
        };
        assert_eq!(
            undo_last_write(&mut store, &writer).unwrap_err(),
            "Close Rekordbox before undoing"
        );
        assert_eq!(files.get("out.xml").unwrap(), b"new");
    }

    #[test]
    fn refuses_a_damaged_backup() {
        let (mut store, files) = exported();
        files.write_atomic(Path::new(BACKUP), b"rot").unwrap();
        let probe = FixedProbe(vec![]);
        let writer = SafeWriter {
            files: &files,
            probe: &probe,
            backup_root: "backups".into(),
            stamp: "undo".into(),
        };
        assert!(
            undo_last_write(&mut store, &writer)
                .unwrap_err()
                .contains("damaged")
        );
        assert_eq!(files.get("out.xml").unwrap(), b"new");
    }

    #[test]
    fn a_created_file_has_nothing_to_restore() {
        let mut store = MemStore(vec![Event::WriteApplied {
            target: "out.xml".into(),
            app: "Rekordbox".into(),
            backup: None,
            before_sha256: None,
            after_sha256: sha256(b"new"),
        }]);
        let files = MemFiles::with("out.xml", b"new");
        let probe = FixedProbe(vec![]);
        let writer = SafeWriter {
            files: &files,
            probe: &probe,
            backup_root: "backups".into(),
            stamp: "undo".into(),
        };
        assert_eq!(
            undo_last_write(&mut store, &writer).unwrap_err(),
            "out.xml was created by the write; nothing to restore"
        );
    }

    #[test]
    fn nothing_to_undo_on_an_empty_history() {
        let probe = FixedProbe(vec![]);
        let files = MemFiles::default();
        let writer = SafeWriter {
            files: &files,
            probe: &probe,
            backup_root: "backups".into(),
            stamp: "undo".into(),
        };
        assert_eq!(
            undo_last_write(&mut MemStore::default(), &writer).unwrap_err(),
            "nothing to undo"
        );
    }
}
