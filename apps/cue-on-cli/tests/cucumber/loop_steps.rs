//! Steps for the saved loops feature; part of the cucumber harness in ../cucumber.rs.
use super::apply_steps::{tempo, write_and_import};
use super::*;

const LOOP_RULE: &str = "intro-loop";

#[given(regex = r#"^a strategy rule "loop 8 bars from first downbeat, slot 0"$"#)]
fn loop_rule(_: &mut CliWorld) {}

#[given(regex = r"^I applied it to an analyzed 120 BPM track with first downbeat 0\.5 s$")]
#[when(regex = r"^I apply it to an analyzed 120 BPM track with first downbeat 0\.5 s$")]
fn apply_loop(w: &mut CliWorld) {
    write_and_import(w, &[track(1, "Track A", &[tempo()])]);
    w.cli(&["apply", LOOP_RULE, "--all"]);
}

#[given(regex = r"^a Rekordbox XML export with a Type 4 mark from 0\.5 s to 16\.5 s in Num 0$")]
fn loop_xml(w: &mut CliWorld) {
    let mark = "<POSITION_MARK Name=\"\" Type=\"4\" Start=\"0.500\" End=\"16.500\" Num=\"0\"/>";
    write_and_import(w, &[]);
    let xml = format!(
        "<DJ_PLAYLISTS Version=\"1.0.0\"><COLLECTION Entries=\"1\">{}</COLLECTION></DJ_PLAYLISTS>",
        track(1, "Track A", &[mark.into()])
    );
    std::fs::write(w.dir.join("loop.xml"), xml).unwrap();
}

#[then("the track has a loop from 0.5 s to 16.5 s in loop slot 0")]
fn has_loop(w: &mut CliWorld) {
    w.cli(&["cues", "Track A"]);
    assert_eq!(cue_lines(&w.last_output), "Loop 0 | 0.500-16.500 | \n");
}

#[then("a POSITION_MARK with Type 4 has Start 0.500 and End 16.500 in Num 0")]
fn exported_loop(w: &mut CliWorld) {
    let xml = std::fs::read_to_string(w.dir.join("out.xml")).unwrap();
    let mark = xml.lines().find(|l| l.contains("Type=\"4\"")).expect(&xml);
    let secs = |name: &str| -> f64 {
        let tail = mark.split(&format!("{name}=\"")).nth(1).expect(mark);
        tail.split('"').next().unwrap().parse().unwrap()
    };
    assert_eq!(
        (secs("Start"), secs("End"), secs("Num")),
        (0.5, 16.5, 0.0),
        "{mark}"
    );
}
