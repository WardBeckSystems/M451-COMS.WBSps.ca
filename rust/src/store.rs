// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The settings of the COMS rack in coms.json beside the log: save, restore and the load of old layouts.
//!
//! Why a separate file: the store is one job. lib.rs calls `save` after each POST, and engine.rs calls `restore` at
//! the start.

use crate::{ifb_default, ifb_input_ok, state, Coms, Crosspoint, DESTINATIONS, IFBS, IFB_ORDER, LINES, RECEIVER_SLOTS, SOURCES};
use serde_json::{json, Map, Value};
use std::path::PathBuf;
use wbs_rackio::lock;

/// The layout version of coms.json: 2 since each panel is its own endpoint. Why: `load` maps an older save.
pub(crate) const LAYOUT: u64 = 2;

/// Gives the path of coms.json (beside the log). Why: save and restore use the same file.
fn file() -> PathBuf {
    wbs_log::log_path().with_file_name("coms.json")
}

/// Writes the settings to coms.json (not the meters). The tests do not save. Why: the rack must come back after a
/// restart.
pub(crate) fn save() {
    if cfg!(test) {
        return; // The tests do not change the saved rack.
    }
    let coms = lock(state());
    let crosspoints: Map<String, Value> = coms.crosspoints.iter().map(|((source, destination), crosspoint)| (format!("{source}>{destination}"), json!({"on": crosspoint.on, "db": crosspoint.decibels}))).collect();
    let saved = json!({
        "layout": LAYOUT,
        "rx": coms.receivers, "threshold_db": coms.threshold_decibels, "level_db": coms.level_decibels, "xp": crosspoints,
        "ifb": coms.ifb.iter().map(|ifb| json!({"order": ifb.order, "depth_db": ifb.depth_decibels})).collect::<Vec<_>>(),
        "stn": coms.turrets.iter().map(|turret| json!({"mic": turret.microphone_on, "spk_db": turret.speaker_decibels, "hs_l_db": turret.headset_left_decibels, "hs_r_db": turret.headset_right_decibels, "dim_db": turret.dim_decibels})).collect::<Vec<_>>(),
    });
    drop(coms);
    if let Err(error) = std::fs::write(file(), serde_json::to_string_pretty(&saved).unwrap_or_default()) {
        wbs_log::warn("coms", &format!("could not save {}: {error}", file().display()));
    }
}

/// Loads coms.json into the state, when it is there. Why: `start` calls it before the worker runs.
pub(crate) fn restore() {
    let Ok(text) = std::fs::read_to_string(file()) else { return };
    let Ok(saved) = serde_json::from_str::<Value>(&text) else { return };
    load(&mut lock(state()), &saved);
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
