//! Driven adapter: MarkerSource and MarkerSink over Rekordbox XML, with quick-xml (ADR-0003).
mod export;
mod time;

use cue_on_app::{MarkerSource, SourcePlaylist, SourceTrack};
use cue_on_domain::grid::Grid;
use cue_on_domain::library::TrackMeta;
use cue_on_domain::marker::{Marker, MarkerKind, Position, RawNative};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use std::collections::HashMap;
use std::path::Path;

const VENDOR: &str = "rekordbox-xml";

pub struct RekordboxXml;

impl MarkerSource for RekordboxXml {
    fn read(&self, file: &Path) -> Result<Vec<SourceTrack>, String> {
        let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        let xml = String::from_utf8(bytes).map_err(|e| {
            let line = line_at(&e.as_bytes()[..e.utf8_error().valid_up_to()]);
            format!("line {line}: not valid UTF-8")
        })?;
        parse(&xml)
    }

    fn read_playlists(&self, file: &Path) -> Result<Vec<SourcePlaylist>, String> {
        let xml = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
        parse_all(&xml).map(|p| p.1)
    }
}

fn line_at(prefix: &[u8]) -> usize {
    prefix.iter().filter(|b| **b == b'\n').count() + 1
}

fn attr(e: &BytesStart, name: &str) -> Result<Option<String>, String> {
    for a in e.attributes() {
        let a = a.map_err(|e| e.to_string())?;
        if a.key.as_ref() == name.as_bytes() {
            return Ok(Some(
                a.unescape_value().map_err(|e| e.to_string())?.into_owned(),
            ));
        }
    }
    Ok(None)
}

/// Rekordbox `file://localhost/C:/x%20y.mp3` to `C:/x y.mp3`.
fn location_to_path(loc: &str) -> String {
    let rest = loc
        .strip_prefix("file://localhost")
        .or_else(|| loc.strip_prefix("file://"))
        .unwrap_or(loc);
    let b = rest.as_bytes();
    // Windows drive paths come as "/C:/..."; drop the leading slash.
    let rest = if b.len() > 2 && b[0] == b'/' && b[2] == b':' {
        &rest[1..]
    } else {
        rest
    };
    let b = rest.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = b
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok());
        match (b[i], hex.and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(v)) => {
                out.push(v);
                i += 3;
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn position(e: &BytesStart, name: &str) -> Result<Option<Position>, String> {
    let Some(raw) = attr(e, name)? else {
        return Ok(None);
    };
    let micros = time::parse_secs(&raw).ok_or(format!("bad {name} value {raw:?}"))?;
    let raw_native = Some(RawNative {
        value: raw,
        unit: "s".into(),
        sample_rate: None,
    });
    Ok(Some(Position { micros, raw_native }))
}

// shortcut: Inizio is taken as the first downbeat even when Battito is not 1, and Metro
// numerator as beats per bar (4 when absent); verify against real exports before relying on it.
fn tempo(e: &BytesStart) -> Result<Option<Grid>, String> {
    let (Some(first), Some(bpm)) = (position(e, "Inizio")?, attr(e, "Bpm")?) else {
        return Ok(None);
    };
    let bpm: f64 = bpm
        .trim()
        .parse()
        .map_err(|_| format!("bad Bpm value {bpm:?}"))?;
    if !(bpm.is_finite() && bpm > 0.0) {
        return Ok(None);
    }
    let beats_per_bar = attr(e, "Metro")?
        .and_then(|m| m.split('/').next()?.trim().parse().ok())
        .filter(|b| *b > 0)
        .unwrap_or(4);
    Ok(Some(Grid {
        first_downbeat_micros: first.micros,
        bpm,
        beats_per_bar,
    }))
}

/// `Ok(None)` for kinds the MVP does not import (ADR-0008).
fn mark(e: &BytesStart) -> Result<Option<Marker>, String> {
    let ty: i64 = attr(e, "Type")?
        .ok_or("POSITION_MARK without Type")?
        .trim()
        .parse()
        .map_err(|_| "bad Type")?;
    let num: i64 = match attr(e, "Num")? {
        Some(n) => n.trim().parse().map_err(|_| "bad Num")?,
        None => -1,
    };
    let kind = match (ty, num < 0) {
        (0, true) => MarkerKind::MemoryCue,
        (0, false) => MarkerKind::HotCue,
        (4, _) => MarkerKind::Loop,
        _ => return Ok(None),
    };
    let start = position(e, "Start")?.ok_or("POSITION_MARK without Start")?;
    let end = position(e, "End")?;
    if kind == MarkerKind::Loop && end.is_none() {
        return Err("loop POSITION_MARK without End".into());
    }
    let slot = match num {
        n if n < 0 => None,
        n => Some(u8::try_from(n).map_err(|_| "Num out of range")?),
    };
    let comp = |n: &str| -> Result<Option<u8>, String> {
        Ok(attr(e, n)?.and_then(|v| v.trim().parse().ok()))
    };
    let color = match (comp("Red")?, comp("Green")?, comp("Blue")?) {
        (Some(r), Some(g), Some(b)) => Some((r, g, b)),
        _ => None,
    };
    let marker = Marker {
        kind,
        start,
        end,
        slot,
        color,
        label: attr(e, "Name")?.unwrap_or_default(),
        vendor: VENDOR.into(),
    };
    export::check_loop(&marker)?;
    Ok(Some(marker))
}

// shortcut: a TRACK without Location is keyed `rekordbox-xml:<TrackID>` (real exports always
// have Location); one with neither is dropped silently. Report once track identity is richer.
fn track(e: &BytesStart) -> Result<Option<SourceTrack>, String> {
    let loc = match (attr(e, "Location")?, attr(e, "TrackID")?) {
        (Some(l), _) => location_to_path(&l),
        (None, Some(id)) => format!("{VENDOR}:{id}"),
        (None, None) => return Ok(None),
    };
    let secs: u64 = attr(e, "TotalTime")?
        .and_then(|t| t.trim().parse().ok())
        .unwrap_or(0);
    Ok(Some(SourceTrack {
        path: loc,
        meta: TrackMeta {
            title: attr(e, "Name")?,
            artist: attr(e, "Artist")?,
            duration_ms: secs.saturating_mul(1000),
        },
        grid: None,
        markers: vec![],
        unsupported_markers: 0,
    }))
}

/// Parses a Rekordbox XML export. Errors start with `line N:` for the first problem.
pub fn parse(xml: &str) -> Result<Vec<SourceTrack>, String> {
    parse_all(xml).map(|p| p.0)
}

/// Tracks and playlists. A playlist entry whose TrackID is not in the collection is listed in `missing`.
fn parse_all(xml: &str) -> Result<(Vec<SourceTrack>, Vec<SourcePlaylist>), String> {
    let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml);
    let mut reader = Reader::from_str(xml);
    let mut playlists: Vec<SourcePlaylist> = vec![];
    let mut ids: HashMap<String, String> = HashMap::new();
    let (mut stack, mut tracks, mut cur): (Vec<String>, Vec<SourceTrack>, Option<SourceTrack>) =
        (vec![], vec![], None);
    let at = |pos: u64, m: String| {
        format!(
            "line {}: {m}",
            line_at(&xml.as_bytes()[..(pos as usize).min(xml.len())])
        )
    };
    loop {
        let start = reader.buffer_position();
        let ev = reader
            .read_event()
            .map_err(|e| at(reader.error_position(), e.to_string()))?;
        let (e, empty) = match ev {
            Event::Eof => break,
            Event::Start(e) => (e, false),
            Event::Empty(e) => (e, true),
            Event::End(_) => {
                if stack.pop().as_deref() == Some("TRACK") && stack.len() == 2 {
                    tracks.extend(cur.take());
                }
                continue;
            }
            _ => continue,
        };
        let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();
        let mut step = || -> Result<(), String> {
            if stack.is_empty() && name != "DJ_PLAYLISTS" {
                return Err(format!("root element is <{name}>, expected <DJ_PLAYLISTS>"));
            }
            if name == "TRACK" && stack.len() == 2 && stack[1] == "COLLECTION" {
                cur = track(&e)?;
                if let (Some(id), Some(t)) = (attr(&e, "TrackID")?, &cur) {
                    ids.insert(id, t.path.clone());
                }
            } else if name == "NODE" && attr(&e, "Type")?.as_deref() == Some("1") {
                let name = attr(&e, "Name")?.unwrap_or_default();
                playlists.push(SourcePlaylist {
                    name,
                    paths: vec![],
                    missing: vec![],
                });
            } else if name == "TRACK" && stack.last().is_some_and(|n| n == "NODE") {
                let key = attr(&e, "Key")?.unwrap_or_default();
                let by_location = attr(&e, "KeyType")?.as_deref() == Some("1");
                let path = if by_location {
                    Some(location_to_path(&key))
                } else {
                    ids.get(&key).cloned()
                };
                if let Some(pl) = playlists.last_mut() {
                    match path {
                        Some(p) => pl.paths.push(p),
                        None => pl.missing.push(key),
                    }
                }
            } else if name == "TEMPO"
                && stack.len() == 3
                && stack[2] == "TRACK"
                && let Some(t) = cur.as_mut()
            {
                t.grid = tempo(&e)?;
            } else if name == "POSITION_MARK"
                && stack.len() == 3
                && stack[2] == "TRACK"
                && let Some(t) = cur.as_mut()
            {
                match mark(&e)? {
                    Some(m) => t.markers.push(m),
                    None => t.unsupported_markers += 1,
                }
            }
            Ok(())
        };
        step().map_err(|m| at(start, m))?;
        if empty {
            if name == "TRACK" && stack.len() == 2 {
                tracks.extend(cur.take());
            }
        } else {
            stack.push(name);
        }
    }
    if let Some(open) = stack.last() {
        return Err(at(
            xml.len() as u64,
            format!("unexpected end of file, <{open}> is not closed"),
        ));
    }
    if tracks.is_empty() && !xml.contains("DJ_PLAYLISTS") {
        return Err(at(
            0,
            "not a Rekordbox XML export (no <DJ_PLAYLISTS> root)".into(),
        ));
    }
    Ok((tracks, playlists))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn location_decoding() {
        assert_eq!(
            location_to_path("file://localhost/C:/Music/a%20b.mp3"),
            "C:/Music/a b.mp3"
        );
        assert_eq!(
            location_to_path("file://localhost/Users/x/a.mp3"),
            "/Users/x/a.mp3"
        );
    }
}
