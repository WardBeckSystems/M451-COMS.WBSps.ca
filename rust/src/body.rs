// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The typed POST /api/coms body and its parse (XTM.WBSps.ca#22: one typed state schema for the faces and the crates).
//!
//! Why: the faces (web/coms.ts `set`) send this body. Its JSON (JavaScript Object Notation) Schema (`schema/coms-post.schema.json`, written by the
//! test `post_schema_is_current`) gives the faces their TypeScript type (XTM (Ward-Beck XTM console) tools/gen-types.mjs → web/api-types.ts),
//! so a key renamed here fails `npx tsc --noEmit` in the XTM.
//!
//! `parse` reads a body as loosely as `post` read it before: a switch takes any value (`wbs_values::is_switched_on`), a level
//! is clamped to its range, names are trimmed and in capitals. The schema gives the strict form that the faces send.
//! The test `typed_body_parses_back` sends a typed body through `parse`, so a key of the schema that `parse` does not
//! read fails it. A body can change several things at once; `post` now checks all of it before it changes anything.
//!
//! The names of the structs are the names of the TypeScript types.

use crate::{ifb_input_ok, DESTINATIONS, IFBS, IFB_ORDER, LINES, RECEIVER_SLOTS, SOURCES};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// A change to one crosspoint of the MATRIX. Why: each key of the M451, the turrets and the matrix sends one.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
#[schemars(rename = "XpSet")]
pub struct CrosspointSet {
    /// The source (TALK, PROGRAM, LINE1 …), in capitals.
    #[serde(rename = "src")]
    pub source: String,
    /// The destination (TB1 … TB4, PARTY, LINE1 …), in capitals. Not the source.
    #[serde(rename = "dst")]
    pub destination: String,
    /// On or off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    /// The level, decibels (−60 … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "db")]
    #[schemars(description = "The level, dB (−60 … +10).")]
    pub decibels: Option<f64>,
}

/// A change to one IFB (Interruptible Foldback). Why: the IFB face sends its interrupt order and depth.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
#[schemars(description = "A change to one IFB. Why: the IFB face sends its interrupt order and depth.")]
pub struct IfbSet {
    /// The IFB number, 1 … 8.
    #[serde(rename = "n")]
    pub number: usize,
    /// The whole interrupt order, first wins (up to 5; the rest are empty). Each is TB1 … TB4, PARTY, a source or "".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<Vec<String>>,
    /// The interrupt slot that `input` sets, 1 … 5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slot: Option<usize>,
    /// The input of interrupt `slot`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    /// The first interrupt (the older form of `slot` 1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bus: Option<String>,
    /// The depth of the program under the interrupt, decibels (−40 … 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "depth_db")]
    #[schemars(description = "The depth of the program under the interrupt, dB (−40 … 0).")]
    pub depth_decibels: Option<f64>,
}

/// A change to one turret (M7886 station). Why: the turret keys and knobs send it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
#[schemars(rename = "StnSet")]
pub struct TurretSet {
    /// The turret number, 1 … 8.
    #[serde(rename = "n")]
    pub number: usize,
    /// The `MIC` key.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "mic")]
    #[schemars(description = "The MIC key.")]
    pub microphone: Option<bool>,
    /// The TALKBACK key (momentary).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub talkback: Option<bool>,
    /// The FLICK key of the M755 TALLY beside it (held): its lamp blinks on each console.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flick: Option<bool>,
    /// The speaker level, decibels (−60 … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "spk_db")]
    #[schemars(description = "The speaker level, dB (−60 … +10).")]
    pub speaker_decibels: Option<f64>,
    /// The headset left level, decibels (−60 … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "hs_l_db")]
    #[schemars(description = "The headset left level, dB (−60 … +10).")]
    pub headset_left_decibels: Option<f64>,
    /// The headset right level, decibels (−60 … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "hs_r_db")]
    #[schemars(description = "The headset right level, dB (−60 … +10).")]
    pub headset_right_decibels: Option<f64>,
    /// The DIM of the speaker while the microphone is open, decibels (−60 … 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "dim_db")]
    #[schemars(description = "The DIM of the speaker while the mic is open, dB (−60 … 0).")]
    pub dim_decibels: Option<f64>,
}

/// The NDI (Network Device Interface) LINE preset of one coms line (ndi_line.rs, NDI.WBSps.ca#6). Why: the NDI key on the M7887 sends it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
#[schemars(description = "The NDI LINE preset of one coms line (ndi_line.rs, NDI.WBSps.ca#6). Why: the NDI key on the M7887 sends it.")]
pub struct NdiLineSet {
    /// The line number, 1 … 8 (NDI has 4 transmitters, so 1 … 4 work).
    #[serde(rename = "n")]
    pub number: usize,
    /// On: the line out on NDI `TX n` and its receiver NDI `RX n`. Off: what the preset set goes.
    #[schemars(description = "On: the line out on NDI TX n and its receiver NDI RX n. Off: what the preset set goes.")]
    pub on: bool,
    /// The NDI source that NDI `RX n` takes ("<MACHINE> (<NAME>)"). Not sent: `RX n` keeps its source.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(description = "The NDI source that NDI RX n takes (\"<MACHINE> (<NAME>)\"). Not sent: RX n keeps its source.")]
    pub source: Option<String>,
}

/// The POST /api/coms body: each key that is there changes. Why: the faces send one change at a time, the parameters
/// and scripts may send several.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct ComsPost {
    /// Receiver slot → flow ("" for none). A slot is one of `rx_slots`. A COMS output cannot be taken (feedback).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "rx")]
    pub receivers: Option<BTreeMap<String, String>>,
    /// The OPERATOR TALK key of the M451.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "op_talk")]
    pub operator_talk: Option<bool>,
    /// The PRODUCER TALK key of the M451.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "prod_talk")]
    pub producer_talk: Option<bool>,
    /// The SLATE key (a tone on the talk).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slate: Option<bool>,
    /// The threshold of the talk compressor, decibels (−40 … 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "threshold_db")]
    #[schemars(description = "The threshold of the talk compressor, dB (−40 … 0).")]
    pub threshold_decibels: Option<f64>,
    /// The talk level, decibels (−20 … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "level_db")]
    #[schemars(description = "The talk level, dB (−20 … +10).")]
    pub level_decibels: Option<f64>,
    /// One crosspoint of the MATRIX.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "xp")]
    pub crosspoint: Option<CrosspointSet>,
    /// The ALL key of the M451: TALK to TB1 … TB4 and PARTY at once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<bool>,
    /// One IFB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ifb: Option<IfbSet>,
    /// One turret and its M755.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "stn")]
    pub turret: Option<TurretSet>,
    /// One line on or off NDI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ndi_line: Option<NdiLineSet>,
}

/// Reads a number from a POST field and clamps it to lowest … highest. Why: each level field of POST.
fn level(value: &Value, lowest: f64, highest: f64, what: &str) -> Result<f64, String> {
    value.as_f64().map(|number| number.clamp(lowest, highest)).ok_or(format!("{what} must be a number"))
}

/// Reads the optional level `key` of `object`. Why: most keys of a body are levels.
fn level_at(object: &Map<String, Value>, key: &str, lowest: f64, highest: f64) -> Result<Option<f64>, String> {
    object.get(key).map(|value| level(value, lowest, highest, key)).transpose()
}

/// Reads the optional switch `key` of `object`. Why: a switch takes any value (truthy), as the parameters send it.
fn switch(object: &Map<String, Value>, key: &str) -> Option<bool> {
    object.get(key).map(wbs_values::is_switched_on)
}

/// Reads number `key` of `object`, 1 … `maximum`, or gives error `message`. Why: ifb.n, ifb.slot and stn.n.
fn index(object: &Map<String, Value>, key: &str, maximum: usize, message: String) -> Result<usize, String> {
    object.get(key).and_then(Value::as_u64).filter(|number| (1..=maximum as u64).contains(number)).map(|number| number as usize).ok_or(message)
}

/// Reads an IFB interrupt input: trimmed, in capitals, TB1 … TB4, PARTY, a source or "". Why: order, input and bus.
fn ifb_input(value: &Value) -> Result<String, String> {
    let input = value.as_str().unwrap_or_default().trim().to_ascii_uppercase();
    if ifb_input_ok(&input) {
        Ok(input)
    } else {
        Err(format!("an IFB input is TB1 … TB4, PARTY or a source ({}), or empty", SOURCES.join(", ")))
    }
}

/// Reads a POST /api/coms body into its typed form, with the errors that `post` gives. `rx`, `xp`, `ifb`, `stn` and
/// `ndi_line` count only when they are objects, as before.
///
/// Why: `post` applies the typed form only, so each key that it reads is a key of the schema (see the module documentation).
pub fn parse(body: &Map<String, Value>) -> Result<ComsPost, String> {
    let mut change = ComsPost::default();
    if let Some(Value::Object(rx)) = body.get("rx") {
        let mut receivers = BTreeMap::new();
        for (slot, flow) in rx {
            if !RECEIVER_SLOTS.contains(&slot.as_str()) {
                return Err(format!("no receiver '{slot}' ({})", RECEIVER_SLOTS.join(", ")));
            }
            receivers.insert(slot.clone(), flow.as_str().unwrap_or_default().trim().to_string());
        }
        change.receivers = Some(receivers);
    }
    change.operator_talk = switch(body, "op_talk");
    change.producer_talk = switch(body, "prod_talk");
    change.slate = switch(body, "slate");
    change.threshold_decibels = level_at(body, "threshold_db", -40.0, 0.0)?;
    change.level_decibels = level_at(body, "level_db", -20.0, 10.0)?;
    if let Some(Value::Object(fields)) = body.get("xp") {
        let source = fields.get("src").and_then(Value::as_str).unwrap_or_default().to_ascii_uppercase();
        let destination = fields.get("dst").and_then(Value::as_str).unwrap_or_default().to_ascii_uppercase();
        if !SOURCES.contains(&source.as_str()) || !DESTINATIONS.contains(&destination.as_str()) {
            return Err(format!("xp needs src ({}) and dst ({})", SOURCES.join(", "), DESTINATIONS.join(", ")));
        }
        if source == destination {
            return Err(format!("{source} cannot feed itself"));
        }
        change.crosspoint = Some(CrosspointSet { source: source, destination: destination, on: switch(fields, "on"), decibels: level_at(fields, "db", -60.0, 10.0)? });
    }
    change.all = switch(body, "all");
    if let Some(Value::Object(fields)) = body.get("ifb") {
        let number = index(fields, "n", IFBS, format!("ifb.n must be 1 … {IFBS}"))?;
        let order = match fields.get("order") {
            Some(Value::Array(inputs)) => Some(inputs.iter().take(IFB_ORDER).map(ifb_input).collect::<Result<Vec<_>, _>>()?),
            _ => None,
        };
        let (slot, input) = match fields.get("input") {
            Some(flow) => (Some(index(fields, "slot", IFB_ORDER, format!("ifb.slot must be 1 … {IFB_ORDER}"))?), Some(ifb_input(flow)?)),
            None => (None, None),
        };
        let bus = fields.get("bus").map(ifb_input).transpose()?;
        change.ifb = Some(IfbSet { number, order, slot, input, bus, depth_decibels: level_at(fields, "depth_db", -40.0, 0.0)? });
    }
    if let Some(Value::Object(destination)) = body.get("stn") {
        change.turret = Some(TurretSet {
            number: index(destination, "n", LINES, format!("stn.n must be 1 … {LINES}"))?,
            microphone: switch(destination, "mic"),
            talkback: switch(destination, "talkback"),
            flick: switch(destination, "flick"),
            speaker_decibels: level_at(destination, "spk_db", -60.0, 10.0)?,
            headset_left_decibels: level_at(destination, "hs_l_db", -60.0, 10.0)?,
            headset_right_decibels: level_at(destination, "hs_r_db", -60.0, 10.0)?,
            dim_decibels: level_at(destination, "dim_db", -60.0, 0.0)?,
        });
    }
    if let Some(Value::Object(fields)) = body.get("ndi_line") {
        let number = index(fields, "n", LINES, format!("ndi_line.n must be 1 … {LINES}"))?;
        if change.receivers.as_ref().is_some_and(|receivers| receivers.contains_key(&format!("line{number}"))) {
            return Err(format!("ndi_line sets the receiver of LINE {number}: send it alone, not also in rx"));
        }
        let source = fields.get("source").map(|flow| flow.as_str().unwrap_or_default().trim().to_string());
        change.ndi_line = Some(NdiLineSet { number, on: switch(fields, "on").unwrap_or(true), source });
    }
    Ok(change)
}
