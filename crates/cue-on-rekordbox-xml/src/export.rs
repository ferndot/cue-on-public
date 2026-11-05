//! Driven adapter: MarkerSink over Rekordbox XML, written with quick-xml (ADR-0014).
use crate::{RekordboxXml, time};
use cue_on_app::{ExportPlaylist, ExportTrack, MarkerSink};
use cue_on_domain::marker::{Marker, MarkerKind, Position};
use quick_xml::Writer;
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, Event};

impl MarkerSink for RekordboxXml {
    fn carries(&self, kind: MarkerKind) -> bool {
        matches!(
            kind,
            MarkerKind::HotCue | MarkerKind::MemoryCue | MarkerKind::Loop
        )
    }

    fn app(&self) -> &str {
        "Rekordbox"
    }

    fn render(
        &self,
        tracks: &[ExportTrack],
        playlists: &[ExportPlaylist],
    ) -> Result<Vec<u8>, String> {
        tracks
            .iter()
            .flat_map(|t| &t.markers)
            .try_for_each(check_loop)?;
        render(tracks, playlists).map_err(|e| e.to_string())
    }
}

/// Loops need an end after their start and a slot 0..=7 (Rekordbox A-H) or none.
pub(crate) fn check_loop(m: &Marker) -> Result<(), String> {
    if m.kind != MarkerKind::Loop {
        return Ok(());
    }
    let ok_end = m.end.as_ref().is_some_and(|e| e.micros > m.start.micros);
    if !ok_end || m.slot.is_some_and(|s| s > 7) {
        return Err(format!(
            "loop at {} us: end must follow start and slot must be 0 to 7",
            m.start.micros
        ));
    }
    Ok(())
}

/// Type and Num as Rekordbox writes them: memory cues have Num -1, unslotted loops too.
fn type_and_num(m: &Marker) -> (u8, i64) {
    let num = m.slot.map_or(-1, i64::from);
    match m.kind {
        MarkerKind::Loop => (4, num),
        MarkerKind::HotCue => (0, num),
        MarkerKind::MemoryCue => (0, -1),
    }
}

/// The vendor's own text when it still matches the canonical value, else 6-decimal seconds.
fn secs(p: &Position) -> String {
    if let Some(raw) = &p.raw_native
        && time::parse_secs(&raw.value) == Some(p.micros)
    {
        return raw.value.clone();
    }
    let sign = if p.micros < 0 { "-" } else { "" };
    let us = p.micros.unsigned_abs();
    format!("{sign}{}.{:06}", us / 1_000_000, us % 1_000_000)
}

/// `file://localhost/C:/x%20y.mp3`, the form the importer decodes. `None` for keys that are
/// not file paths (`rekordbox-xml:<TrackID>`), which the importer re-keys by TrackID.
// shortcut: a track keyed by TrackID exports with a new TrackID, so its key changes on re-import; keep the source TrackID once the export carries it.
fn location(path: &str) -> Option<String> {
    let drive = path.as_bytes().get(1) == Some(&b':');
    if !drive && !path.starts_with('/') {
        return None;
    }
    let mut out = String::from("file://localhost");
    if drive {
        out.push('/');
    }
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/:".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    Some(out)
}

fn render(
    tracks: &[ExportTrack],
    playlists: &[ExportPlaylist],
) -> Result<Vec<u8>, quick_xml::Error> {
    let mut w = Writer::new_with_indent(Vec::new(), b' ', 2);
    let entries = tracks.len().to_string();
    w.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
    w.write_event(Event::Start(
        BytesStart::new("DJ_PLAYLISTS").with_attributes([("Version", "1.0.0")]),
    ))?;
    w.write_event(Event::Start(
        BytesStart::new("COLLECTION").with_attributes([("Entries", entries.as_str())]),
    ))?;
    for t in tracks {
        let id = t.id.to_string();
        let secs_total = (t.meta.duration_ms / 1000).to_string();
        let mut track = BytesStart::new("TRACK");
        track.push_attribute(("TrackID", id.as_str()));
        if let Some(name) = &t.meta.title {
            track.push_attribute(("Name", name.as_str()));
        }
        if let Some(artist) = &t.meta.artist {
            track.push_attribute(("Artist", artist.as_str()));
        }
        track.push_attribute(("TotalTime", secs_total.as_str()));
        let loc = location(&t.path);
        if let Some(loc) = &loc {
            track.push_attribute(("Location", loc.as_str()));
        }
        if t.markers.is_empty() {
            w.write_event(Event::Empty(track))?;
            continue;
        }
        w.write_event(Event::Start(track))?;
        for m in &t.markers {
            w.write_event(Event::Empty(position_mark(m)))?;
        }
        w.write_event(Event::End(BytesEnd::new("TRACK")))?;
    }
    w.write_event(Event::End(BytesEnd::new("COLLECTION")))?;
    write_playlists(&mut w, playlists)?;
    w.write_event(Event::End(BytesEnd::new("DJ_PLAYLISTS")))?;
    Ok(w.into_inner())
}

/// One folder node holding a playlist node per playlist, the layout Rekordbox itself writes.
fn write_playlists(
    w: &mut Writer<Vec<u8>>,
    playlists: &[ExportPlaylist],
) -> Result<(), quick_xml::Error> {
    let count = playlists.len().to_string();
    w.write_event(Event::Start(BytesStart::new("PLAYLISTS")))?;
    w.write_event(Event::Start(BytesStart::new("NODE").with_attributes([
        ("Type", "0"),
        ("Name", "ROOT"),
        ("Count", count.as_str()),
    ])))?;
    for p in playlists {
        let entries = p.tracks.len().to_string();
        let node = BytesStart::new("NODE").with_attributes([
            ("Name", p.name.as_str()),
            ("Type", "1"),
            ("KeyType", "0"),
            ("Entries", entries.as_str()),
        ]);
        if p.tracks.is_empty() {
            w.write_event(Event::Empty(node))?;
            continue;
        }
        w.write_event(Event::Start(node))?;
        for id in &p.tracks {
            let key = id.to_string();
            w.write_event(Event::Empty(
                BytesStart::new("TRACK").with_attributes([("Key", key.as_str())]),
            ))?;
        }
        w.write_event(Event::End(BytesEnd::new("NODE")))?;
    }
    w.write_event(Event::End(BytesEnd::new("NODE")))?;
    w.write_event(Event::End(BytesEnd::new("PLAYLISTS")))?;
    Ok(())
}

fn position_mark(m: &Marker) -> BytesStart<'static> {
    let (ty, num) = type_and_num(m);
    let mut e = BytesStart::new("POSITION_MARK");
    e.push_attribute(("Name", m.label.as_str()));
    e.push_attribute(("Type", ty.to_string().as_str()));
    e.push_attribute(("Start", secs(&m.start).as_str()));
    let end = m.end.as_ref().map(secs);
    if let Some(end) = &end {
        e.push_attribute(("End", end.as_str()));
    }
    e.push_attribute(("Num", num.to_string().as_str()));
    if let Some((r, g, b)) = m.color {
        e.push_attribute(("Red", r.to_string().as_str()));
        e.push_attribute(("Green", g.to_string().as_str()));
        e.push_attribute(("Blue", b.to_string().as_str()));
    }
    e
}
