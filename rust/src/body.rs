// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The typed POST /api/coms body and its parse (XTM.WBSps.ca#22: one typed state schema for the faces and the crates).
//!
//! Why: the faces (web/coms.ts `set`) send this body. Its JSON Schema (`schema/coms-post.schema.json`, written by the
//! test `post_schema_is_current`) gives the faces their TypeScript type (XTM tools/gen-types.mjs → web/api-types.ts),
//! so a key renamed here fails `npx tsc --noEmit` in the XTM.
//!
//! `parse` reads a body as loosely as `post` read it before: a switch takes any value (`wbs_pyshim::truthy`), a level
//! is clamped to its range, names are trimmed and in capitals. The schema gives the strict form that the faces send.
//! The test `typed_body_parses_back` sends a typed body through `parse`, so a key of the schema that `parse` does not
//! read fails it. A body can change several things at once; `post` now checks all of it before it changes anything.
//!
//! The names of the structs are the names of the TypeScript types.

use crate::{ifb_input_ok, DESTS, IFBS, IFB_ORDER, LINES, RECEIVER_SLOTS, SOURCES};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// A change to one crosspoint of the MATRIX. Why: each key of the M451, the turrets and the matrix sends one.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct XpSet {
    /// The source (TALK, PROGRAM, LINE1 …), in capitals.
    pub src: String,
    /// The destination (TB1 … TB4, PARTY, LINE1 …), in capitals. Not the source.
    pub dst: String,
    /// On or off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    /// The level, dB (−60 … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub db: Option<f64>,
}

/// A change to one IFB. Why: the IFB face sends its interrupt order and depth.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct IfbSet {
    /// The IFB number, 1 … 8.
    pub n: usize,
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
    /// The depth of the program under the interrupt, dB (−40 … 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth_db: Option<f64>,
}

/// A change to one turret (M7886 station). Why: the turret keys and knobs send it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct StnSet {
    /// The turret number, 1 … 8.
    pub n: usize,
    /// The MIC key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mic: Option<bool>,
    /// The TALKBACK key (momentary).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub talkback: Option<bool>,
    /// The FLICK key of the M755 TALLY beside it (held): its lamp blinks on each console.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flick: Option<bool>,
    /// The speaker level, dB (−60 … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spk_db: Option<f64>,
    /// The headset left level, dB (−60 … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hs_l_db: Option<f64>,
    /// The headset right level, dB (−60 … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hs_r_db: Option<f64>,
    /// The DIM of the speaker while the mic is open, dB (−60 … 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dim_db: Option<f64>,
}

/// The NDI LINE preset of one coms line (ndi_line.rs, NDI.WBSps.ca#6). Why: the NDI key on the M7887 sends it.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct NdiLineSet {
    /// The line number, 1 … 8 (NDI has 4 transmitters, so 1 … 4 work).
    pub n: usize,
    /// On: the line out on NDI TX n and its receiver NDI RX n. Off: what the preset set goes.
    pub on: bool,
    /// The NDI source that NDI RX n takes ("<MACHINE> (<NAME>)"). Not sent: RX n keeps its source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// The POST /api/coms body: each key that is there changes. Why: the faces send one change at a time, the parameters
/// and scripts may send several.
#[derive(Serialize, JsonSchema, Debug, PartialEq, Clone, Default)]
pub struct ComsPost {
    /// Receiver slot → flow ("" for none). A slot is one of `rx_slots`. A COMS output cannot be taken (feedback).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rx: Option<BTreeMap<String, String>>,
    /// The OPERATOR TALK key of the M451.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op_talk: Option<bool>,
    /// The PRODUCER TALK key of the M451.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prod_talk: Option<bool>,
    /// The SLATE key (a tone on the talk).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slate: Option<bool>,
    /// The threshold of the talk compressor, dB (−40 … 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold_db: Option<f64>,
    /// The talk level, dB (−20 … +10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_db: Option<f64>,
    /// One crosspoint of the MATRIX.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub xp: Option<XpSet>,
    /// The ALL key of the M451: TALK to TB1 … TB4 and PARTY at once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<bool>,
    /// One IFB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ifb: Option<IfbSet>,
    /// One turret and its M755.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stn: Option<StnSet>,
    /// One line on or off NDI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ndi_line: Option<NdiLineSet>,
}

/// Reads a number from a POST field and clamps it to lo … hi. Why: each level field of POST.
fn level(d: &Value, lo: f64, hi: f64, what: &str) -> Result<f64, String> {
    d.as_f64().map(|v| v.clamp(lo, hi)).ok_or(format!("{what} must be a number"))
}

/// Reads the optional level `k` of object `o`. Why: most keys of a body are levels.
fn level_at(o: &Map<String, Value>, k: &str, lo: f64, hi: f64) -> Result<Option<f64>, String> {
    o.get(k).map(|v| level(v, lo, hi, k)).transpose()
}

/// Reads the optional switch `k` of object `o`. Why: a switch takes any value (truthy), as the parameters send it.
fn switch(o: &Map<String, Value>, k: &str) -> Option<bool> {
    o.get(k).map(wbs_pyshim::truthy)
}

/// Reads number `k` of object `o`, 1 … `max`, or gives error `msg`. Why: ifb.n, ifb.slot and stn.n.
fn index(o: &Map<String, Value>, k: &str, max: usize, msg: String) -> Result<usize, String> {
    o.get(k).and_then(Value::as_u64).filter(|n| (1..=max as u64).contains(n)).map(|n| n as usize).ok_or(msg)
}

/// Reads an IFB interrupt input: trimmed, in capitals, TB1 … TB4, PARTY, a source or "". Why: order, input and bus.
fn ifb_input(v: &Value) -> Result<String, String> {
    let s = v.as_str().unwrap_or_default().trim().to_ascii_uppercase();
    if ifb_input_ok(&s) {
        Ok(s)
    } else {
        Err(format!("an IFB input is TB1 … TB4, PARTY or a source ({}), or empty", SOURCES.join(", ")))
    }
}

/// Reads a POST /api/coms body into its typed form, with the errors that `post` gives. `rx`, `xp`, `ifb`, `stn` and
/// `ndi_line` count only when they are objects, as before.
///
/// Why: `post` applies the typed form only, so each key that it reads is a key of the schema (see the module doc).
pub fn parse(d: &Map<String, Value>) -> Result<ComsPost, String> {
    let mut b = ComsPost::default();
    if let Some(Value::Object(rx)) = d.get("rx") {
        let mut m = BTreeMap::new();
        for (k, v) in rx {
            if !RECEIVER_SLOTS.contains(&k.as_str()) {
                return Err(format!("no receiver '{k}' ({})", RECEIVER_SLOTS.join(", ")));
            }
            m.insert(k.clone(), v.as_str().unwrap_or_default().trim().to_string());
        }
        b.rx = Some(m);
    }
    b.op_talk = switch(d, "op_talk");
    b.prod_talk = switch(d, "prod_talk");
    b.slate = switch(d, "slate");
    b.threshold_db = level_at(d, "threshold_db", -40.0, 0.0)?;
    b.level_db = level_at(d, "level_db", -20.0, 10.0)?;
    if let Some(Value::Object(x)) = d.get("xp") {
        let s = x.get("src").and_then(Value::as_str).unwrap_or_default().to_ascii_uppercase();
        let t = x.get("dst").and_then(Value::as_str).unwrap_or_default().to_ascii_uppercase();
        if !SOURCES.contains(&s.as_str()) || !DESTS.contains(&t.as_str()) {
            return Err(format!("xp needs src ({}) and dst ({})", SOURCES.join(", "), DESTS.join(", ")));
        }
        if s == t {
            return Err(format!("{s} cannot feed itself"));
        }
        b.xp = Some(XpSet { src: s, dst: t, on: switch(x, "on"), db: level_at(x, "db", -60.0, 10.0)? });
    }
    b.all = switch(d, "all");
    if let Some(Value::Object(i)) = d.get("ifb") {
        let n = index(i, "n", IFBS, format!("ifb.n must be 1 … {IFBS}"))?;
        let order = match i.get("order") {
            Some(Value::Array(o)) => Some(o.iter().take(IFB_ORDER).map(ifb_input).collect::<Result<Vec<_>, _>>()?),
            _ => None,
        };
        let (slot, input) = match i.get("input") {
            Some(v) => (Some(index(i, "slot", IFB_ORDER, format!("ifb.slot must be 1 … {IFB_ORDER}"))?), Some(ifb_input(v)?)),
            None => (None, None),
        };
        let bus = i.get("bus").map(ifb_input).transpose()?;
        b.ifb = Some(IfbSet { n, order, slot, input, bus, depth_db: level_at(i, "depth_db", -40.0, 0.0)? });
    }
    if let Some(Value::Object(t)) = d.get("stn") {
        b.stn = Some(StnSet {
            n: index(t, "n", LINES, format!("stn.n must be 1 … {LINES}"))?,
            mic: switch(t, "mic"),
            talkback: switch(t, "talkback"),
            flick: switch(t, "flick"),
            spk_db: level_at(t, "spk_db", -60.0, 10.0)?,
            hs_l_db: level_at(t, "hs_l_db", -60.0, 10.0)?,
            hs_r_db: level_at(t, "hs_r_db", -60.0, 10.0)?,
            dim_db: level_at(t, "dim_db", -60.0, 0.0)?,
        });
    }
    if let Some(Value::Object(l)) = d.get("ndi_line") {
        let n = index(l, "n", LINES, format!("ndi_line.n must be 1 … {LINES}"))?;
        if b.rx.as_ref().is_some_and(|r| r.contains_key(&format!("line{n}"))) {
            return Err(format!("ndi_line sets the receiver of LINE {n}: send it alone, not also in rx"));
        }
        let source = l.get("source").map(|v| v.as_str().unwrap_or_default().trim().to_string());
        b.ndi_line = Some(NdiLineSet { n, on: switch(l, "on").unwrap_or(true), source });
    }
    Ok(b)
}
