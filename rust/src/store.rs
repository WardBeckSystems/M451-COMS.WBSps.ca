// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The settings of the COMS rack in coms.json beside the log: save, restore and the load of old layouts.
//!
//! Why a separate file: the store is one job. lib.rs calls `save` after each POST, and engine.rs calls `restore` at
//! the start.

use crate::{ifb_default, ifb_input_ok, state, Coms, Crosspoint, DESTINATIONS, IFBS, IFB_ORDER, LINES, RECEIVER_SLOTS, SOURCES};
use serde_json::{json, Map, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use wbs_rackio::lock;

/// The layout version of coms.json: 2 since each panel is its own endpoint. Why: `load` maps an older save.
pub(crate) const LAYOUT: u64 = 2;

/// Gives the path of coms.json (beside the log). Why: save and restore use the same file.
fn file() -> PathBuf {
    wbs_log::log_path().with_file_name("coms.json")
}

/// Puts new contents in the place of `path` in one step: `fill` writes a temporary file in the same folder
/// (coms.json.new), that file goes to the disk, then it is renamed over `path`.
///
/// Why: a stop in the middle of a write (a crash, a power cut, a full disk) must leave the old file whole. A temporary
/// file that such a stop leaves behind is written again from the start by the next save.
fn replace_file(path: &Path, fill: impl FnOnce(&mut std::fs::File) -> std::io::Result<()>) -> std::io::Result<()> {
    let temporary = path.with_extension("json.new");
    let mut new_file = std::fs::File::create(&temporary)?;
    fill(&mut new_file)?;
    new_file.sync_all()?;
    drop(new_file);
    std::fs::rename(&temporary, path)
}

/// Writes the settings to coms.json (not the meters). The tests do not save. Why: the rack must come back after a
/// restart.
pub(crate) fn save() {
    if cfg!(test) {
        return; // The tests do not change the saved rack.
    }
    // One save at a time, from the read of the state to the rename. Why: two POST requests at once share the temporary
    // file, and the older state must not land after the newer one.
    static SAVING: Mutex<()> = Mutex::new(());
    let _saving = lock(&SAVING);
    let coms = lock(state());
    let crosspoints: Map<String, Value> = coms.crosspoints.iter().map(|((source, destination), crosspoint)| (format!("{source}>{destination}"), json!({"on": crosspoint.on, "db": crosspoint.decibels}))).collect();
    let saved = json!({
        "layout": LAYOUT,
        // The names and the destinations of the talk groups; never the talk key (talk_groups.rs).
        "talk_groups": coms.talk_groups.saved(),
        "rx": coms.receivers, "threshold_db": coms.threshold_decibels, "level_db": coms.level_decibels, "xp": crosspoints,
        "ifb": coms.ifb.iter().map(|ifb| json!({"order": ifb.order, "depth_db": ifb.depth_decibels})).collect::<Vec<_>>(),
        "stn": coms.turrets.iter().map(|turret| json!({"mic": turret.microphone_on, "spk_db": turret.speaker_decibels, "hs_l_db": turret.headset_left_decibels, "hs_r_db": turret.headset_right_decibels, "dim_db": turret.dim_decibels})).collect::<Vec<_>>(),
    });
    drop(coms);
    let contents = serde_json::to_string_pretty(&saved).unwrap_or_default();
    if let Err(error) = replace_file(&file(), |new_file| new_file.write_all(contents.as_bytes())) {
        wbs_log::warn("coms", &format!("could not save {}: {error}", file().display()));
    }
}

/// Loads coms.json into the state, when it is there. Why: `start` calls it before the worker runs.
pub(crate) fn restore() {
    restore_from(&file(), &mut lock(state()));
}

/// Loads the saved file at `path` into `coms`. No file is a new rack. A file that cannot be read or does not parse is
/// logged, and `coms` stays as it is. Why: a user whose settings did not come back must be able to find the reason.
fn restore_from(path: &Path, coms: &mut Coms) {
    let saved = match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str::<Value>(&text).map_err(|error| error.to_string()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => Err(error.to_string()),
    };
    match saved {
        Ok(saved) => load(coms, &saved),
        Err(error) => wbs_log::warn("coms", &format!("could not read {}, the saved settings are not loaded: {error}", path.display())),
    }
}

/// Loads a saved rack into the state. Values outside their ranges are clamped.
///
/// A save from before each panel was its own endpoint has no "layout": 2. Then the turret was the far end of LINE n:
/// its microphone was the line's receive, and it heard the line's transmit. For such a save:
/// - The microphone of each turret is the receiver of its line again (wbs-coms-mic<n> carries the same voice).
/// - The turret hears what its line heard (each X>LINE n crosspoint also makes X>`STN n`).
/// - The panels (`PNL n`) start new.
///
/// `MIC ON` is never restored (user decision, COMS#4): every turret that has a saved state or a patched receiver
/// starts with `MIC OFF`, its M755 lamp green. The levels, receivers and crosspoints come back as saved. The save still
/// writes `mic` for the .WBS file and for readers.
///
/// Why: a user's old rack must load without a loss, and a hot microphone with nobody at the turret is the larger risk.
pub(crate) fn load(coms: &mut Coms, saved: &Value) {
    // A file from before the talk groups: four empty groups. No group talks after a load.
    coms.talk_groups = crate::talk_groups::TalkGroups::load(saved.get("talk_groups"));
    if let Some(Value::Object(receivers)) = saved.get("rx") {
        for (key, flow) in receivers {
            if RECEIVER_SLOTS.contains(&key.as_str()) {
                coms.receivers.insert(key.clone(), flow.as_str().unwrap_or_default().to_string());
            }
        }
    }
    if let Some(level) = saved.get("threshold_db").and_then(Value::as_f64) { coms.threshold_decibels = level.clamp(-40.0, 0.0); }
    if let Some(level) = saved.get("level_db").and_then(Value::as_f64) { coms.level_decibels = level.clamp(-20.0, 10.0); }
    if let Some(Value::Object(crosspoints)) = saved.get("xp") {
        for (key, crosspoint) in crosspoints {
            let Some((source, destination)) = key.split_once('>') else { continue };
            if SOURCES.contains(&source) && DESTINATIONS.contains(&destination) {
                let on = crosspoint.get("on").and_then(Value::as_bool).unwrap_or(false);
                let decibels = crosspoint.get("db").and_then(Value::as_f64).unwrap_or(0.0).clamp(-60.0, 10.0);
                coms.crosspoints.insert((source.into(), destination.into()), Crosspoint { on, decibels });
            }
        }
    }
    if let Some(Value::Array(ifb)) = saved.get("ifb") {
        for (index, ifb) in ifb.iter().take(IFBS).enumerate() {
            if let Some(Value::Array(order)) = ifb.get("order") {
                for (slot, saved) in order.iter().take(IFB_ORDER).enumerate() {
                    let input = saved.as_str().unwrap_or_default().to_string();
                    if ifb_input_ok(&input) { coms.ifb[index].order[slot] = input; }
                }
            } else if let Some(bus) = ifb.get("bus").and_then(Value::as_str).filter(|bus| ifb_input_ok(bus)) {
                coms.ifb[index].order = ifb_default(bus);
            }
            if let Some(depth) = ifb.get("depth_db").and_then(Value::as_f64) { coms.ifb[index].depth_decibels = depth.clamp(-40.0, 0.0); }
        }
    }
    if let Some(Value::Array(turret_list)) = saved.get("stn") {
        for (index, saved_turret) in turret_list.iter().take(LINES).enumerate() {
            let turret = &mut coms.turrets[index];
            // The saved `MIC ON` is not read: after a restart every turret microphone is OFF (COMS#4).
            turret.microphone_on = false;
            for (key, level) in [("spk_db", &mut turret.speaker_decibels), ("hs_l_db", &mut turret.headset_left_decibels), ("hs_r_db", &mut turret.headset_right_decibels)] {
                if let Some(decibels) = saved_turret.get(key).and_then(Value::as_f64) { *level = decibels.clamp(-60.0, 10.0); }
            }
            if let Some(decibels) = saved_turret.get("dim_db").and_then(Value::as_f64) { turret.dim_decibels = decibels.clamp(-60.0, 0.0); }
        }
    }
    if saved.get("layout").and_then(Value::as_u64).unwrap_or(1) < LAYOUT {
        for number in 1..=LINES {
            let (line, turret_name) = (format!("LINE{number}"), format!("STN{number}"));
            if let Some(flow) = coms.receivers.get(&format!("line{number}")).filter(|flow| !flow.is_empty()).cloned() {
                coms.receivers.entry(format!("stn{number}")).or_insert(flow);
            }
            let heard: Vec<(String, Crosspoint)> = coms.crosspoints.iter().filter(|((source, destination), crosspoint)| *destination == line && crosspoint.on && *source != turret_name).map(|((source, _), crosspoint)| (source.clone(), *crosspoint)).collect();
            for (source, crosspoint) in heard {
                coms.crosspoints.entry((source, turret_name.clone())).or_insert(crosspoint);
            }
        }
    }
    // A turret with a patched receiver also starts with `MIC OFF`, even when its save has no state for it.
    for (index, turret) in coms.turrets.iter_mut().enumerate() {
        if coms.receivers.get(&format!("stn{}", index + 1)).is_some_and(|flow| !flow.is_empty()) {
            turret.microphone_on = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gives a new empty folder for one test. Why: the tests run at the same time and must not share files.
    fn folder_for(test_name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("wbs-coms-store-{test_name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// A save that stops half way leaves the old file whole, and the next save works over what it left.
    #[test]
    fn an_interrupted_save_keeps_the_old_file() {
        let folder = folder_for("interrupted");
        let path = folder.join("coms.json");
        replace_file(&path, |new_file| new_file.write_all(b"{\"level_db\": -6.0}")).unwrap();
        let stopped = replace_file(&path, |new_file| {
            new_file.write_all(b"{\"level_")?;
            Err(std::io::Error::other("stopped in the middle of the write"))
        });
        assert!(stopped.is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{\"level_db\": -6.0}");
        replace_file(&path, |new_file| new_file.write_all(b"{}")).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{}");
        assert!(!path.with_extension("json.new").exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// A file that is cut short is logged with its path, and the rack stays as it was. No file is not a warning.
    #[test]
    fn a_file_that_does_not_parse_is_logged() {
        let folder = folder_for("parse");
        let path = folder.join("coms.json");
        let mut coms = Coms::new();
        let level_before = coms.level_decibels;
        restore_from(&path, &mut coms);
        std::fs::write(&path, "{\"level_db\": -6.0, \"xp\": {").unwrap();
        restore_from(&path, &mut coms);
        assert_eq!(coms.level_decibels, level_before);
        let log = std::fs::read_to_string(wbs_log::log_path()).unwrap();
        let warnings: Vec<&str> = log.lines().filter(|line| line.contains(&*path.to_string_lossy())).collect();
        assert_eq!(warnings.len(), 1, "one warning, for the cut file only: {warnings:?}");
        assert!(warnings[0].contains("WARN") && warnings[0].contains("could not read"));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
