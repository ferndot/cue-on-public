use cue_on_app::ExportReport;
use cue_on_desktop::dto::ExportDto;

const LOST_LOOPS: usize = 2;

#[test]
fn export_dto_lists_lost_markers_per_kind() {
    let report = ExportReport {
        lost: [("Loop", LOST_LOOPS)].into(),
        ..Default::default()
    };
    let dto = ExportDto::from(report);
    assert_eq!(
        (dto.lost[0].kind.as_str(), dto.lost[0].count),
        ("Loop", LOST_LOOPS)
    );
}
