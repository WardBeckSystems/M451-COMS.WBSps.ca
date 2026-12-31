// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The four talk groups: the operator talks to a set of intercom destinations with one key (XTM (Ward-Beck XTM
//! console) issue 435).
//!
//! Why a separate file: a group is a set of destinations with a name and a talk key, apart from the matrix. lib.rs
//! holds the groups in the state, engine.rs adds the group's voice to the mix, store.rs keeps the names and the
//! destinations, and plugin.rs serves GET and POST /api/coms/talk-groups.
//!
//! - A group carries the OPERATOR microphone only, through its own copy of the M451 compressor and LEVEL, without
//!   PRODUCER and without SLATE.
//! - The voice goes to each destination of each talking group, at the level of that destination's TALK crosspoint
//!   (0 decibels when it was never set). No crosspoint is changed.
//! - A destination in two talking groups gets the voice one time. Where OPERATOR TALK already reaches (the key is
//!   held and the TALK crosspoint is on), the group adds nothing.
//! - The talk key is never saved: after a restart no group talks.
//!
//! API (Application Programming Interface), JSON (JavaScript Object Notation):
//! - GET /api/coms/talk-groups: {"microphone", "patched", "groups": [{"number", "name", "destinations", "talk"}]}
//! - POST /api/coms/talk-groups: {"number": 1-4, "talk": true | false} or {"number", "name", "destinations": […]};
//!   the answer is the new state. An unknown destination, or talk on for an empty group, is an error and changes
//!   nothing. A group that is emptied stops talking.

use super::{linear_gain, Coms, DESTINATIONS, RATE};
use serde_json::{json, Map, Value};

/// The number of talk groups. Why: the TALK row has four keys.
pub const TALK_GROUPS: usize = 4;
/// The longest name of a group, in characters. Why: the key shows it in a small dot window.
pub const NAME_LENGTH: usize = 12;

/// One talk group: its name, its destinations (names of DESTINATIONS, in that order) and its talk key.
#[derive(Clone, Debug, PartialEq)]
pub struct TalkGroup {
    pub name: String,
    pub destinations: Vec<String>,
    pub talk: bool,
}

/// The four talk groups, and the places (in DESTINATIONS) that a talking group reaches, each one time.
///
/// Why `reached`: the audio thread reads a ready list. It is made again at each change, in memory that it already has.
#[derive(Clone, Debug, PartialEq)]
pub struct TalkGroups {
    groups: [TalkGroup; TALK_GROUPS],
    reached: Vec<usize>,
}

/// Gives the name of group `number` before the operator names it: TALK 1 … TALK 4.
fn default_name(number: usize) -> String {
    format!("TALK {number}")
}

impl Default for TalkGroups {
    fn default() -> Self {
        TalkGroups::new()
    }
}

impl TalkGroups {
    /// Makes four empty groups, TALK 1 to TALK 4, none talking. Why: the start, and a file from before the groups.
    pub fn new() -> TalkGroups {
        TalkGroups {
            groups: std::array::from_fn(|index| TalkGroup { name: default_name(index + 1), destinations: Vec::new(), talk: false }),
            reached: Vec::with_capacity(DESTINATIONS.len()),
        }
    }

    /// Gives the groups, 1 to 4.
    pub fn groups(&self) -> &[TalkGroup; TALK_GROUPS] {
        &self.groups
    }

    /// Tells if a group talks. Why: the group's voice is made only then, and the Tap stays awake.
    pub fn talking(&self) -> bool {
        !self.reached.is_empty()
    }

    /// Gives the places in DESTINATIONS that a talking group reaches, each one time.
    pub fn reached(&self) -> &[usize] {
        &self.reached
    }

    /// Tells if a talking group reaches `destination`. Why: the signal path of that output then has the microphone.
    pub fn reaches(&self, destination: &str) -> bool {
        self.reached.iter().any(|place| DESTINATIONS[*place] == destination)
    }

    /// Makes `reached` again from the groups. It does not allocate (the capacity is all of DESTINATIONS).
    fn refresh(&mut self) {
        self.reached.clear();
        for (place, destination) in DESTINATIONS.iter().enumerate() {
            if self.groups.iter().any(|group| group.talk && group.destinations.iter().any(|name| name == destination)) {
                self.reached.push(place);
            }
        }
    }

    /// Applies a POST body to the groups: {"number", "talk"} or {"number", "name", "destinations"} (each key but
    /// "number" may be left out). A bad value changes nothing and gives the reason.
    ///
    /// Why: the route and the tests use the same checks.
    pub fn apply(&mut self, body: &Map<String, Value>) -> Result<(), String> {
        if let Some(unknown) = body.keys().find(|key| !["number", "talk", "name", "destinations"].contains(&key.as_str())) {
            return Err(format!("{unknown} is not a key of a talk group"));
        }
        let number = body.get("number").and_then(Value::as_u64).filter(|number| (1..=TALK_GROUPS as u64).contains(number)).ok_or("number must be 1 to 4")? as usize;
        let mut group = self.groups[number - 1].clone();
        if let Some(value) = body.get("name") {
            let name = value.as_str().map(str::trim).filter(|name| name.chars().count() <= NAME_LENGTH && !name.chars().any(char::is_control)).ok_or(format!("name must be text of at most {NAME_LENGTH} characters"))?;
            group.name = if name.is_empty() { default_name(number) } else { name.to_string() };
        }
        if let Some(value) = body.get("destinations") {
            let wanted: Vec<&str> = value.as_array().and_then(|list| list.iter().map(Value::as_str).collect()).ok_or("destinations must be a list of names")?;
            if let Some(unknown) = wanted.iter().find(|name| !DESTINATIONS.contains(name)) {
                return Err(format!("{unknown} is not a destination"));
            }
            // In the order of the matrix, each one time.
            group.destinations = DESTINATIONS.iter().filter(|destination| wanted.contains(destination)).map(|destination| destination.to_string()).collect();
        }
        if let Some(value) = body.get("talk") {
            group.talk = value.as_bool().ok_or("talk must be true or false")?;
            if group.talk && group.destinations.is_empty() {
                return Err(format!("{} has no destination", group.name));
            }
        }
        // A group that is emptied stops talking.
        group.talk = group.talk && !group.destinations.is_empty();
        self.groups[number - 1] = group;
        self.refresh();
        Ok(())
    }

    /// Gives what coms.json keeps: the name and the destinations of each group, never the talk key.
    pub fn saved(&self) -> Value {
        Value::Array(self.groups.iter().map(|group| json!({"name": group.name, "destinations": group.destinations})).collect())
    }

    /// Reads the groups of coms.json (`talk_groups`). A file from before the groups, or a bad entry, gives an empty
    /// group with its first name. No group talks after a load.
    pub fn load(saved: Option<&Value>) -> TalkGroups {
        let mut groups = TalkGroups::new();
        for (index, entry) in saved.and_then(Value::as_array).into_iter().flatten().take(TALK_GROUPS).enumerate() {
            let mut body = Map::new();
            body.insert("number".into(), json!(index + 1));
            if let Some(name) = entry.get("name").and_then(Value::as_str) {
                body.insert("name".into(), json!(name.chars().take(NAME_LENGTH).collect::<String>()));
            }
            // A destination that this Tap does not have is left out; the others are kept.
            let known: Vec<&str> = entry.get("destinations").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).filter(|name| DESTINATIONS.contains(name)).collect();
            body.insert("destinations".into(), json!(known));
            let _ = groups.apply(&body);
        }
        groups
    }

    /// Gives the GET /api/coms/talk-groups reply. `microphone`: the label of the OPERATOR microphone ("" when none
    /// is picked); `patched`: one is picked.
    pub fn status(&self, microphone: &str, patched: bool) -> Value {
        let groups: Vec<Value> = self.groups.iter().enumerate().map(|(index, group)| json!({"number": index + 1, "name": group.name, "destinations": group.destinations, "talk": group.talk})).collect();
        json!({"microphone": microphone, "patched": patched, "groups": groups})
    }
}

/// The voice of the talk groups: the OPERATOR microphone through its own copy of the M451 compressor (5 to 1 over
/// the THRESHOLD, at most 30 decibels, 1 millisecond up and 1 second down) and the M451 LEVEL.
///
/// Why its own copy: the M451 compressor also hears PRODUCER, and its envelope must not move a group's voice.
pub(crate) struct GroupVoice {
    pub block: Vec<f64>,
    envelope: f64,
    attack: f64,
    release: f64,
}

impl GroupVoice {
    /// Makes the voice at rest.
    pub fn new() -> GroupVoice {
        GroupVoice { block: Vec::new(), envelope: 0.0, attack: 1.0 - (-1.0 / (0.001 * RATE as f64)).exp(), release: 1.0 - (-1.0 / (1.0 * RATE as f64)).exp() }
    }

    /// Makes `sample_count` samples of the voice from the `operator` microphone. While no group talks, the block is
    /// silence and the envelope only falls. It does not allocate once the block has its capacity.
    pub fn run(&mut self, coms: &Coms, operator: &[f64], sample_count: usize) {
        self.block.clear();
        self.block.resize(sample_count, 0.0);
        if !coms.talk_groups.talking() {
            self.envelope *= (1.0 - self.release).powi(sample_count as i32);
            return;
        }
        let (threshold, level) = (coms.threshold_decibels, linear_gain(coms.level_decibels));
        for (output, sample) in self.block.iter_mut().zip(operator.iter()) {
            let magnitude = sample.abs();
            self.envelope += (magnitude - self.envelope) * if magnitude > self.envelope { self.attack } else { self.release };
            let over = 20.0 * self.envelope.max(1e-9).log10() - threshold;
            let reduction = if over > 0.0 { (over * (1.0 - 1.0 / 5.0)).min(30.0) } else { 0.0 };
            *output = sample * linear_gain(-reduction) * level;
        }
    }
}

/// Adds the voice of the talk groups to the mix of each destination that a talking group reaches, at the level of
/// its TALK crosspoint. `mix` has one block for each of DESTINATIONS. It allocates nothing.
///
/// Why: engine.rs `mix_into` calls it before the party line is copied, so PARTY and the IFBs (Interruptible
/// Foldbacks) take a group's voice as they take TALK.
pub(crate) fn add_to_mix(coms: &Coms, voice: &[f64], mix: &mut [Vec<f64>]) {
    let reached = coms.talk_groups.reached();
    if reached.is_empty() || voice.iter().all(|sample| *sample == 0.0) {
        return;
    }
    // The send of each reached destination, in decibels. None: not reached, or OPERATOR TALK is already there.
    let mut sends: [Option<f64>; DESTINATIONS.len()] = [None; DESTINATIONS.len()];
    for place in reached {
        sends[*place] = Some(0.0);
    }
    for ((_, destination), crosspoint) in coms.crosspoints.iter().filter(|((source, _), _)| source == "TALK") {
        let Some(place) = DESTINATIONS.iter().position(|other| other == destination) else { continue };
        if sends[place].is_some() {
            sends[place] = if crosspoint.on && coms.operator_talk { None } else { Some(crosspoint.decibels) };
        }
    }
    for (block, decibels) in mix.iter_mut().zip(sends.iter()).filter_map(|(block, send)| send.map(|decibels| (block, decibels))) {
        let gain = linear_gain(decibels);
        for (output, sample) in block.iter_mut().zip(voice.iter()) {
            *output += gain * sample;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Crosspoint;

    /// Gives a POST body from its text.
    fn body(text: &str) -> Map<String, Value> {
        serde_json::from_str(text).unwrap()
    }

    /// Gives the state of the rack with group 1 on TB1 and PNL3, and group 2 on PNL3 and IFB2.
    fn rack() -> Coms {
        let mut coms = Coms::new();
        coms.talk_groups.apply(&body(r#"{"number":1,"name":"CREW","destinations":["PNL3","TB1"]}"#)).unwrap();
        coms.talk_groups.apply(&body(r#"{"number":2,"destinations":["PNL3","IFB2"]}"#)).unwrap();
        coms
    }

    /// Mixes one block of the matrix with a voice of 0.5 and silence on each source. Gives the first sample of each
    /// destination by name.
    fn heard(coms: &Coms) -> std::collections::BTreeMap<&'static str, f64> {
        let (voice, silent) = (vec![0.5; 8], vec![0.0; 8]);
        let (mut mix, mut party) = (Vec::new(), Vec::new());
        crate::engine::mix_into(coms, &|_| silent.as_slice(), &|_| None, &voice, 8, &mut mix, &mut party);
        DESTINATIONS.iter().zip(mix.iter()).map(|(destination, block)| (*destination, block[0])).collect()
    }

    #[test]
    fn a_group_is_set_checked_and_listed_in_the_order_of_the_matrix() {
        let mut coms = rack();
        let groups = coms.talk_groups.groups();
        assert_eq!((groups[0].name.as_str(), &groups[0].destinations), ("CREW", &vec!["TB1".to_string(), "PNL3".to_string()]));
        assert_eq!(groups[1].name, "TALK 2");
        let before = coms.talk_groups.clone();
        for (bad, reason) in [
            (r#"{"number":5,"talk":true}"#, "number must be 1 to 4"),
            (r#"{"number":1,"destinations":["TB1","NOWHERE"]}"#, "NOWHERE is not a destination"),
            (r#"{"number":3,"talk":true}"#, "TALK 3 has no destination"),
            (r#"{"number":1,"name":"A NAME THAT IS TOO LONG"}"#, "name must be text of at most 12 characters"),
            (r#"{"number":1,"talk":"yes"}"#, "talk must be true or false"),
            (r#"{"number":1,"level":3}"#, "level is not a key of a talk group"),
        ] {
            assert_eq!(coms.talk_groups.apply(&body(bad)), Err(reason.to_string()), "{bad}");
            assert_eq!(coms.talk_groups, before, "{bad} changed nothing");
        }
        // Emptying a group ends its talk.
        coms.talk_groups.apply(&body(r#"{"number":1,"talk":true}"#)).unwrap();
        assert!(coms.talk_groups.talking());
        coms.talk_groups.apply(&body(r#"{"number":1,"destinations":[]}"#)).unwrap();
        assert!(!coms.talk_groups.groups()[0].talk && !coms.talk_groups.talking());
    }

    #[test]
    fn one_press_talks_to_all_of_a_group_and_to_nothing_else() {
        let mut coms = rack();
        assert!(heard(&coms).values().all(|sample| *sample == 0.0), "no group talks: silence");
        coms.talk_groups.apply(&body(r#"{"number":1,"talk":true}"#)).unwrap();
        let mix = heard(&coms);
        let reached: Vec<&str> = mix.iter().filter(|(_, sample)| **sample != 0.0).map(|(destination, _)| *destination).collect();
        assert_eq!(reached, ["PNL3", "TB1"], "only the destinations of the group");
        assert_eq!(mix["TB1"], 0.5, "at the level of the TALK crosspoint: 0 decibels when never set");
        assert!(coms.crosspoints.iter().all(|((source, _), _)| source != "TALK"), "no crosspoint is changed");
    }

    #[test]
    fn two_groups_give_the_voice_one_time_at_the_level_of_the_talk_crosspoint() {
        let mut coms = rack();
        coms.crosspoints.insert(("TALK".into(), "PNL3".into()), Crosspoint { on: false, decibels: -6.0 });
        for number in [1, 2] {
            coms.talk_groups.apply(&body(&format!(r#"{{"number":{number},"talk":true}}"#))).unwrap();
        }
        let mix = heard(&coms);
        assert!((mix["PNL3"] - 0.5 * linear_gain(-6.0)).abs() < 1e-12, "in both groups: one time, at −6 decibels");
        assert_eq!((mix["TB1"], mix["IFB2"]), (0.5, 0.5));
        assert_eq!(coms.talk_groups.reached().len(), 3);
        // One key let go: the other group still talks.
        coms.talk_groups.apply(&body(r#"{"number":1,"talk":false}"#)).unwrap();
        let mix = heard(&coms);
        assert_eq!((mix["TB1"], mix["IFB2"] != 0.0, mix["PNL3"] != 0.0), (0.0, true, true));
    }

    #[test]
    fn where_operator_talk_already_reaches_the_group_adds_nothing() {
        let mut coms = rack();
        coms.crosspoints.insert(("TALK".into(), "TB1".into()), Crosspoint { on: true, decibels: 0.0 });
        coms.talk_groups.apply(&body(r#"{"number":1,"talk":true}"#)).unwrap();
        assert_eq!(heard(&coms)["TB1"], 0.5, "the TALK key is not held: the group gives the voice");
        coms.operator_talk = true;
        let mix = heard(&coms);
        // The TALK source is silence in `heard`, so TB1 has only what the group adds: nothing.
        assert_eq!((mix["TB1"], mix["PNL3"]), (0.0, 0.5));
    }

    #[test]
    fn the_party_line_takes_a_group_as_it_takes_talk() {
        let mut coms = Coms::new();
        coms.crosspoints.insert(("PNL2".into(), "PARTY".into()), Crosspoint { on: true, decibels: 0.0 });
        coms.talk_groups.apply(&body(r#"{"number":4,"destinations":["PARTY"],"talk":true}"#)).unwrap();
        let mix = heard(&coms);
        assert_eq!((mix["PARTY"], mix["PNL2"], mix["PNL1"]), (0.5, 0.5, 0.0), "a panel on the party line hears the group");
    }

    #[test]
    fn the_voice_is_the_operator_only_and_the_mix_does_not_allocate() {
        let mut coms = rack();
        let mut voice = GroupVoice::new();
        let operator = vec![0.01; 480];
        voice.run(&coms, &operator, 480);
        assert!(voice.block.iter().all(|sample| *sample == 0.0), "no group talks: silence");
        coms.talk_groups.apply(&body(r#"{"number":1,"talk":true}"#)).unwrap();
        coms.level_decibels = -6.0;
        voice.run(&coms, &operator, 480);
        assert!((voice.block[100] - 0.01 * linear_gain(-6.0)).abs() < 1e-9, "under the threshold: the microphone at LEVEL");
        // The audio thread: the ready list and the blocks keep their memory from pass to pass.
        let capacity = (coms.talk_groups.reached.capacity(), voice.block.capacity());
        coms.talk_groups.apply(&body(r#"{"number":2,"talk":true}"#)).unwrap();
        voice.run(&coms, &operator, 480);
        assert_eq!((coms.talk_groups.reached.capacity(), voice.block.capacity()), capacity);
    }

    #[test]
    fn the_groups_are_kept_and_the_talk_key_is_not() {
        let mut coms = rack();
        coms.talk_groups.apply(&body(r#"{"number":1,"talk":true}"#)).unwrap();
        let saved = coms.talk_groups.saved();
        assert!(saved[0].get("talk").is_none(), "the talk key is never saved");
        let loaded = TalkGroups::load(Some(&saved));
        assert_eq!(loaded.groups()[0], TalkGroup { name: "CREW".into(), destinations: vec!["TB1".into(), "PNL3".into()], talk: false });
        assert!(!loaded.talking());
        // A file from before the groups, and a file with a destination that this Tap does not have.
        assert_eq!(TalkGroups::load(None), TalkGroups::new());
        let odd = json!([{"name": "OLD", "destinations": ["TB2", "GONE9"], "talk": true}]);
        let loaded = TalkGroups::load(Some(&odd));
        assert_eq!((loaded.groups()[0].destinations.clone(), loaded.groups()[0].talk, loaded.groups()[3].name.as_str()), (vec!["TB2".to_string()], false, "TALK 4"));
    }

    #[test]
    fn the_status_names_the_microphone() {
        let coms = rack();
        let reply = coms.talk_groups.status("CONTROL ROOM", true);
        assert_eq!((reply["microphone"].clone(), reply["patched"].clone(), reply["groups"].as_array().unwrap().len()), (json!("CONTROL ROOM"), json!(true), 4));
        assert_eq!(reply["groups"][0], json!({"number": 1, "name": "CREW", "destinations": ["TB1", "PNL3"], "talk": false}));
    }
}
