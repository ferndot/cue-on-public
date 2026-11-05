//! Driven adapter: EventStore port over SQLite (ADR-0007). Only this crate touches SQL.
//! Payloads are built and read here, so no serde derives live on domain types.
use cue_on_app::EventStore;
use cue_on_domain::grid::Grid;
use cue_on_domain::library::{Event, TrackMeta};
use cue_on_domain::marker::{Marker, MarkerKind, Position, RawNative};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::path::Path;

const SCHEMA_VERSION: i64 = 1;

pub struct SqliteStore {
    conn: Connection,
}

fn err<E: ToString>(e: E) -> String {
    e.to_string()
}

impl SqliteStore {
    pub fn open(path: &Path) -> Result<Self, String> {
        Self::init(Connection::open(path).map_err(err)?)
    }

    pub fn in_memory() -> Result<Self, String> {
        Self::init(Connection::open_in_memory().map_err(err)?)
    }

    fn init(conn: Connection) -> Result<Self, String> {
        conn.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA journal_size_limit=67108864;",
        )
        .map_err(err)?;
        let found: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .map_err(err)?;
        if found > SCHEMA_VERSION {
            return Err(format!(
                "database schema {found} is newer than this app supports ({SCHEMA_VERSION})"
            ));
        }
        conn.execute_batch(&format!(
            "CREATE TABLE IF NOT EXISTS events(
               global_seq INTEGER PRIMARY KEY, stream_id TEXT NOT NULL, version INTEGER NOT NULL,
               type TEXT NOT NULL, schema_ver INTEGER NOT NULL, payload TEXT NOT NULL,
               meta TEXT NOT NULL, recorded_at INTEGER NOT NULL, UNIQUE(stream_id, version));
             PRAGMA user_version = {SCHEMA_VERSION};"
        ))
        .map_err(err)?;
        Ok(Self { conn })
    }
}

fn pos_json(p: &Position) -> Value {
    let raw = p
        .raw_native
        .as_ref()
        .map(|r| json!({"value": r.value, "unit": r.unit, "sample_rate": r.sample_rate}));
    json!({"micros": p.micros, "raw_native": raw})
}

fn pos_from(p: &Value) -> Result<Position, String> {
    let raw_native = match &p["raw_native"] {
        Value::Null => None,
        r => Some(RawNative {
            value: r["value"].as_str().ok_or("missing raw value")?.to_string(),
            unit: r["unit"].as_str().ok_or("missing raw unit")?.to_string(),
            sample_rate: r["sample_rate"].as_u64().map(|v| v as u32),
        }),
    };
    Ok(Position {
        micros: p["micros"].as_i64().ok_or("missing micros")?,
        raw_native,
    })
}

fn marker_json(m: &Marker) -> Value {
    json!({
        "kind": m.kind.as_str(), "start": pos_json(&m.start), "end": m.end.as_ref().map(pos_json),
        "slot": m.slot, "color": m.color.map(|(r, g, b)| [r, g, b]), "label": m.label,
        "vendor": m.vendor,
    })
}

fn marker_from(m: &Value) -> Result<Marker, String> {
    let c = |i: usize| m["color"][i].as_u64().map(|v| v as u8);
    Ok(Marker {
        kind: m["kind"]
            .as_str()
            .and_then(MarkerKind::parse)
            .ok_or("bad marker kind")?,
        start: pos_from(&m["start"])?,
        end: match &m["end"] {
            Value::Null => None,
            e => Some(pos_from(e)?),
        },
        slot: m["slot"].as_u64().map(|v| v as u8),
        color: c(0).zip(c(1)).zip(c(2)).map(|((r, g), b)| (r, g, b)),
        label: m["label"].as_str().unwrap_or_default().to_string(),
        vendor: m["vendor"].as_str().unwrap_or_default().to_string(),
    })
}

/// (type, schema_ver, payload)
fn encode(e: &Event) -> (&'static str, i64, Value) {
    match e {
        Event::TrackDiscovered { path, meta } => (
            "TrackDiscovered",
            1,
            json!({"path": path, "title": meta.title, "artist": meta.artist, "duration_ms": meta.duration_ms}),
        ),
        Event::MarkersImported { path, markers } => (
            "MarkersImported",
            1,
            json!({"path": path, "markers": markers.iter().map(marker_json).collect::<Vec<_>>()}),
        ),
        Event::GridImported { path, grid } => (
            "GridImported",
            1,
            json!({"path": path, "first_downbeat_micros": grid.first_downbeat_micros, "bpm": grid.bpm, "beats_per_bar": grid.beats_per_bar}),
        ),
        Event::GridAnalyzed {
            path,
            grid,
            analyzer,
        } => (
            "GridAnalyzed",
            1,
            json!({"path": path, "analyzer": analyzer, "first_downbeat_micros": grid.first_downbeat_micros, "bpm": grid.bpm, "beats_per_bar": grid.beats_per_bar}),
        ),
        Event::KeyAnalyzed {
            path,
            key,
            analyzer,
        } => (
            "KeyAnalyzed",
            1,
            json!({"path": path, "analyzer": analyzer, "key": key}),
        ),
        Event::GenreAnalyzed {
            path,
            genre,
            confidence,
            analyzer,
        } => (
            "GenreAnalyzed",
            1,
            json!({"path": path, "analyzer": analyzer, "genre": genre, "confidence": confidence}),
        ),
        Event::EnergyAnalyzed {
            path,
            energy,
            analyzer,
        } => (
            "EnergyAnalyzed",
            1,
            json!({"path": path, "analyzer": analyzer, "energy": energy}),
        ),
        Event::WaveformAnalyzed {
            path,
            peaks,
            analyzer,
        } => (
            "WaveformAnalyzed",
            1,
            json!({"path": path, "analyzer": analyzer, "peaks": peaks}),
        ),
        Event::StrategyApplied {
            path,
            strategy,
            version,
            markers,
        } => (
            "StrategyApplied",
            1,
            json!({"path": path, "strategy": strategy, "version": version, "markers": markers.iter().map(marker_json).collect::<Vec<_>>()}),
        ),
        Event::WriteApplied {
            target,
            app,
            backup,
            before_sha256,
            after_sha256,
        } => (
            "WriteApplied",
            1,
            json!({"target": target, "app": app, "backup": backup, "before_sha256": before_sha256, "after_sha256": after_sha256}),
        ),
        Event::WriteUndone { target } => ("WriteUndone", 1, json!({"target": target})),
        Event::TrackHidden { path } => ("TrackHidden", 1, json!({"path": path})),
        Event::TrackUnhidden { path } => ("TrackUnhidden", 1, json!({"path": path})),
        Event::TrackDeleted { path } => ("TrackDeleted", 1, json!({"path": path})),
        Event::PlaylistCreated { name } => ("PlaylistCreated", 1, json!({"name": name})),
        Event::PlaylistDeleted { name } => ("PlaylistDeleted", 1, json!({"name": name})),
        Event::PlaylistTrackRemoved { name, path } => (
            "PlaylistTrackRemoved",
            1,
            json!({"name": name, "path": path}),
        ),
        Event::PlaylistTracksAdded { name, paths } => (
            "PlaylistTracksAdded",
            1,
            json!({"name": name, "paths": paths}),
        ),
    }
}

fn text(p: &Value, key: &str) -> Result<String, String> {
    Ok(p[key].as_str().ok_or(format!("missing {key}"))?.to_string())
}

fn opt_text(p: &Value, key: &str) -> Option<String> {
    p[key].as_str().map(str::to_string)
}

fn decode(ty: &str, ver: i64, p: &Value) -> Result<Event, String> {
    match (ty, ver) {
        ("MarkersImported", 1) => Ok(Event::MarkersImported {
            path: p["path"].as_str().ok_or("missing path")?.to_string(),
            markers: p["markers"]
                .as_array()
                .ok_or("missing markers")?
                .iter()
                .map(marker_from)
                .collect::<Result<_, _>>()?,
        }),
        ("GridAnalyzed", 1) => Ok(Event::GridAnalyzed {
            path: p["path"].as_str().ok_or("missing path")?.to_string(),
            analyzer: p["analyzer"]
                .as_str()
                .ok_or("missing analyzer")?
                .to_string(),
            grid: Grid {
                first_downbeat_micros: p["first_downbeat_micros"]
                    .as_i64()
                    .ok_or("missing first_downbeat_micros")?,
                bpm: p["bpm"].as_f64().ok_or("missing bpm")?,
                beats_per_bar: u32::try_from(
                    p["beats_per_bar"].as_u64().ok_or("missing beats_per_bar")?,
                )
                .map_err(err)?,
            },
        }),
        ("KeyAnalyzed", 1) => Ok(Event::KeyAnalyzed {
            path: text(p, "path")?,
            key: text(p, "key")?,
            analyzer: text(p, "analyzer")?,
        }),
        ("GenreAnalyzed", 1) => Ok(Event::GenreAnalyzed {
            path: text(p, "path")?,
            genre: text(p, "genre")?,
            confidence: p["confidence"].as_f64().ok_or("missing confidence")? as f32,
            analyzer: text(p, "analyzer")?,
        }),
        ("EnergyAnalyzed", 1) => Ok(Event::EnergyAnalyzed {
            path: text(p, "path")?,
            energy: u8::try_from(p["energy"].as_u64().ok_or("missing energy")?).map_err(err)?,
            analyzer: text(p, "analyzer")?,
        }),
        ("WaveformAnalyzed", 1) => Ok(Event::WaveformAnalyzed {
            path: text(p, "path")?,
            peaks: p["peaks"]
                .as_array()
                .ok_or("missing peaks")?
                .iter()
                .map(|v| i8::try_from(v.as_i64().ok_or("bad peak")?).map_err(err))
                .collect::<Result<_, _>>()?,
            analyzer: text(p, "analyzer")?,
        }),
        ("GridImported", 1) => Ok(Event::GridImported {
            path: p["path"].as_str().ok_or("missing path")?.to_string(),
            grid: Grid {
                first_downbeat_micros: p["first_downbeat_micros"]
                    .as_i64()
                    .ok_or("missing first_downbeat_micros")?,
                bpm: p["bpm"].as_f64().ok_or("missing bpm")?,
                beats_per_bar: u32::try_from(
                    p["beats_per_bar"].as_u64().ok_or("missing beats_per_bar")?,
                )
                .map_err(err)?,
            },
        }),
        ("StrategyApplied", 1) => Ok(Event::StrategyApplied {
            path: p["path"].as_str().ok_or("missing path")?.to_string(),
            strategy: p["strategy"]
                .as_str()
                .ok_or("missing strategy")?
                .to_string(),
            version: u32::try_from(p["version"].as_u64().ok_or("missing version")?).map_err(err)?,
            markers: p["markers"]
                .as_array()
                .ok_or("missing markers")?
                .iter()
                .map(marker_from)
                .collect::<Result<_, _>>()?,
        }),
        ("TrackDiscovered", 1) => Ok(Event::TrackDiscovered {
            path: p["path"].as_str().ok_or("missing path")?.to_string(),
            meta: TrackMeta {
                title: p["title"].as_str().map(str::to_string),
                artist: p["artist"].as_str().map(str::to_string),
                duration_ms: p["duration_ms"].as_u64().ok_or("missing duration_ms")?,
            },
        }),
        ("WriteApplied", 1) => Ok(Event::WriteApplied {
            target: text(p, "target")?,
            app: text(p, "app")?,
            backup: opt_text(p, "backup"),
            before_sha256: opt_text(p, "before_sha256"),
            after_sha256: text(p, "after_sha256")?,
        }),
        ("WriteUndone", 1) => Ok(Event::WriteUndone {
            target: text(p, "target")?,
        }),
        ("TrackHidden", 1) => Ok(Event::TrackHidden {
            path: text(p, "path")?,
        }),
        ("TrackUnhidden", 1) => Ok(Event::TrackUnhidden {
            path: text(p, "path")?,
        }),
        ("TrackDeleted", 1) => Ok(Event::TrackDeleted {
            path: text(p, "path")?,
        }),
        ("PlaylistCreated", 1) => Ok(Event::PlaylistCreated {
            name: text(p, "name")?,
        }),
        ("PlaylistDeleted", 1) => Ok(Event::PlaylistDeleted {
            name: text(p, "name")?,
        }),
        ("PlaylistTrackRemoved", 1) => Ok(Event::PlaylistTrackRemoved {
            name: text(p, "name")?,
            path: text(p, "path")?,
        }),
        ("PlaylistTracksAdded", 1) => Ok(Event::PlaylistTracksAdded {
            name: text(p, "name")?,
            paths: p["paths"]
                .as_array()
                .ok_or("missing paths")?
                .iter()
                .map(|v| v.as_str().map(str::to_string).ok_or("bad path".to_string()))
                .collect::<Result<_, _>>()?,
        }),
        _ => Err(format!("no decoder for {ty} v{ver}")),
    }
}

impl EventStore for SqliteStore {
    fn stream_len(&self, stream_id: &str) -> Result<u64, String> {
        self.conn
            .query_row("SELECT COUNT(*) FROM events WHERE stream_id = ?1", [stream_id], |r| {
                r.get::<_, i64>(0)
            })
            .map(|n| n as u64)
            .map_err(err)
    }
    fn append(
        &mut self,
        stream_id: &str,
        expected_version: u64,
        events: &[Event],
    ) -> Result<(), String> {
        let tx = self.conn.transaction().map_err(err)?;
        for (i, e) in events.iter().enumerate() {
            let (ty, ver, payload) = encode(e);
            tx.execute(
                "INSERT INTO events(stream_id,version,type,schema_ver,payload,meta,recorded_at)
                 VALUES(?,?,?,?,?,'{}',unixepoch())",
                params![
                    stream_id,
                    expected_version as i64 + i as i64,
                    ty,
                    ver,
                    payload.to_string()
                ],
            )
            .map_err(err)?;
        }
        tx.commit().map_err(err)
    }

    fn load_all(&self) -> Result<Vec<Event>, String> {
        let mut q = self
            .conn
            .prepare("SELECT type, schema_ver, payload FROM events ORDER BY global_seq")
            .map_err(err)?;
        let rows = q
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })
            .map_err(err)?;
        rows.map(|r| {
            let (ty, ver, payload) = r.map_err(err)?;
            decode(&ty, ver, &serde_json::from_str(&payload).map_err(err)?)
        })
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(path: &str) -> Event {
        Event::TrackDiscovered {
            path: path.into(),
            meta: TrackMeta {
                title: Some("T".into()),
                artist: None,
                duration_ms: 5,
            },
        }
    }

    #[test]
    fn round_trips_and_rejects_version_conflict() {
        let mut s = SqliteStore::in_memory().unwrap();
        s.append("a", 0, &[found("a")]).unwrap();
        assert_eq!(s.load_all().unwrap(), vec![found("a")]);
        assert!(s.append("a", 0, &[found("a")]).is_err());
    }

    #[test]
    fn track_visibility_events_round_trip() {
        let es: Vec<Event> = ["TrackHidden", "TrackUnhidden", "TrackDeleted"]
            .iter()
            .map(|t| match *t {
                "TrackHidden" => Event::TrackHidden { path: "a".into() },
                "TrackUnhidden" => Event::TrackUnhidden { path: "a".into() },
                _ => Event::TrackDeleted { path: "a".into() },
            })
            .collect();
        let mut s = SqliteStore::in_memory().unwrap();
        s.append("a", 0, &es).unwrap();
        assert_eq!(s.load_all().unwrap(), es);
    }

    #[test]
    fn feature_events_round_trip() {
        let a = || "cue-on-dsp 1".to_string();
        let es = vec![
            Event::KeyAnalyzed {
                path: "a".into(),
                key: "8A".into(),
                analyzer: a(),
            },
            Event::GenreAnalyzed {
                path: "a".into(),
                genre: "House".into(),
                confidence: 0.5,
                analyzer: a(),
            },
            Event::EnergyAnalyzed {
                path: "a".into(),
                energy: 7,
                analyzer: a(),
            },
            Event::WaveformAnalyzed {
                path: "a".into(),
                peaks: vec![-127, 127, 0, -3],
                analyzer: a(),
            },
        ];
        let mut s = SqliteStore::in_memory().unwrap();
        s.append("a", 0, &es).unwrap();
        assert_eq!(s.load_all().unwrap(), es);
    }

    #[test]
    fn markers_round_trip() {
        let pos = |micros| Position {
            micros,
            raw_native: Some(RawNative {
                value: "1.5".into(),
                unit: "s".into(),
                sample_rate: None,
            }),
        };
        let e = Event::MarkersImported {
            path: "a".into(),
            markers: vec![Marker {
                kind: MarkerKind::Loop,
                start: pos(1_500_000),
                end: Some(pos(-2)),
                slot: Some(3),
                color: Some((1, 2, 3)),
                label: "x".into(),
                vendor: "rekordbox-xml".into(),
            }],
        };
        let mut s = SqliteStore::in_memory().unwrap();
        s.append("a", 0, std::slice::from_ref(&e)).unwrap();
        assert_eq!(s.load_all().unwrap(), vec![e]);
    }
}
