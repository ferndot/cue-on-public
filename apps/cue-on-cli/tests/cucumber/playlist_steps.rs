//! Steps for the playlist export feature; part of the cucumber harness in ../cucumber.rs.
use super::apply_steps::write_and_import;
use super::*;
use cue_on_domain::library::track_id;

/// TrackID of the track `track()` writes for number `n`.
fn tid(n: &str) -> String {
    track_id(&format!("C:/Music/{n}.mp3")).to_string()
}

#[given("a library with 3 tracks")]
fn three(w: &mut CliWorld) {
    let tracks: Vec<_> = (1..=3)
        .map(|i| track(i, &format!("Track {i}"), &[]))
        .collect();
    write_and_import(w, &tracks);
}

#[given(regex = r#"^a playlist "(.+)" with tracks (\d) and (\d)$"#)]
fn playlist(w: &mut CliWorld, name: String, a: String, b: String) {
    w.cli(&["playlist", "create", &name]);
    w.cli(&["playlist", "add", &name, &tid(&a), &tid(&b)]);
}

#[given(regex = r#"^I exported to "(\S+)"$"#)]
fn exported(w: &mut CliWorld, file: String) {
    super::export_to(w, &file);
    assert!(w.ok, "{}", w.last_err);
}

#[given(
    regex = r#"^a Rekordbox XML export "(\S+)" whose playlist "(.+)" lists TrackID (\d+) that is not in the collection$"#
)]
fn dangling(w: &mut CliWorld, file: String, name: String, id: String) {
    let xml = format!(
        "<DJ_PLAYLISTS Version=\"1.0.0\"><COLLECTION Entries=\"1\">{}</COLLECTION><PLAYLISTS><NODE Type=\"0\" Name=\"ROOT\" Count=\"1\"><NODE Name=\"{name}\" Type=\"1\" KeyType=\"0\" Entries=\"2\"><TRACK Key=\"1\"/><TRACK Key=\"{id}\"/></NODE></NODE></PLAYLISTS></DJ_PLAYLISTS>",
        track(1, "Track 1", &[])
    );
    std::fs::write(w.dir.join(file), xml).unwrap();
}

#[when(regex = r#"^I import "(\S+)" into a new library and export it to "(\S+)"$"#)]
fn reimport(w: &mut CliWorld, from: String, to: String) {
    let (db, from, to) = (w.dir.join("second.db"), w.dir.join(from), w.dir.join(to));
    w.cli_db(
        db.clone(),
        &["import", "rekordbox-xml", &from.to_string_lossy()],
    );
    assert!(w.ok, "{}", w.last_err);
    w.cli_db(db, &["export", "rekordbox-xml", &to.to_string_lossy()]);
    assert!(w.ok, "{}", w.last_err);
}

#[when(regex = r#"^I try to add track (\d+) to "(.+)"$"#)]
fn add_unknown(w: &mut CliWorld, id: String, name: String) {
    w.cli_try(&["playlist", "add", &name, &id]);
}

#[then(regex = r#"^(\S+\.xml) has a playlist "(.+)" with tracks (\d) and (\d) in that order$"#)]
fn has_playlist(w: &mut CliWorld, file: String, name: String, a: String, b: String) {
    let xml = std::fs::read_to_string(w.dir.join(&file))
        .unwrap()
        .replace("\r\n", "\n");
    let want = format!(
        "<NODE Name=\"{name}\" Type=\"1\" KeyType=\"0\" Entries=\"2\">
        <TRACK Key=\"{}\"/>
        <TRACK Key=\"{}\"/>
      </NODE>",
        tid(&a),
        tid(&b)
    );
    assert!(xml.contains(&want), "{xml}");
}

#[then(regex = r#"^the import report says it skipped the playlist "(.+)"$"#)]
fn skipped_playlist(w: &mut CliWorld, name: String) {
    assert!(w.ok, "{}", w.last_err);
    let want = format!("skipped playlist {name:?}");
    assert!(w.last_output.contains(&want), "{}", w.last_output);
}

#[then(regex = r#"^the import report says it dropped TrackID (\d+) from the playlist "(.+)"$"#)]
fn dropped_entry(w: &mut CliWorld, id: String, name: String) {
    assert!(w.ok, "{}", w.last_err);
    let want = format!("dropped entry from playlist {name:?}: TrackID {id}");
    assert!(w.last_output.contains(&want), "{}", w.last_output);
}
