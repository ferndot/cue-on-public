//! Golden tests over tests/fixtures/rekordbox. Regenerate with GOLDEN_UPDATE=1 and review the diff.
use cue_on_rekordbox_xml::parse;
use proptest::prelude::*;
use std::fmt::Write;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/rekordbox")
}

fn render(xml: &str) -> String {
    let mut out = String::new();
    for t in parse(xml).unwrap() {
        let _ = writeln!(
            out,
            "{} | {:?} | {:?} | {}ms | unsupported={}",
            t.path, t.meta.title, t.meta.artist, t.meta.duration_ms, t.unsupported_markers
        );
        for m in &t.markers {
            let _ = writeln!(
                out,
                "  {:?} slot={:?} start={} end={:?} color={:?} label={:?} raw={:?}",
                m.kind,
                m.slot,
                m.start.micros,
                m.end.as_ref().map(|p| p.micros),
                m.color,
                m.label,
                m.start.raw_native.as_ref().map(|r| &r.value)
            );
        }
    }
    out
}

#[test]
fn fixtures_match_golden() {
    let golden = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let mut n = 0;
    for entry in std::fs::read_dir(root()).unwrap() {
        let p = entry.unwrap().path();
        if p.extension().is_none_or(|e| e != "xml") {
            continue;
        }
        let got = render(&std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n"));
        let g = golden.join(p.file_stem().unwrap()).with_extension("txt");
        if std::env::var_os("GOLDEN_UPDATE").is_some() {
            std::fs::create_dir_all(&golden).unwrap();
            std::fs::write(&g, &got).unwrap();
        }
        let want = std::fs::read_to_string(&g)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        assert_eq!(got, want, "golden mismatch for {}", p.display());
        n += 1;
    }
    assert_eq!(n, 6);
}

#[test]
fn errors_name_the_line() {
    for (xml, line) in [
        ("<DJ_PLAYLISTS>\n<COLLECTION>\n</DJ_PLAYLISTS>", "line 3"),
        ("garbage", "line 1"),
        ("<html/>", "line 1"),
        (
            "<DJ_PLAYLISTS>\n<COLLECTION>\n<TRACK Location=\"x\"><POSITION_MARK Type=\"0\"/>",
            "line 3",
        ),
        ("<DJ_PLAYLISTS>\n<COLLECTION>", "line 2"),
    ] {
        let e = parse(xml)
            .err()
            .unwrap_or_else(|| panic!("accepted {xml:?}"));
        assert!(e.starts_with(line), "{xml:?} -> {e}");
    }
}

proptest! {
    #[test]
    fn parse_never_panics(s in "\\PC*") {
        let _ = parse(&s);
    }

    #[test]
    fn parse_never_panics_on_xmlish(s in "[<>/=\"' a-zA-Z0-9_\\n.-]{0,200}") {
        let _ = parse(&format!("<DJ_PLAYLISTS><COLLECTION><TRACK Location=\"x\">{s}"));
        let _ = parse(&s);
    }
}
