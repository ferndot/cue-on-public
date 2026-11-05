# Rekordbox XML fixtures (synthetic)

All six files are written by hand for CueOn from the public description of the Rekordbox XML
format. None is an export from Rekordbox. They contain no copied third-party content and no audio.
Track names, paths and values are invented. License: MPL-2.0 (this repository).

| File | Purpose |
|---|---|
| 01-basic.xml | hot cues with colours, memory cue, memory loop, hot loop, TEMPO Inizio 0.025 |
| 02-no-marks.xml | self-closing TRACK, TEMPO-only track, empty open/close TRACK, playlist NODE |
| 03-escaping-unicode.xml | &amp; &lt; &quot; &#NNN; CJK, emoji, newline entity in Name |
| 04-unknown-extensions.xml | Type 1/2/3/7, unknown attrs/elements, comment, PI, CDATA, single quotes |
| 05-precision-many.xml | integer/6-decimal/7-decimal/exponent times, slots 0-9 and 15, negative start |
| 06-crlf-partial-attrs.xml | CRLF line endings, partial colour (Red only), missing Num and Name |

The golden files in `crates/cue-on-rekordbox-xml/tests/golden/` record the parser output for each
file. Regenerate them with `GOLDEN_UPDATE=1` and review the diff.
