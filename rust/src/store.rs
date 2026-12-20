// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The settings of the COMS rack in coms.json beside the log: save, restore and the load of old layouts.
//!
//! Why a separate file: the store is one job. lib.rs calls `save` after each POST, and engine.rs calls `restore` at
//! the start.

use crate::{ifb_default, ifb_input_ok, state, Coms, Crosspoint, DESTS, IFBS, IFB_ORDER, LINES, RECEIVER_SLOTS, SOURCES};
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
    let g = lock(state());
    let xp: Map<String, Value> = g.crosspoints.iter().map(|((s, d), x)| (format!("{s}>{d}"), json!({"on": x.on, "db": x.decibels}))).collect();
    let v = json!({
        "layout": LAYOUT,
        "rx": g.receivers, "threshold_db": g.threshold_decibels, "level_db": g.level_decibels, "xp": xp,
        "ifb": g.ifb.iter().map(|f| json!({"order": f.order, "depth_db": f.depth_decibels})).collect::<Vec<_>>(),
        "stn": g.turrets.iter().map(|t| json!({"mic": t.microphone_on, "spk_db": t.speaker_decibels, "hs_l_db": t.headset_left_decibels, "hs_r_db": t.headset_right_decibels, "dim_db": t.dim_decibels})).collect::<Vec<_>>(),
    });
    drop(g);
    if let Err(e) = std::fs::write(file(), serde_json::to_string_pretty(&v).unwrap_or_default()) {
        wbs_log::warn("coms", &format!("could not save {}: {e}", file().display()));
    }
}

/// Loads coms.json into the state, when it is there. Why: `start` calls it before the worker runs.
pub(crate) fn restore() {
    let Ok(text) = std::fs::read_to_string(file()) else { return };
    let Ok(v) = serde_json::from_str::<Value>(&text) else { return };
    load(&mut lock(state()), &v);
}

/// Loads a saved rack into the state. Values outside their ranges are clamped.
///
/// A save from before each panel was its own endpoint has no "layout": 2. Then the turret was the far end of LINE n:
/// its mic was the line's receive, and it heard the line's transmit. For such a save:
/// - The mic of each turret is the receiver of its line again (wbs-coms-mic<n> carries the same voice).
/// - The turret hears what its line heard (each X>LINE n crosspoint also makes X>STN n).
/// - The panels (PNL n) start new.
///
/// MIC ON is never restored (user decision, COMS#4): every turret that has a saved state or a patched receiver
/// starts with MIC OFF, its M755 lamp green. The levels, receivers and crosspoints come back as saved. The save still
/// writes `mic` for the .WBS file and for readers.
///
/// Why: a user's old rack must load without a loss, and a hot mic with nobody at the turret is the larger risk.
pub(crate) fn load(g: &mut Coms, v: &Value) {
    if let Some(Value::Object(rx)) = v.get("rx") {
        for (k, f) in rx {
            if RECEIVER_SLOTS.contains(&k.as_str()) {
                g.receivers.insert(k.clone(), f.as_str().unwrap_or_default().to_string());
            }
        }
    }
    if let Some(t) = v.get("threshold_db").and_then(Value::as_f64) { g.threshold_decibels = t.clamp(-40.0, 0.0); }
    if let Some(t) = v.get("level_db").and_then(Value::as_f64) { g.level_decibels = t.clamp(-20.0, 10.0); }
    if let Some(Value::Object(xp)) = v.get("xp") {
        for (k, x) in xp {
            let Some((s, d)) = k.split_once('>') else { continue };
            if SOURCES.contains(&s) && DESTS.contains(&d) {
                let on = x.get("on").and_then(Value::as_bool).unwrap_or(false);
                let db = x.get("db").and_then(Value::as_f64).unwrap_or(0.0).clamp(-60.0, 10.0);
                g.crosspoints.insert((s.into(), d.into()), Crosspoint { on, decibels: db });
            }
        }
    }
    if let Some(Value::Array(ifb)) = v.get("ifb") {
        for (i, f) in ifb.iter().take(IFBS).enumerate() {
            if let Some(Value::Array(o)) = f.get("order") {
                for (j, v) in o.iter().take(IFB_ORDER).enumerate() {
                    let s = v.as_str().unwrap_or_default().to_string();
                    if ifb_input_ok(&s) { g.ifb[i].order[j] = s; }
                }
            } else if let Some(b) = f.get("bus").and_then(Value::as_str).filter(|b| ifb_input_ok(b)) {
                g.ifb[i].order = ifb_default(b);
            }
            if let Some(d) = f.get("depth_db").and_then(Value::as_f64) { g.ifb[i].depth_decibels = d.clamp(-40.0, 0.0); }
        }
    }
    if let Some(Value::Array(st)) = v.get("stn") {
        for (i, t) in st.iter().take(LINES).enumerate() {
            let s = &mut g.turrets[i];
            // The saved MIC ON is not read: after a restart every turret mic is OFF (COMS#4).
            s.microphone_on = false;
            for (k, x) in [("spk_db", &mut s.speaker_decibels), ("hs_l_db", &mut s.headset_left_decibels), ("hs_r_db", &mut s.headset_right_decibels)] {
                if let Some(d) = t.get(k).and_then(Value::as_f64) { *x = d.clamp(-60.0, 10.0); }
            }
            if let Some(d) = t.get("dim_db").and_then(Value::as_f64) { s.dim_decibels = d.clamp(-60.0, 0.0); }
        }
    }
    if v.get("layout").and_then(Value::as_u64).unwrap_or(1) < LAYOUT {
        for i in 1..=LINES {
            let (line, stn) = (format!("LINE{i}"), format!("STN{i}"));
            if let Some(f) = g.receivers.get(&format!("line{i}")).filter(|f| !f.is_empty()).cloned() {
                g.receivers.entry(format!("stn{i}")).or_insert(f);
            }
            let heard: Vec<(String, Crosspoint)> = g.crosspoints.iter().filter(|((s, d), x)| *d == line && x.on && *s != stn).map(|((s, _), x)| (s.clone(), *x)).collect();
            for (s, x) in heard {
                g.crosspoints.entry((s, stn.clone())).or_insert(x);
            }
        }
    }
    // A turret with a patched receiver also starts with MIC OFF, even when its save has no state for it.
    for (i, s) in g.turrets.iter_mut().enumerate() {
        if g.receivers.get(&format!("stn{}", i + 1)).is_some_and(|f| !f.is_empty()) {
            s.microphone_on = false;
        }
    }
}
