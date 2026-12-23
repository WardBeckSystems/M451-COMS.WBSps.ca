// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The typed GET /api/coms reply (XTM.WBSps.ca#22: one typed state schema for the faces and the crates).
//!
//! Why: the faces (web/coms.ts) read this reply. These structs give its JSON (JavaScript Object Notation) Schema (`schema/coms.schema.json`,
//! written by the test `schema_is_current`), and the XTM (Ward-Beck XTM console) makes the TypeScript types of the faces from that file
//! (XTM tools/gen-types.mjs → web/api-types.ts). A field renamed here then fails `npx tsc --noEmit` in the XTM.
//!
//! The JSON is the same as the `json!` reply before: the same keys in the same order. The maps keep the order of
//! their keys (`schemars::Map` is an IndexMap with the feature preserve_order). The test `same_json_as_before`
//! checks it.
//!
//! The names of the structs are the names of the TypeScript types.

use schemars::{JsonSchema, Map};
use serde::Serialize;
use std::collections::BTreeMap;

/// A receiver slot: the flow that it takes ("" for none) and the label of that flow. Why: the faces show each input.
#[derive(Serialize, JsonSchema)]
pub struct Receiver {
    pub flow: String,
    pub label: String,
}

/// A sound card input of this machine, as a receiver value. Why: the faces list them for each receiver.
#[derive(Serialize, JsonSchema)]
#[schemars(rename = "HwInput")]
pub struct SoundCardInput {
    /// The receiver value, `hw:<source>`.
    #[schemars(description = "The receiver value, hw:<source>.")]
    pub id: String,
    /// The description of the source.
    pub label: String,
}

/// One crosspoint of the matrix. Why: the MATRIX face draws its keys from it.
#[derive(Serialize, JsonSchema)]
#[schemars(rename = "Xp")]
pub struct CrosspointState {
    pub on: bool,
    /// The send level, decibels.
    #[serde(rename = "db")]
    #[schemars(description = "The send level, dB.")]
    pub decibels: f64,
}

/// An IFB (Interruptible Foldback): its INTERRUPT ORDER (five inputs, each a gate; the first open one is heard) and how far the program goes
/// down. Why: the IFB face.
#[derive(Serialize, JsonSchema)]
#[schemars(description = "An IFB: its INTERRUPT ORDER (five inputs, each a gate; the first open one is heard) and how far the program goes down. Why: the IFB face.")]
pub struct Ifb {
    /// The IFB number, 1 … 8.
    #[serde(rename = "n")]
    pub number: usize,
    /// The first input of the order.
    pub bus: String,
    /// The interrupt order: five inputs ("" = an empty slot).
    pub order: Vec<String>,
    /// How far the program goes down while an input talks, decibels.
    #[serde(rename = "depth_db")]
    #[schemars(description = "How far the program goes down while an input talks, dB.")]
    pub depth_decibels: f64,
    /// The gate of each input of the order is open.
    pub open: Vec<bool>,
    /// The input that is heard now (1 … 5), null for none.
    pub live: Option<usize>,
    /// An input is heard now.
    pub keyed: bool,
    /// The output flow of the IFB (wbs-coms-ifb<n>).
    pub flow: String,
    /// The peak of the output, dBFS.
    pub dbfs: f64,
    /// The RETURN: the talkback of the talent (receiver `ret<n>`).
    #[serde(rename = "ret")]
    #[schemars(description = "The RETURN: the talkback of the talent (receiver ret<n>).")]
    pub talent_return: String,
    /// The peak of the RETURN, dBFS.
    #[serde(rename = "ret_dbfs")]
    pub talent_return_dbfs: f64,
}

/// An M7886 announcer turret, `STN n`: its microphone latched (`MIC ON` / `OFF`) or held (TALKBACK), and its listening levels.
/// Why: the turret face.
#[derive(Serialize, JsonSchema)]
#[schemars(rename = "Stn")]
#[schemars(description = "An M7886 announcer turret, STN n: its mic latched (MIC ON / OFF) or held (TALKBACK), and its listening levels. Why: the turret face.")]
pub struct TurretState {
    /// The turret number, 1 … 8.
    #[serde(rename = "n")]
    pub number: usize,
    /// `MIC ON` (latched).
    #[serde(rename = "mic")]
    #[schemars(description = "MIC ON (latched).")]
    pub microphone: bool,
    /// TALKBACK (held).
    pub talkback: bool,
    /// The M755 TALLY beside it blinks now (FLICK is held, or was pushed in the last 0.9 s).
    pub flick: bool,
    /// The microphone is open (`MIC ON` or TALKBACK).
    #[schemars(description = "The mic is open (MIC ON or TALKBACK).")]
    pub open: bool,
    /// The speaker level, decibels.
    #[serde(rename = "spk_db")]
    #[schemars(description = "The speaker level, dB.")]
    pub speaker_decibels: f64,
    /// The headset left level, decibels.
    #[serde(rename = "hs_l_db")]
    #[schemars(description = "The headset left level, dB.")]
    pub headset_left_decibels: f64,
    /// The headset right level, decibels.
    #[serde(rename = "hs_r_db")]
    #[schemars(description = "The headset right level, dB.")]
    pub headset_right_decibels: f64,
    /// The depth of the speaker dim while the microphone is open, decibels.
    #[serde(rename = "dim_db")]
    #[schemars(description = "The depth of the speaker dim while the mic is open, dB.")]
    pub dim_decibels: f64,
    /// The speaker is dimmed now.
    pub dimmed: bool,
    /// Its `STN n` mix (wbs-coms-stn<n>: 1 speaker, 2 headset L, 3 headset R).
    #[schemars(description = "Its STN n mix (wbs-coms-stn<n>: 1 speaker, 2 headset L, 3 headset R).")]
    pub flow: String,
    /// The peak of the mix, dBFS.
    pub dbfs: f64,
    /// The receiver of its microphone (`stn<n>`).
    #[serde(rename = "rx")]
    #[schemars(description = "The receiver of its mic (stn<n>).")]
    pub receiver: String,
    /// Its voice alone (wbs-coms-mic<n>).
    #[serde(rename = "mic_flow")]
    pub microphone_flow: String,
    /// The three modules of its microphone chain (GATE → EQUALISER → COMPRESSOR).
    #[schemars(description = "The three modules of its mic chain (GATE → EQ → COMPRESSOR).")]
    pub chain: Vec<String>,
    /// The last block of its microphone came through the chain (not dry).
    #[schemars(description = "The last block of its mic came through the chain (not dry).")]
    pub chain_live: bool,
    /// Its voice (mic_flow) is on program: an NDI (Network Device Interface) transmitter sends it and the far end's tally says PROGRAM (the
    /// Tap's tally program/<mic_flow>, NDI.WBSps.ca#4). The M755 beside the turret lights red.
    #[schemars(description = "Its voice (mic_flow) is on program: an NDI transmitter sends it and the far end's tally says PROGRAM (the Tap's tally program/<mic_flow>, NDI.WBSps.ca#4). The M755 beside the turret lights red.")]
    pub program: bool,
}

/// The GET /api/coms reply. Why: the faces poll it ten times a second.
#[derive(Serialize, JsonSchema)]
pub struct Coms {
    /// The sources of the matrix (the rows).
    pub sources: Vec<String>,
    /// The destinations of the matrix (the columns).
    #[serde(rename = "dests")]
    pub destinations: Vec<String>,
    /// The receiver slots, in the Tap's order.
    #[serde(rename = "rx_slots")]
    pub receiver_slots: Vec<String>,
    /// The sound card inputs.
    #[serde(rename = "hw_inputs")]
    pub sound_card_inputs: Vec<SoundCardInput>,
    /// Each receiver slot.
    #[serde(rename = "rx")]
    pub receivers: Map<String, Receiver>,
    /// The OPERATOR talk key of the M451.
    #[serde(rename = "op_talk")]
    pub operator_talk: bool,
    /// The PRODUCER talk key of the M451.
    #[serde(rename = "prod_talk")]
    pub producer_talk: bool,
    /// SLATE of the M451.
    pub slate: bool,
    #[serde(rename = "threshold_db")]
    pub threshold_decibels: f64,
    #[serde(rename = "level_db")]
    pub level_decibels: f64,
    /// The gain reduction now, decibels.
    #[serde(rename = "gr_db")]
    #[schemars(description = "The gain reduction now, dB.")]
    pub gain_reduction_decibels: f64,
    /// Each crosspoint, "SOURCE>DEST".
    #[serde(rename = "xp")]
    pub crosspoints: Map<String, CrosspointState>,
    /// The inputs that an IFB's interrupt can take: the buses, then the matrix's sources.
    pub ifb_inputs: Vec<String>,
    /// The eight IFBs.
    pub ifb: Vec<Ifb>,
    /// The eight M7886 turrets.
    #[serde(rename = "stn")]
    pub turrets: Vec<TurretState>,
    /// The kinds of panel (`LINE`, `PNL`, `STN`).
    #[schemars(description = "The kinds of panel (LINE, PNL, STN).")]
    pub kinds: Vec<String>,
    /// The peak of each source, dBFS.
    #[serde(rename = "src_dbfs")]
    pub source_dbfs: Map<String, f64>,
    /// The peak of each destination, dBFS.
    #[serde(rename = "dst_dbfs")]
    pub destination_dbfs: Map<String, f64>,
    /// The router's transmitters on the matrix: MXL67-n → its flow.
    pub router: Map<String, String>,
    /// The output flow of each destination.
    pub flows: Map<String, String>,
    /// The panels with a WebRTC backup leg: which leg is heard ("A", "B" or "DEAD").
    pub ab: BTreeMap<String, String>,
    pub error: String,
}
