//! Blackbox frontdoor test: drives the real `cue-on` binary.
use cucumber::{World, given, then, when};
use std::{path::PathBuf, process::Command};

#[derive(Debug, Default, World)]
struct CliWorld {
    dir: PathBuf,
    last_output: String,
    last_err: String,
    ok: bool,
    scan_output: String,
    apply_output: String,
    /// Process names the test pretends are running (empty: none).
    running: String,
    /// Bytes of the out.xml a scenario wrote before the export under test.
    previous: Vec<u8>,
    /// `cue-on list` output a scenario noted to compare TrackIDs later.
    noted: String,
}

fn id3_text_frame(id: &str, text: &str) -> Vec<u8> {
    let mut f = id.as_bytes().to_vec();
    f.extend((text.len() as u32 + 1).to_be_bytes());
    f.extend([0, 0, 0]); // flags, ISO-8859-1 encoding
    f.extend(text.as_bytes());
    f
}

/// ID3v2.3 tag + 384 CBR MPEG-1 Layer III frames (about 10 s).
fn mp3(title: &str, artist: &str) -> Vec<u8> {
    let frames = [
        id3_text_frame("TIT2", title),
        id3_text_frame("TPE1", artist),
    ]
    .concat();
    let n = frames.len();
    let size = [
        (n >> 21) & 0x7f,
        (n >> 14) & 0x7f,
        (n >> 7) & 0x7f,
        n & 0x7f,
    ]
    .map(|b| b as u8);
    let mut out = [b"ID3".as_slice(), &[3, 0, 0], &size, &frames].concat();
    for _ in 0..384 {
        out.extend([0xFF, 0xFB, 0x90, 0x00]);
        out.extend(vec![0; 413]);
    }
    out
}

/// STREAMINFO (44.1 kHz stereo 16-bit, 10 s) + Vorbis comment block.
fn flac(title: &str, artist: &str) -> Vec<u8> {
    let mut out = b"fLaC".to_vec();
    out.extend([0x00, 0, 0, 34]);
    out.extend([0x10, 0x00, 0x10, 0x00, 0, 0, 0, 0, 0, 0]);
    let packed: u64 = (44_100u64 << 44) | (1 << 41) | (15 << 36) | 441_000;
    out.extend(packed.to_be_bytes());
    out.extend([0u8; 16]);
    let comments = [format!("TITLE={title}"), format!("ARTIST={artist}")];
    let mut body = 1u32.to_le_bytes().to_vec();
    body.push(b'x');
    body.extend((comments.len() as u32).to_le_bytes());
    for c in &comments {
        body.extend((c.len() as u32).to_le_bytes());
        body.extend(c.as_bytes());
    }
    out.extend([0x84, 0, (body.len() >> 8) as u8, body.len() as u8]);
    out.extend(body);
    out
}

fn fresh_dir() -> PathBuf {
    std::env::temp_dir()
        .join(format!("cue-on-{}", std::process::id()))
        .join(format!(
            "{:?}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
}

impl CliWorld {
    /// Runs the binary against `db` and records outcome; never asserts.
    fn cli_db(&mut self, db: PathBuf, args: &[&str]) {
        let out = Command::new(env!("CARGO_BIN_EXE_cue-on"))
            .args(args)
            .env("CUE_ON_DB", db)
            .env("CUE_ON_TEST_RUNNING_APPS", &self.running)
            .output()
            .expect("run cue-on");
        self.ok = out.status.success();
        self.last_err = String::from_utf8_lossy(&out.stderr).into_owned();
        self.last_output = String::from_utf8_lossy(&out.stdout).into_owned();
    }

    /// Runs the binary against the scenario's library and records outcome; never asserts.
    fn cli_try(&mut self, args: &[&str]) {
        let db = self.dir.join("library.db");
        self.cli_db(db, args);
    }

    fn cli(&mut self, args: &[&str]) {
        self.cli_try(args);
        assert!(self.ok, "{}", self.last_err);
    }

    fn music(&self) -> String {
        self.dir.join("music").to_string_lossy().into_owned()
    }
}

#[given("a folder with 2 MP3 files and 1 FLAC file and 1 text file")]
fn folder(w: &mut CliWorld) {
    w.dir = fresh_dir();
    let music = w.dir.join("music");
    std::fs::create_dir_all(&music).unwrap();
    std::fs::write(music.join("a.mp3"), mp3("Alpha", "Artist A")).unwrap();
    std::fs::write(music.join("b.mp3"), mp3("Beta", "Artist B")).unwrap();
    std::fs::write(music.join("c.flac"), flac("Gamma", "Artist C")).unwrap();
    std::fs::write(music.join("notes.txt"), "not audio").unwrap();
}

#[given("the folder was already scanned")]
#[when(regex = r#"^I run "cue-on scan" on the folder$"#)]
fn scan(w: &mut CliWorld) {
    let music = w.music();
    w.cli(&["scan", &music]);
    w.scan_output = w.last_output.clone();
}

#[then("the library lists 3 tracks with title, artist and duration from their tags")]
fn lists(w: &mut CliWorld) {
    w.cli(&["list"]);
    let want =
        "3 tracks\nAlpha | Artist A | 0:10\nBeta | Artist B | 0:10\nGamma | Artist C | 0:10\n";
    assert_eq!(without_ids(&w.last_output), want);
}

/// `list` output without the TrackID column, which depends on the temp path.
fn without_ids(list: &str) -> String {
    let list = list.replace("\r\n", "\n");
    let mut lines = list.lines();
    let mut out = format!("{}\n", lines.next().unwrap_or_default());
    for l in lines {
        out += &format!("{}\n", l.split_once(" | ").map_or(l, |x| x.1));
    }
    out
}

/// `cues` output without its leading `TrackID n` line.
fn cue_lines(out: &str) -> String {
    let out = out.replace("\r\n", "\n");
    out.split_once('\n').unwrap_or_default().1.into()
}

#[then("the scan report lists 1 skipped non-audio file")]
fn skipped(w: &mut CliWorld) {
    assert!(w.scan_output.contains("1 skipped"), "{}", w.scan_output);
    assert!(w.scan_output.contains("notes.txt"));
}

fn mark(name: &str, num: i32, start: &str) -> String {
    format!("<POSITION_MARK Name=\"{name}\" Type=\"0\" Start=\"{start}\" Num=\"{num}\"/>")
}

fn track(id: u32, name: &str, marks: &[String]) -> String {
    format!(
        "<TRACK TrackID=\"{id}\" Name=\"{name}\" Artist=\"X\" TotalTime=\"300\" Location=\"file://localhost/C:/Music/{id}.mp3\">{}</TRACK>",
        marks.concat()
    )
}

#[given(regex = r#"^a Rekordbox XML export "collection.xml" with 3 tracks and 5 hot cues$"#)]
fn export(w: &mut CliWorld) {
    w.dir = fresh_dir();
    std::fs::create_dir_all(&w.dir).unwrap();
    let tracks = [
        track(
            1,
            "Track A",
            &[mark("Intro", 0, "15.025"), mark("Drop", 1, "61.900")],
        ),
        track(2, "Track B", &[mark("", 0, "1.5"), mark("", 3, "2.5")]),
        track(3, "Track C", &[mark("", 0, "0.250")]),
    ];
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<DJ_PLAYLISTS Version=\"1.0.0\"><COLLECTION Entries=\"3\">{}</COLLECTION></DJ_PLAYLISTS>",
        tracks.concat()
    );
    std::fs::write(w.dir.join("collection.xml"), xml).unwrap();
}

#[given(regex = r#"^a file "broken.xml" that is not valid Rekordbox XML$"#)]
fn broken(w: &mut CliWorld) {
    w.dir = fresh_dir();
    std::fs::create_dir_all(&w.dir).unwrap();
    let xml = "<DJ_PLAYLISTS>\n<COLLECTION>\n<TRACK Name=\"x\" Location=\"a\">\n</COLLECTION>\n";
    std::fs::write(w.dir.join("broken.xml"), xml).unwrap();
}

#[when(regex = r#"^I run "cue-on import rekordbox-xml (\S+)"$"#)]
fn import(w: &mut CliWorld, file: String) {
    let path = w.dir.join(file).to_string_lossy().into_owned();
    w.cli_try(&["import", "rekordbox-xml", &path]);
}

#[then("the library lists 3 tracks")]
fn three_tracks(w: &mut CliWorld) {
    assert!(w.ok, "{}", w.last_err);
    w.cli(&["list"]);
    assert!(w.last_output.starts_with("3 tracks"), "{}", w.last_output);
}

#[then(
    regex = r#"^the track "Track A" shows its 2 existing hot cues at their original positions$"#
)]
fn track_a(w: &mut CliWorld) {
    w.cli(&["cues", "Track A"]);
    let want = "HotCue 0 | 15.025 | Intro\nHotCue 1 | 61.900 | Drop\n";
    assert_eq!(cue_lines(&w.last_output), want);
}

#[then("the command fails with a message naming the line of the first error")]
fn fails_with_line(w: &mut CliWorld) {
    assert!(!w.ok);
    assert!(w.last_err.contains("line 4"), "{}", w.last_err);
}

#[then("the library is unchanged")]
fn unchanged(w: &mut CliWorld) {
    w.cli(&["list"]);
    assert_eq!(w.last_output.trim(), "0 tracks");
}

#[given(regex = r#"^a library with 2 tracks and 8 hot cues$"#)]
fn two_tracks(w: &mut CliWorld) {
    w.dir = fresh_dir();
    std::fs::create_dir_all(&w.dir).unwrap();
    let cues = |s: &str| {
        (0..4)
            .map(|n| mark("", n, &format!("{s}{n}.0")))
            .collect::<Vec<_>>()
    };
    let tracks = [
        track(1, "Track A", &cues("1")),
        track(2, "Track B", &cues("2")),
    ];
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<DJ_PLAYLISTS Version=\"1.0.0\"><COLLECTION Entries=\"2\">{}</COLLECTION></DJ_PLAYLISTS>",
        tracks.concat()
    );
    std::fs::write(w.dir.join("two.xml"), xml).unwrap();
    let path = w.dir.join("two.xml").to_string_lossy().into_owned();
    w.cli(&["import", "rekordbox-xml", &path]);
}

#[given(regex = r#"^"collection.xml" was imported and no strategy applied$"#)]
fn imported(w: &mut CliWorld) {
    let path = w.dir.join("collection.xml").to_string_lossy().into_owned();
    w.cli(&["import", "rekordbox-xml", &path]);
}

fn export_to(w: &mut CliWorld, file: &str) {
    let path = w.dir.join(file).to_string_lossy().into_owned();
    w.cli_try(&["export", "rekordbox-xml", &path]);
}

#[when(regex = r#"^I run "cue-on export rekordbox-xml (\S+)"$"#)]
fn export_cmd(w: &mut CliWorld, file: String) {
    export_to(w, &file);
}

#[when(regex = r#"^I export to "(\S+)"$"#)]
fn export_plain(w: &mut CliWorld, file: String) {
    export_to(w, &file);
}

#[then("out.xml validates against the Rekordbox XML fixtures")]
fn validates(w: &mut CliWorld) {
    assert!(w.ok, "{}", w.last_err);
    let check = w.dir.join("check.db");
    let path = w.dir.join("out.xml").to_string_lossy().into_owned();
    w.cli_db(check, &["import", "rekordbox-xml", &path]);
    assert!(w.ok, "re-import failed: {}", w.last_err);
}

#[then("contains 8 POSITION_MARK entries with Num 0-3 per track")]
fn eight_marks(w: &mut CliWorld) {
    let xml = std::fs::read_to_string(w.dir.join("out.xml")).unwrap();
    assert_eq!(xml.matches("<POSITION_MARK").count(), 8, "{xml}");
    for n in 0..4 {
        assert_eq!(xml.matches(&format!("Num=\"{n}\"")).count(), 2, "{xml}");
    }
}

#[then("every cue in out.xml matches collection.xml within 1 ms")]
fn round_trip(w: &mut CliWorld) {
    let check = w.dir.join("check.db");
    let path = w.dir.join("out.xml").to_string_lossy().into_owned();
    w.cli_db(check.clone(), &["import", "rekordbox-xml", &path]);
    assert!(w.ok, "{}", w.last_err);
    for title in ["Track A", "Track B", "Track C"] {
        w.cli(&["cues", title]);
        let original = w.last_output.clone();
        w.cli_db(check.clone(), &["cues", title]);
        assert!(w.ok, "{}", w.last_err);
        assert_eq!(w.last_output, original, "cues of {title} differ");
    }
}

#[path = "cucumber/apply_steps.rs"]
mod apply_steps;
#[path = "cucumber/loop_steps.rs"]
mod loop_steps;
#[path = "cucumber/memory_steps.rs"]
mod memory_steps;
#[path = "cucumber/playlist_steps.rs"]
mod playlist_steps;
#[path = "cucumber/stable_id_steps.rs"]
mod stable_id_steps;
#[given(regex = r#"^out\.xml exists from a previous export$"#)]
fn previous_export(w: &mut CliWorld) {
    w.previous = b"previous export\n".to_vec();
    std::fs::write(w.dir.join("out.xml"), &w.previous).unwrap();
}

#[given(regex = r#"^a process named like (\S+) is running$"#)]
fn running(w: &mut CliWorld, app: String) {
    w.running = app;
}

#[when(regex = r#"^I export again and then run "cue-on undo"$"#)]
fn export_then_undo(w: &mut CliWorld) {
    export_to(w, "out.xml");
    assert!(w.ok, "{}", w.last_err);
    w.cli(&["undo"]);
}

#[then(regex = r#"^the command fails with "(.+)"$"#)]
fn fails_with(w: &mut CliWorld, message: String) {
    assert!(!w.ok);
    assert!(w.last_err.contains(&message), "{}", w.last_err);
}

#[then(regex = r#"^out\.xml is (?:not modified|byte-identical to the previous export)$"#)]
fn out_is_previous(w: &mut CliWorld) {
    assert_eq!(std::fs::read(w.dir.join("out.xml")).unwrap(), w.previous);
}

#[then("a timestamped backup of it exists in the backup folder")]
fn backup_exists(w: &mut CliWorld) {
    let runs = std::fs::read_dir(w.dir.join("backups/rekordbox")).unwrap();
    let found = runs
        .flatten()
        .any(|run| std::fs::read(run.path().join("files/out.xml")).is_ok_and(|b| b == w.previous));
    assert!(found, "no backup of out.xml under {}", w.dir.display());
}

fn main() {
    futures::executor::block_on(CliWorld::run("tests/features"));
}
