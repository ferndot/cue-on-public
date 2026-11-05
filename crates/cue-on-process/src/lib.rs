//! Driven adapter: RunningAppProbe over sysinfo (ADR-0011). Process names are adapter data.
use cue_on_app::RunningAppProbe;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

/// App -> lowercase executable names (Windows and macOS spellings). UNVERIFIED against real installs.
const APPS: &[(&str, &[&str])] = &[
    (
        "Rekordbox",
        &[
            "rekordbox.exe",
            "rekordbox",
            "rekordboxagent.exe",
            "rekordboxagent",
        ],
    ),
    ("Serato DJ Pro", &["serato dj pro.exe", "serato dj pro"]),
    (
        "Traktor",
        &["traktor.exe", "traktor pro 3", "traktor pro 4", "traktor"],
    ),
    ("Engine DJ", &["engine dj.exe", "engine dj"]),
];

pub struct SysinfoProbe;

impl RunningAppProbe for SysinfoProbe {
    fn running(&self) -> Result<Vec<String>, String> {
        let mut sys = System::new();
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing(),
        );
        let names: Vec<String> = sys
            .processes()
            .values()
            .map(|p| p.name().to_string_lossy().to_lowercase())
            .collect();
        if names.is_empty() {
            return Err("process list is empty; cannot tell whether a DJ app runs".into());
        }
        Ok(APPS
            .iter()
            .filter(|(_, exes)| exes.iter().any(|e| names.iter().any(|n| n == e)))
            .map(|(app, _)| app.to_string())
            .collect())
    }
}
