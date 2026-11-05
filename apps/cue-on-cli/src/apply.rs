//! `cue-on apply <strategy> --all [--dry-run]`: plans or records a built-in strategy.
use cue_on_app::{ApplyReport, EventStore, apply_strategy};
use cue_on_domain::strategy::{evaluate::Intent, model::Kind};
use cue_on_strategy::{builtin, builtin_names};

pub fn run(store: &mut dyn EventStore, name: &str, flags: &[String]) -> Result<(), String> {
    let usage = "usage: cue-on apply <strategy> --all [--dry-run]";
    let known = |f: &String| matches!(f.as_str(), "--all" | "--dry-run");
    if !flags.iter().any(|f| f == "--all") || !flags.iter().all(known) {
        return Err(usage.into());
    }
    let strategy = builtin(name).ok_or_else(|| {
        let names: Vec<_> = builtin_names().collect();
        format!("unknown strategy {name:?}; built-in: {}", names.join(", "))
    })??;
    let dry_run = flags.iter().any(|f| f == "--dry-run");
    let report = apply_strategy(store, &strategy, dry_run, None)?;
    print(&report);
    let changed = report
        .tracks
        .iter()
        .filter(|t| !t.plan.add.is_empty())
        .count();
    if dry_run {
        println!("dry run: {changed} tracks would change, nothing recorded");
    } else {
        println!("{changed} tracks changed, StrategyApplied recorded for each");
    }
    Ok(())
}

fn print(r: &ApplyReport) {
    for t in &r.tracks {
        println!("{}", t.title.as_deref().unwrap_or(&t.path));
        for i in &t.plan.add {
            println!("  add  {} at {:.3}", target(i), secs(i.micros));
        }
        for i in &t.plan.kept {
            println!("  kept {} at {:.3}", target(i), secs(i.micros));
        }
    }
    if r.no_grid > 0 {
        println!("{} tracks without a beat grid skipped", r.no_grid);
    }
}

/// "slot A" for a hot cue, "loop A" for a loop, "memory" for a memory cue.
fn target(i: &Intent) -> String {
    let kind = if matches!(i.kind, Kind::Loop { .. }) {
        "loop"
    } else {
        "slot"
    };
    i.slot.map_or("memory".into(), |n| {
        format!("{kind} {}", char::from(b'A' + n))
    })
}

fn secs(micros: i64) -> f64 {
    micros as f64 / 1e6
}
