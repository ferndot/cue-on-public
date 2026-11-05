//! Steps for the stable TrackID feature; part of the cucumber harness in ../cucumber.rs.
use super::*;

/// `id | title | artist | duration` lines of `list`, without the count line.
fn rows(list: &str) -> Vec<String> {
    list.replace("\r\n", "\n")
        .lines()
        .skip(1)
        .map(str::to_string)
        .collect()
}

#[given("I noted the library listing")]
fn note(w: &mut CliWorld) {
    w.cli(&["list"]);
    w.noted = w.last_output.clone();
}

#[when("a track that sorts before all others is added and the folder is scanned again")]
fn add_first(w: &mut CliWorld) {
    std::fs::write(w.dir.join("music/0.mp3"), mp3("Zero", "Artist Z")).unwrap();
    let music = w.music();
    w.cli(&["scan", &music]);
}

#[then("every noted track keeps its TrackID")]
fn keeps_ids(w: &mut CliWorld) {
    w.cli(&["list"]);
    let now = rows(&w.last_output);
    assert_eq!(now.len(), 4, "{now:?}");
    for row in rows(&w.noted) {
        assert!(now.contains(&row), "{row} missing from {now:?}");
    }
}

#[when("I import the folder's tracks from Rekordbox XML into a new library")]
fn import_same_tracks(w: &mut CliWorld) {
    w.cli(&["list"]);
    w.noted = w.last_output.clone();
    let dir = w.dir.join("music").to_string_lossy().replace('\\', "/");
    let dir = dir.replace(' ', "%20");
    let slash = if dir.starts_with('/') { "" } else { "/" };
    let tracks: String = [("a.mp3", "Alpha"), ("b.mp3", "Beta"), ("c.flac", "Gamma")]
        .iter()
        .map(|(file, title)| {
            format!(
                "<TRACK TrackID=\"{}\" Name=\"{title}\" TotalTime=\"10\" Location=\"file://localhost{slash}{dir}/{file}\"/>",
                title.len()
            )
        })
        .collect();
    let xml = format!(
        "<DJ_PLAYLISTS Version=\"1.0.0\"><COLLECTION Entries=\"3\">{tracks}</COLLECTION></DJ_PLAYLISTS>"
    );
    let file = w.dir.join("same.xml");
    std::fs::write(&file, xml).unwrap();
    let (db, file) = (w.dir.join("xml.db"), file.to_string_lossy().into_owned());
    w.cli_db(db.clone(), &["import", "rekordbox-xml", &file]);
    assert!(w.ok, "{}", w.last_err);
    w.cli_db(db, &["list"]);
}

#[then("both libraries show the same TrackID for every track")]
fn same_ids(w: &mut CliWorld) {
    let id_title = |r: &str| r.splitn(3, " | ").take(2).collect::<Vec<_>>().join(" | ");
    let scanned: Vec<_> = rows(&w.noted).iter().map(|r| id_title(r)).collect();
    let imported: Vec<_> = rows(&w.last_output).iter().map(|r| id_title(r)).collect();
    assert_eq!(scanned.len(), 3);
    assert_eq!(imported, scanned);
}
