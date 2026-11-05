//! Serializable shapes the frontend receives.
use cue_on_app::{ApplyReport, ExportReport, ScanReport};
use cue_on_domain::strategy::evaluate::Intent;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct CueDto {
    pub slot: Option<u8>,
    pub micros: i64,
}

#[derive(Debug, Serialize)]
pub struct TrackApplyDto {
    pub path: String,
    pub title: Option<String>,
    pub add: Vec<CueDto>,
    pub kept: Vec<CueDto>,
}

#[derive(Debug, Serialize)]
pub struct ApplyDto {
    pub tracks: Vec<TrackApplyDto>,
    pub no_grid: usize,
}

#[derive(Debug, Serialize)]
pub struct LossDto {
    pub kind: String,
    pub count: usize,
}

#[derive(Debug, Serialize)]
pub struct ExportDto {
    pub tracks: usize,
    pub markers: usize,
    pub lost: Vec<LossDto>,
}

#[derive(Debug, Serialize)]
pub struct ScanDto {
    pub added: usize,
    pub unchanged: usize,
    pub skipped: Vec<String>,
}

impl From<ScanReport> for ScanDto {
    fn from(r: ScanReport) -> Self {
        Self {
            added: r.added,
            unchanged: r.unchanged,
            skipped: r.skipped,
        }
    }
}

fn cues(intents: &[Intent]) -> Vec<CueDto> {
    intents
        .iter()
        .map(|i| CueDto {
            slot: i.slot,
            micros: i.micros,
        })
        .collect()
}

impl From<ApplyReport> for ApplyDto {
    fn from(r: ApplyReport) -> Self {
        Self {
            no_grid: r.no_grid,
            tracks: r
                .tracks
                .into_iter()
                .map(|t| TrackApplyDto {
                    add: cues(&t.plan.add),
                    kept: cues(&t.plan.kept),
                    path: t.path,
                    title: t.title,
                })
                .collect(),
        }
    }
}

impl From<ExportReport> for ExportDto {
    fn from(r: ExportReport) -> Self {
        Self {
            tracks: r.tracks,
            markers: r.markers,
            lost: r
                .lost
                .into_iter()
                .map(|(kind, count)| LossDto {
                    kind: kind.into(),
                    count,
                })
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct PlaylistDto {
    pub name: String,
    pub tracks: usize,
}

#[derive(Debug, Serialize)]
pub struct MarkerDto {
    pub kind: String,
    pub slot: Option<u8>,
    pub start_micros: i64,
    pub end_micros: Option<i64>,
    pub label: String,
}

#[derive(Debug, Serialize)]
pub struct TrackDetailDto {
    pub path: String,
    pub title: Option<String>,
    pub markers: Vec<MarkerDto>,
}
