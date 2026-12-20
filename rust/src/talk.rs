// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Who talks to whom now: GET /api/coms/talk → {"stn3": {"flow": "wbs-coms-mic3", "to": ["stn2", "pnl1"]}}.
//!
//! An entry is a line, a panel or a turret with a talk crosspoint on (a turret: with its mic open too). `flow` is its
//! voice ("" when no mic is patched to it). `to` has each destination, in small letters; PARTY gives each member of the
//! party bus, less the talker. `air` (a turret): its MIC is ON, so its words are on the air. Such a turret is here also
//! when it talks to nobody on the matrix (`to` is then empty). TALKBACK alone is not on the air.
//!
//! The C303 of each turret (Captioner.WBSps.ca) writes down what is in here.
//!
//! Why: the user asked for it (user, 2026-12-16: "when their mic is open and they talk to that person their intercom
//! chat and whisper voice to text goes with it"). The captioner and the ANC receivers (ANC.WBSps.ca) read it some times
//! a second; the whole state (/api/coms) is 85 kB.

use crate::{flow_id, panel, Coms};
use serde_json::{json, Map, Value};

/// Gives the talkers of the state `g`. Why: the route, and the tests.
pub(crate) fn talking(g: &Coms) -> Value {
    let on = |s: &str, d: &str| g.crosspoint(s, d).on;
    let members: Vec<&str> = crate::SOURCES.iter().copied().filter(|s| panel(s).is_some() && on(s, "PARTY")).collect();
    let mut out = Map::new();
    for s in crate::SOURCES {
        let Some((kind, n)) = panel(s) else { continue };
        let turret = kind == "STN";
        if turret && !g.turrets[n - 1].open() {
            continue;
        }
        let mut to: Vec<String> = Vec::new();
        for d in crate::DESTS.iter().copied().filter(|d| *d != s && on(s, d)) {
            let one = [d];
            for d in if d == "PARTY" { members.as_slice() } else { &one[..] } {
                let d = d.to_ascii_lowercase();
                if *d != s.to_ascii_lowercase() && !to.contains(&d) {
                    to.push(d);
                }
            }
        }
        let air = turret && g.turrets[n - 1].microphone_on;
        if to.is_empty() && !air {
            continue;
        }
        let slot = s.to_ascii_lowercase();
        let rx = g.receivers.get(&slot).cloned().unwrap_or_default();
        // A turret's voice is gated by its keys; a line or a panel is what it receives.
        let flow = if turret && !rx.is_empty() { flow_id(&format!("mic{n}")) } else { rx };
        let mut one = json!({"flow": flow, "to": to});
        if turret {
            one["air"] = air.into();
        }
        out.insert(slot, one);
    }
    Value::Object(out)
}

/// Tests who talks to whom. Why: the text of a talk goes to these people and to nobody else.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Crosspoint;

    #[test]
    fn a_turret_talks_while_its_mic_is_open_and_the_party_is_its_members() {
        let mut g = Coms::new();
        g.crosspoints.clear();
        let on = |g: &mut Coms, s: &str, d: &str| { g.crosspoints.insert((s.into(), d.into()), Crosspoint { on: true, decibels: 0.0 }); };
        on(&mut g, "STN3", "STN2");
        on(&mut g, "STN3", "PARTY");
        on(&mut g, "STN2", "PARTY");
        on(&mut g, "PNL1", "PARTY");
        on(&mut g, "PNL4", "TB2");
        on(&mut g, "TALK", "STN3");
        g.receivers.insert("stn3".into(), "wbs-x".into());
        g.receivers.insert("pnl4".into(), "wbs-y".into());
        for t in g.turrets.iter_mut() {
            (t.microphone_on, t.talkback) = (false, false);
        }
        let v = talking(&g);
        assert!(v["stn3"].is_null(), "the mic is shut");
        assert_eq!(v["pnl1"], json!({"flow": "", "to": ["stn2", "stn3"]}), "no mic patched; the party less the talker");
        assert_eq!(v["pnl4"], json!({"flow": "wbs-y", "to": ["tb2"]}));
        g.turrets[2].talkback = true;
        let v = talking(&g);
        assert_eq!(v["stn3"]["flow"], json!("wbs-coms-mic3"));
        assert_eq!(v["stn3"]["to"], json!(["stn2", "pnl1"]), "each person once");
        assert_eq!(v["stn3"]["air"], json!(false), "TALKBACK is not on the air");
        // MIC ON and no crosspoint: on the air, to nobody in the intercom.
        g.crosspoints.retain(|(s, _), _| s != "STN3");
        assert!(talking(&g)["stn3"].is_null());
        g.turrets[2].microphone_on = true;
        let v = talking(&g);
        assert_eq!(v["stn3"], json!({"flow": "wbs-coms-mic3", "to": [], "air": true}));
        assert!(v.get("talk").is_none(), "the M451's own mics are no panel");
    }
}
