// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Who talks to whom now: GET /api/coms/talk → {"stn3": {"flow": "wbs-coms-mic3", "to": ["stn2", "pnl1"]}}.
//!
//! An entry is a line, a panel or a turret with a talk crosspoint on (a turret: with its microphone open too). `flow` is its
//! voice ("" when no microphone is patched to it). `to` has each destination, in small letters; PARTY gives each member of the
//! party bus, less the talker. `air` (a turret): its `MIC` is ON, so its words are on the air. Such a turret is here also
//! when it talks to nobody on the matrix (`to` is then empty). TALKBACK alone is not on the air.
//!
//! The C303 of each turret (Captioner.WBSps.ca) writes down what is in here.
//!
//! Why: the user asked for it (user, 2026-12-16: "when their microphone is open and they talk to that person their intercom
//! chat and whisper voice to text goes with it"). The captioner and the ANC (Ancillary data) receivers (ANC.WBSps.ca) read it some times
//! a second; the whole state (/api/coms) is 85 kilobytes.

use crate::{flow_id, panel, Coms};
use serde_json::{json, Map, Value};

/// Gives the talkers of the state `g`. Why: the route, and the tests.
pub(crate) fn talking(coms: &Coms) -> Value {
    let on = |source: &str, destination: &str| coms.crosspoint(source, destination).on;
    let members: Vec<&str> = crate::SOURCES.iter().copied().filter(|source| panel(source).is_some() && on(source, "PARTY")).collect();
    let mut out = Map::new();
    for source in crate::SOURCES {
        let Some((kind, number)) = panel(source) else { continue };
        let turret = kind == "STN";
        if turret && !coms.turrets[number - 1].open() {
            continue;
        }
        let mut to: Vec<String> = Vec::new();
        for destination in crate::DESTINATIONS.iter().copied().filter(|destination| *destination != source && on(source, destination)) {
            let one = [destination];
            for destination in if destination == "PARTY" { members.as_slice() } else { &one[..] } {
                let destination = destination.to_ascii_lowercase();
                if *destination != source.to_ascii_lowercase() && !to.contains(&destination) {
                    to.push(destination);
                }
            }
        }
        let air = turret && coms.turrets[number - 1].microphone_on;
        if to.is_empty() && !air {
            continue;
        }
        let slot = source.to_ascii_lowercase();
        let receiver = coms.receivers.get(&slot).cloned().unwrap_or_default();
        // A turret's voice is gated by its keys; a line or a panel is what it receives.
        let flow = if turret && !receiver.is_empty() { flow_id(&format!("mic{number}")) } else { receiver };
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
    fn a_turret_talks_while_its_microphone_is_open_and_the_party_is_its_members() {
        let mut coms = Coms::new();
        coms.crosspoints.clear();
        let on = |coms: &mut Coms, source: &str, destination: &str| { coms.crosspoints.insert((source.into(), destination.into()), Crosspoint { on: true, decibels: 0.0 }); };
        on(&mut coms, "STN3", "STN2");
        on(&mut coms, "STN3", "PARTY");
        on(&mut coms, "STN2", "PARTY");
        on(&mut coms, "PNL1", "PARTY");
        on(&mut coms, "PNL4", "TB2");
        on(&mut coms, "TALK", "STN3");
        coms.receivers.insert("stn3".into(), "wbs-x".into());
        coms.receivers.insert("pnl4".into(), "wbs-y".into());
        for turret in coms.turrets.iter_mut() {
            (turret.microphone_on, turret.talkback) = (false, false);
        }
        let talkers = talking(&coms);
        assert!(talkers["stn3"].is_null(), "the mic is shut");
        assert_eq!(talkers["pnl1"], json!({"flow": "", "to": ["stn2", "stn3"]}), "no mic patched; the party less the talker");
        assert_eq!(talkers["pnl4"], json!({"flow": "wbs-y", "to": ["tb2"]}));
        coms.turrets[2].talkback = true;
        let talkers = talking(&coms);
        assert_eq!(talkers["stn3"]["flow"], json!("wbs-coms-mic3"));
        assert_eq!(talkers["stn3"]["to"], json!(["stn2", "pnl1"]), "each person once");
        assert_eq!(talkers["stn3"]["air"], json!(false), "TALKBACK is not on the air");
        // `MIC ON` and no crosspoint: on the air, to nobody in the intercom.
        coms.crosspoints.retain(|(source, _), _| source != "STN3");
        assert!(talking(&coms)["stn3"].is_null());
        coms.turrets[2].microphone_on = true;
        let talkers = talking(&coms);
        assert_eq!(talkers["stn3"], json!({"flow": "wbs-coms-mic3", "to": [], "air": true}));
        assert!(talkers.get("talk").is_none(), "the M451's own mics are no panel");
    }
}
