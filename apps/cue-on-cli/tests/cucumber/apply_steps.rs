//! Steps for the apply feature; part of the cucumber harness in ../cucumber.rs.
use super::*;

pub fn tempo() -> String {
    "<TEMPO Inizio=\"0.500\" Bpm=\"120.00\" Metro=\"4/4\" Battito=\"1\"/>".into()
}

pub fn write_and_import(w: &mut CliWorld, tracks: &[String]) {
    w.dir = fresh_dir();
    std::fs::create_dir_all(&w.dir).unwrap();
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<DJ_PLAYLISTS Version=\"1.0.0\"><COLLECTION Entries=\"{}\">{}</COLLECTION></DJ_PLAYLISTS>",
        tracks.len(),
        tracks.concat()
    );
    std::fs::write(w.dir.join("apply.xml"), xml).unwrap();
    let path = w.dir.join("apply.xml").to_string_lossy().into_owned();
    w.cli(&["import", "rekordbox-xml", &path]);
}

#[given(regex = r#"^2 analyzed tracks without cues$"#)]
fn two_analyzed(w: &mut CliWorld) {
    write_and_import(
        w,
        &[
            track(1, "Track A", &[tempo()]),
            track(2, "Track B", &[tempo()]),
        ],
    );
}

#[given(regex = r#"^a track with a user hot cue in slot A$"#)]
fn user_cue_slot_a(w: &mut CliWorld) {
    let user = "<POSITION_MARK Name=\"Mine\" Type=\"0\" Start=\"10.000\" Num=\"0\"/>".to_string();
    write_and_import(w, &[track(1, "Track A", &[user, tempo()])]);
}

#[when(regex = r#"^I run "cue-on apply (\S+) --all((?: --dry-run)?)"$"#)]
fn run_apply(w: &mut CliWorld, name: String, dry: String) {
    let mut args = vec!["apply", &name, "--all"];
    if !dry.is_empty() {
        args.push("--dry-run");
    }
    w.cli(&args);
    w.apply_output = w.last_output.clone();
}

#[when(regex = r#"^I apply "(\S+)" with the default policy$"#)]
fn apply_default(w: &mut CliWorld, name: String) {
    w.cli(&["apply", &name, "--all"]);
    w.apply_output = w.last_output.clone();
}

fn hot_cues_of(w: &mut CliWorld, title: &str) -> String {
    w.cli(&["cues", title]);
    cue_lines(&w.last_output)
}

#[then("the report lists the cues to add for each track")]
fn report_lists_adds(w: &mut CliWorld) {
    let out = w.apply_output.replace("\r\n", "\n");
    assert!(out.contains("Track A\n  add  slot A at 0.500\n"), "{out}");
    assert!(out.contains("Track B\n  add  slot A at 0.500\n"), "{out}");
    assert_eq!(out.matches("  add  slot").count(), 8, "{out}");
}

#[then("no events are recorded")]
fn no_events(w: &mut CliWorld) {
    for title in ["Track A", "Track B"] {
        assert_eq!(
            hot_cues_of(w, title),
            "",
            "{title} has cues after a dry run"
        );
    }
}

#[then("each track has hot cues at bar 1, 17, 33 and 49 after the first downbeat")]
fn four_bars(w: &mut CliWorld) {
    let want =
        "HotCue 0 | 0.500 | \nHotCue 1 | 32.500 | \nHotCue 2 | 64.500 | \nHotCue 3 | 96.500 | \n";
    for title in ["Track A", "Track B"] {
        assert_eq!(hot_cues_of(w, title), want, "{title}");
    }
}

#[then(
    regex = r#"^the history shows one "StrategyApplied" entry naming "phrases-16" and its version$"#
)]
fn history_entry(w: &mut CliWorld) {
    for title in ["Track A", "Track B"] {
        w.cli(&["history", title]);
        let lines: Vec<&str> = w
            .last_output
            .lines()
            .filter(|l| l.starts_with("StrategyApplied"))
            .collect();
        assert_eq!(lines.len(), 1, "{title}: {lines:?}");
        assert!(lines[0].contains("phrases-16 v1"), "{lines:?}");
    }
}

#[then("slot A is unchanged")]
fn slot_a_unchanged(w: &mut CliWorld) {
    let want = "HotCue 0 | 10.000 | Mine\nHotCue 1 | 32.500 | \nHotCue 2 | 64.500 | \nHotCue 3 | 96.500 | \n";
    assert_eq!(hot_cues_of(w, "Track A"), want);
}

#[then(regex = r#"^the report lists slot A as "kept"$"#)]
fn slot_a_kept(w: &mut CliWorld) {
    assert!(
        w.apply_output.contains("  kept slot A at 0.500\n"),
        "{}",
        w.apply_output
    );
}

#[when(regex = r#"^I run "cue-on strategy list"$"#)]
fn run_strategy_list(w: &mut CliWorld) {
    w.dir = fresh_dir();
    std::fs::create_dir_all(&w.dir).unwrap();
    w.cli(&["strategy", "list"]);
}

#[then("it shows 6 strategies with their versions")]
fn four_strategies(w: &mut CliWorld) {
    let want = "grid-8-bar v1\nintro-drop-outro v1\nintro-loop v1\nmik-style v1\nmix-points v1\nphrases-16 v1\n";
    assert_eq!(w.last_output.replace("\r\n", "\n"), want);
}
