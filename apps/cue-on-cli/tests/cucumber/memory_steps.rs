//! Steps for the memory cue feature; part of the cucumber harness in ../cucumber.rs.
use super::apply_steps::{tempo, write_and_import};
use super::*;

#[given("an analyzed track")]
fn analyzed_track(w: &mut CliWorld) {
    write_and_import(w, &[track(1, "Track A", &[tempo()])]);
}

#[given(regex = r#"^"(\S+)" was applied$"#)]
fn applied(w: &mut CliWorld, name: String) {
    w.cli(&["apply", &name, "--all"]);
}

#[then("the track has 1 hot cue in slot A and 1 memory cue without slot")]
fn hot_and_memory(w: &mut CliWorld) {
    w.cli(&["cues", "Track A"]);
    // 120 BPM, 4/4, first downbeat at 0.5 s, 300 s long: the memory cue is 64 s before the end.
    let want = "HotCue 0 | 0.500 | \nMemoryCue | 236.000 | \n";
    assert_eq!(cue_lines(&w.last_output), want);
}

#[then("the hot cue is a POSITION_MARK with Num 0 and the memory cue has Num -1")]
fn nums(w: &mut CliWorld) {
    let xml = std::fs::read_to_string(w.dir.join("out.xml")).unwrap();
    assert_eq!(xml.matches("<POSITION_MARK").count(), 2, "{xml}");
    assert_eq!(xml.matches("Num=\"0\"").count(), 1, "{xml}");
    assert_eq!(xml.matches("Num=\"-1\"").count(), 1, "{xml}");
}
