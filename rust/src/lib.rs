// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The COMS rack: the XTM (Ward-Beck XTM console)'s INTERCOM tab (crate `wbs-coms`, `/api/coms`).
//!
//! The user asked for it (user, 2026-12-04: "a whole rack called COMS … the M451, the talkback, the headphone
//! interrupt, the bus slating, the coms line, the transmit, the receiver, the party bus … like talk busses … an
//! operator `mic` … a push button that routes to all of them … these crosspoints and send levels should be
//! adjustable"). It started with four talk buses and four coms lines (user, 2026-12-04: "make it 8 coms lines").
//!
//! One engine runs at 48 kilohertz. Each module is a face on its crosspoints:
//! - M451 TALKBACK (Ward-Beck 1977): the OPERATOR and PRODUCER microphones (MXL (Media eXchange Layer) receivers).
//!   Each microphone is heard only while its TALK key is down (the muting switches of the module). The sum goes
//!   through a 5:1 compressor above THRESHOLD (1 millisecond attack, 1 second release, at most 30 decibels), then
//!   LEVEL. SLATE adds the 25 hertz slating oscillator, 20 decibels under nominal.
//!   Its keys are its crosspoints: TB 1 … 4, PARTY, ALL (each destination at once).
//! - M7887 LINE ×8 (after the M494, the remote line talkback / cue module): a coms line. It has its receiver (what comes back), TALK
//!   (the M451 down the line), CUE (PROGRAM down the line) and PARTY (the line joins the party bus and hears it,
//!   minus its own voice: mix-minus).
//! - IFB (Interruptible Foldback) ×8 (user, 2026-12-08: "make 8 IFBs"): the headphone interrupt. A program receiver
//!   goes down by DEPTH while the selected bus talks, and the talk goes over it (down in 10 milliseconds, back up in
//!   0.5 seconds after the talk stops). Each IFB has a RETURN (user, 2026-12-08: "Each IFB needs a return"): a
//!   receiver, `ret1` … `ret8`, the talkback of the talent, with a meter.
//! - MATRIX: each source × destination: on, and its send level (decibels).
//! - M7886 ×8 (user, 2026-12-06: "this should be a turret as well … a rack of these in the intercoms"; "These are
//!   Announcer Turrets", "new number"): `STN n`, an announcer turret. `MIC ON` / `OFF` latches its microphone (its own
//!   receiver, `stn<n>`) open or shut. TALKBACK holds the microphone open while pressed. SPEAKER LEVEL and HEADSET
//!   `L` / `R` set what it hears (its own `STN n` mix) on a three-channel flow, wbs-coms-stn1 … (1 speaker, 2 headset
//!   left, 3 headset right). Its voice (gated by its `MIC` keys) goes on wbs-coms-mic1 …, the default inputs of the
//!   POD16s of the P160.
//! - M7880 ×8: `PNL n`, the wide line panel. It has its own receive (`pnl<n>`) and transmit (wbs-coms-pnl<n>), and the
//!   same keys as the M7887.
//!
//! Each panel is its own endpoint on the matrix (user, 2026-12-09: "the intercom matrix should be much larger", "the
//! announcer turrets and the panels and the intercoms are all different panels", "8 announce turrets, then 8 panels
//! then 8 module panels"). There are three kinds, eight of each. Each has its own row (what it says: its own receive)
//! and its own column (what it hears: its own transmit). They do not share LINE n:
//! - LINE n: the M7887 line module (receiver line<n>, CUE input cue<n>; it transmits wbs-coms-line<n>, "COMS Line n
//!   Transmit").
//! - `PNL n`: the M7880 wide line panel (receiver `pnl<n>`, CUE input pnlcue<n>; it transmits wbs-coms-pnl<n>, "COMS
//!   Panel n Transmit").
//! - `STN n`: the M7886 announcer turret (receiver `stn<n>`: its microphone, gated by `MIC ON` / TALKBACK, also out alone on
//!   wbs-coms-mic<n>; it hears its own `STN n` mix on wbs-coms-stn<n>, 3 channels: speaker, headset left, headset right).
//!
//! Each turret's microphone has its own processing (user, 2026-12-10: "Right beside each announcer turret I would like
//! an `EQ` and Compressor and GATE. So turret then channel of processing for the microphone"):
//! - The raw receive of `STN n` goes out on wbs-coms-stnin<n> ("M7886 Announcer n `Mic` Send"), through the racks'
//!   M467.<40+n> (gate) → M462B.<40+n> → M466.<40+n>.
//! - The source of each module is the output of the module before. The Tap wires them at the start over /api/racks,
//!   and never changes a source that a user picked.
//! - The output of the M466 (wbs-rack-m466-<40+n>) is the turret's microphone from then on, gated by `MIC ON` /
//!   TALKBACK as before.
//! - While the chain does not run (no racks, a module stopped), the raw receive is heard: dry, never silent. The IN
//!   keys of the modules are the bypass.
//! - GET tells it for each turret: `stn[i].chain` (the three ids), `stn[i].chain_live`, and `stn[i].program` (its voice is
//!   on program over NDI (Network Device Interface): the Tap's tally program/wbs-coms-mic<n>; the M755 lights red,
//!   NDI.WBSps.ca#4).
//!
//! The mix-minus of the party line applies to each of them on PARTY. An old coms.json (before "layout": 2, when the
//! turret was the far end of LINE n) loads with the microphone of each turret on the receiver of its line, and the turret
//! hears what its line heard.
//!
//! Sources: TALK, PROGRAM, LINE1 … 8, PNL1 … 8, STN1 … 8, MXL67-1 … 6 (the router). Destinations: TB1 … TB4
//! (wbs-coms-tb1 …), LINE1 … 8, PNL1 … 8, STN1 … 8, PARTY (wbs-coms-party), IFB1 … 8 (into the IFB, whose two-channel
//! flows are wbs-coms-ifb1 … 8), `AUX1` … 4 (wbs-coms-aux1 …), ZONE1 … 16. Each is a mono MXL flow, except the IFBs and
//! the turrets.
//!
//! GET  /api/coms   everything: receivers, keys, crosspoints, levels, meters, the flows
//! POST /api/coms   `{rx: {op|prod|program|line1…8|pnl1…8|stn1…8|ifb1…8|cue1…8|pnlcue1…8|ret1…8: flow}}` ·
//! `{op_talk|prod_talk|slate: bool}` · `{threshold_db: -40…0}` · `{level_db: -20…10}` ·
//! `{xp: {src, dst, on?, db?: -60…10}}` · `{all: bool}` ·
//! `{ifb: {n: 1…8, order?: [5 inputs], slot?: 1…5, input?: TB1…TB4|PARTY|a source|"", depth_db?: -40…0}}`
//! (`bus?`: the first of the order, as before) ·
//! `{stn: {n: 1…8, mic?: bool, talkback?: bool, flick?: bool, spk_db?|hs_l_db?|hs_r_db?: -60…10, dim_db?: -60…0}}` ·
//! `{ndi_line: {n: 1…4, on: bool, source?: NDI source}}` (the NDI LINE preset, ndi_line.rs: LINE n out on NDI
//! transmitter n and its receiver NDI receiver n, NDI.WBSps.ca#6)
//!
//! Each line, panel and turret has a backup leg (XTM.WBSps.ca#91): the WebRTC flow wbs-webrtc-<slot> (line1 … 8,
//! pnl1 … 8, stn1 … 8). The PCM (Pulse-Code Modulation) receive is heard (A) until its write head is older than 20
//! milliseconds; then the backup (B), with a 5 millisecond crossfade, and A again after 2 seconds healthy. GET `ab`
//! gives slot → "A" | "B" | "DEAD" for each panel with a backup flow. With no backup flow nothing changes.
//!
//! The Tap keeps the settings in coms.json beside the log.
//!
//! Files: lib.rs (the names, the state, GET/POST, the devices), engine.rs (the 48 kilohertz engine and the mix), inputs.rs
//! (the receivers and the sound card inputs), failover.rs (the A/B select of each panel), endpoint.rs (the receive
//! of each line, panel and turret: a thread, or its own process in a split Tap), chain.rs (the turrets'
//! processing chains), store.rs (coms.json), turret.rs (a turret's output and its speaker dim), plugin.rs (the plugin for the Tap host),
//! types.rs (the typed GET reply; its JSON (JavaScript Object Notation) Schema is schema/coms.schema.json, the XTM
//! makes the faces' TypeScript types
//! from it: XTM.WBSps.ca#22).
//!
//! Example: read and check a POST body, with no engine and no Tap.
//!
//! ```
//! use wbs_coms::{body, flow_id};
//!
//! let request_body = serde_json::json!({"xp": {"src": "TALK", "dst": "TB1", "on": true, "db": -6}});
//! let change = body::parse(request_body.as_object().unwrap()).unwrap();
//! let crosspoint = change.crosspoint.unwrap();
//! assert_eq!((crosspoint.source.as_str(), crosspoint.on, crosspoint.decibels), ("TALK", Some(true), Some(-6.0)));
//! assert_eq!(flow_id(&crosspoint.destination), "wbs-coms-tb1");

//!
//! let bad = serde_json::json!({"xp": {"src": "TALK", "dst": "NOWHERE"}});
//! assert!(body::parse(bad.as_object().unwrap()).is_err());
//! ```

mod chain;
mod clerk;
mod endpoint;
mod engine;
mod failover;
mod inputs;
mod ndi_line;
mod plugin;
mod store;
mod talk;
pub mod talk_groups;
mod turret;
pub mod types;
#[cfg(test)]
mod api_tests;
#[cfg(test)]
mod own_process;
pub mod body;
pub use chain::{chain_module, chain_source, rack_out, CHAIN};
pub use endpoint::{receive_flow, run as run_endpoint, ENDPOINT_KINDS};
pub use engine::start;
pub use inputs::sound_card_inputs;
pub use plugin::plug;
use store::save;

use wbs_rackio::lock;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

/// The sample rate of the engine and of each flow, in hertz. Why: all COMS flows run at 48 kilohertz.
pub const RATE: u32 = 48000;
/// The three kinds of panel, eight of each: the M7887 lines, the M7880 panels, the M7886 turrets.
///
/// Why: each panel has its own row and column (user, 2026-12-09: "8 announce turrets, then 8 panels then 8 module
/// panels").
pub const KINDS: [&str; 3] = ["LINE", "PNL", "STN"];
/// The sources of the matrix (the rows): TALK, PROGRAM, each panel, and the router's transmitters. Why: the
/// crosspoints and the face list them in this order.
pub const SOURCES: [&str; 40] = ["TALK", "PROGRAM",
    "LINE1", "LINE2", "LINE3", "LINE4", "LINE5", "LINE6", "LINE7", "LINE8",
    "PNL1", "PNL2", "PNL3", "PNL4", "PNL5", "PNL6", "PNL7", "PNL8",
    "STN1", "STN2", "STN3", "STN4", "STN5", "STN6", "STN7", "STN8",
    "MXL67-1", "MXL67-2", "MXL67-3", "MXL67-4", "MXL67-5", "MXL67-6",
    "A1", "A2", "A3", "A4", "A5", "A6", "A7", "A8"];
/// Gives the kind and the number of a panel endpoint (LINE n, `PNL n`, `STN n`). Why: the engine and the signal path
/// treat the panels as one group.
pub fn panel(endpoint_name: &str) -> Option<(&'static str, usize)> {
    KINDS.iter().find_map(|kind| {
        endpoint_name
            .strip_prefix(kind)
            .and_then(|number_text| number_text.parse::<usize>().ok())
            .filter(|number| (1..=LINES).contains(number))
            .map(|number| (*kind, number))
    })
}
/// The router's transmitters, which are sources on the matrix too, with the flows that they write.
///
/// Why: the user asked for it (user, 2026-12-04: "a matrix that matches and includes the router"). These are the Web
/// Router's MXL67 columns.
///
/// Then the console's eight auxiliary buses, A1 … A8 (Faders.WBSps.ca's on-demand wbs-faders-a<n>; user, 2026-12-17:
/// "we need to pre-route the `aux` to the announcers", "8 auxiliaries"): A n is on `STN n` from the start (Coms::new).
pub const ROUTER: [(&str, &str); 14] = [
    ("MXL67-1", "wbs-flow-master-stereo"), ("MXL67-2", "wbs-flow-ref-tone"), ("MXL67-3", "wbs-flow-ref-tone-low"),
    ("MXL67-4", "wbs-flow-bit-spitter"), ("MXL67-5", "wbs-network-ams81"), ("MXL67-6", "wbs-moip-ams81"),
    ("A1", "wbs-faders-a1"), ("A2", "wbs-faders-a2"), ("A3", "wbs-faders-a3"), ("A4", "wbs-faders-a4"),
    ("A5", "wbs-faders-a5"), ("A6", "wbs-faders-a6"), ("A7", "wbs-faders-a7"), ("A8", "wbs-faders-a8"),
];
/// The destinations of the matrix (the columns): the talk buses, each panel, PARTY, the eight IFBs, `AUX` 1 … 4 and
/// ZONE 1 … 16.
///
/// Why: the user asked for IFBs and auxiliary buses on the matrix (user, 2026-12-09: "none of those show up on the
/// matrix", "talk to the `AUX` busses from the matrix"). A crosspoint into an IFB is heard over its program, which
/// goes down. `AUX` n (wbs-coms-aux<n>) goes into the auxiliary bus before its M479 (Faders.WBSps.ca).
pub const DESTINATIONS: [&str; 57] = ["TB1", "TB2", "TB3", "TB4",
    "LINE1", "LINE2", "LINE3", "LINE4", "LINE5", "LINE6", "LINE7", "LINE8",
    "PNL1", "PNL2", "PNL3", "PNL4", "PNL5", "PNL6", "PNL7", "PNL8",
    "STN1", "STN2", "STN3", "STN4", "STN5", "STN6", "STN7", "STN8", "PARTY",
    "IFB1", "IFB2", "IFB3", "IFB4", "IFB5", "IFB6", "IFB7", "IFB8", "AUX1", "AUX2", "AUX3", "AUX4",
    // A key for each loudspeaker zone (user, 2026-12-10: "each outspeaker M495 needs a key on the intercom"). ZONE<n>
    // (wbs-coms-zone<n>) is the talkback of zone n on the PA (Public Address) of the place (PLACE.STAGE.WBSps.ca venues zones.rs).
    "ZONE1", "ZONE2", "ZONE3", "ZONE4", "ZONE5", "ZONE6", "ZONE7", "ZONE8",
    "ZONE9", "ZONE10", "ZONE11", "ZONE12", "ZONE13", "ZONE14", "ZONE15", "ZONE16"];
/// Tells if a destination has a mono flow of its own. The IFBs write the IFB's flow, and the turrets write the
/// three-channel wbs-coms-stn<n>. Why: the engine opens one flow for each other destination.
fn own_flow(destination: &str) -> bool { !destination.starts_with("IFB") && !destination.starts_with("STN") }
/// The receivers: the two microphones of the M451, the cue feed, each panel's own receive, the programs of the eight IFBs,
/// each panel's own CUE input, and each IFB's RETURN.
///
/// Why: a set CUE input is what that line's CUE sends in place of PROGRAM (user, 2026-12-06: "the CUE is the input
/// for this user's panel"); the panels have the same (pnlcue<n>). The RETURN is the talkback of the talent.
pub const RECEIVER_SLOTS: [&str; 59] = ["op", "prod", "program",
    "line1", "line2", "line3", "line4", "line5", "line6", "line7", "line8",
    "pnl1", "pnl2", "pnl3", "pnl4", "pnl5", "pnl6", "pnl7", "pnl8",
    "stn1", "stn2", "stn3", "stn4", "stn5", "stn6", "stn7", "stn8",
    "ifb1", "ifb2", "ifb3", "ifb4", "ifb5", "ifb6", "ifb7", "ifb8",
    "cue1", "cue2", "cue3", "cue4", "cue5", "cue6", "cue7", "cue8",
    "pnlcue1", "pnlcue2", "pnlcue3", "pnlcue4", "pnlcue5", "pnlcue6", "pnlcue7", "pnlcue8",
    "ret1", "ret2", "ret3", "ret4", "ret5", "ret6", "ret7", "ret8"];
/// Gives the CUE input of a panel (LINE n: cue<n>, `PNL n`: pnlcue<n>; the turrets have no CUE key). Why: the mix uses
/// it in place of PROGRAM.
fn cue_slot(destination: &str) -> Option<String> {
    match panel(destination)? {
        ("LINE", number) => Some(format!("cue{number}")),
        ("PNL", number) => Some(format!("pnlcue{number}")),
        _ => None,
    }
}
/// The number of IFBs (user, 2026-12-08: "make 8 IFBs"). Why: the arrays of the state have this size.
pub const IFBS: usize = 8;
/// The number of panels of each kind (8 lines, 8 panels, 8 turrets). Why: the arrays of the state have this size.
pub const LINES: usize = 8;
/// The frequency of the slating oscillator: 25 hertz. Why: the M451's SLATE.
const SLATE_HERTZ: f64 = 25.0;
/// The level of the slate: 20 decibels under nominal (−18 dBFS (decibels relative to Full Scale)), that is −38 dBFS.
/// Why: the M451's SLATE.
const SLATE_DBFS: f64 = -38.0;
/// The level above which an IFB input counts as talk, in dBFS. Why: the gate of each interrupt input opens on it.
const IFB_KEY_DBFS: f64 = -40.0;
/// The time that an IFB gate stays open after the talk, in seconds. Why: the program comes back up 0.5 seconds after
/// the talk stops.
const IFB_HOLD_SECONDS: f64 = 0.5;
/// The number of inputs of an IFB's INTERRUPT ORDER: each input is a gate that is open while it carries talk, and the
/// first open one in the order is heard.
///
/// Why: the user asked for it (user, 2026-12-04: "this needs 5 inputs for interrupt order … this is a gate that
/// opens").
pub const IFB_ORDER: usize = 5;
/// The buses that an IFB input can take, besides the sources. Why: the default order and the face's list.
pub const IFB_BUSES: [&str; 5] = ["TB1", "TB2", "TB3", "TB4", "PARTY"];

/// Tells if a value can be an IFB input: empty, a talk bus, the party bus, or a source of the matrix. Why: POST and
/// load check it.
fn ifb_input_ok(input: &str) -> bool {
    input.is_empty() || IFB_BUSES.contains(&input) || SOURCES.contains(&input)
}
/// Gives an interrupt order: `first`, then the other buses. Why: a new IFB and an old save with a single "bus" get an
/// order.
fn ifb_default(first: &str) -> [String; IFB_ORDER] {
    let mut order: Vec<String> = vec![first.to_string()];
    order.extend(IFB_BUSES.iter().filter(|bus| **bus != first).map(|bus| bus.to_string()));
    std::array::from_fn(|slot_index| order.get(slot_index).cloned().unwrap_or_default())
}

/// One crosspoint: on, and its send level in decibels. Why: the matrix keeps one for each source and destination that
/// the user touched.
#[derive(Clone, Copy)]
struct Crosspoint {
    on: bool,
    decibels: f64,
}

/// An M7886 turret (`STN n`): its microphone latched on (`MIC ON` / `OFF`), held open (TALKBACK), its three listening
/// levels and its speaker dim. Why: the engine gates the microphone and sets the levels with it.
#[derive(Clone, Copy)]
struct Turret {
    microphone_on: bool,
    talkback: bool,
    /// The FLICK of its M755 TALLY.
    flick: Flick,
    speaker_decibels: f64,
    headset_left_decibels: f64,
    headset_right_decibels: f64,
    /// The depth of the speaker dim while the microphone is open (-60 … 0 decibels; COMS#3).
    dim_decibels: f64,
    /// The gain of the speaker dim now (linear, 1.0 = no dim). The engine ramps it (turret.rs).
    dim_gain: f64,
    peak: f64,
    /// True when the last block of its microphone came through its chain (GATE → equaliser → compressor), not dry.
    chain_live: bool,
}
/// The depth of a turret's speaker dim while its microphone is open, by default (decibels). Why: 20 decibels down
/// stops most loops, and the talent still hears the line (as a console's microphone-on dim; COMS#3).
const DIM_DECIBELS: f64 = -20.0;
/// The default turret: microphone on, levels at 0 decibels, speaker dim -20 decibels. Why: a line that has no turret
/// talks as it always did.
impl Default for Turret {
    fn default() -> Self {
        // The microphone is on, so that a line that has no turret talks as it always did.
        Turret {
            microphone_on: true,
            talkback: false,
            flick: Flick::default(),
            speaker_decibels: 0.0,
            headset_left_decibels: 0.0,
            headset_right_decibels: 0.0,
            dim_decibels: DIM_DECIBELS,
            dim_gain: 1.0,
            peak: 0.0,
            chain_live: false,
        }
    }
}
/// The FLICK key of an M755 TALLY: when it went down, and if it is held. Why: the lamp blinks on each console and each
/// window, not only where the key is (user, 2026-12-16: "the flick is local only").
#[derive(Clone, Copy, Default)]
struct Flick {
    since: Option<std::time::Instant>,
    held: bool,
}
impl Flick {
    /// The shortest flick: three blinks. Why: a short press still shows on each console, which asks ten times a second.
    const SHORTEST: std::time::Duration = std::time::Duration::from_millis(900);
    /// The longest flick. Why: a window that closes with the key held must not leave the lamp blinking.
    const LONGEST: std::time::Duration = std::time::Duration::from_secs(30);
    /// Sets the key. A key that goes down again starts again. Why: a POST sends it.
    fn set(&mut self, on: bool) {
        if on {
            self.since = Some(std::time::Instant::now());
        }
        self.held = on;
    }
    /// Tells if the lamp blinks now. Why: GET /api/coms gives it.
    fn now(&self) -> bool {
        self.since.is_some_and(|went_down| went_down.elapsed() < if self.held { Self::LONGEST } else { Self::SHORTEST })
    }
}
impl Turret {
    /// Tells if the microphone is open (`MIC ON` latched or TALKBACK held). Why: the engine mutes a closed microphone.
    fn open(&self) -> bool { self.microphone_on || self.talkback }
}

/// One IFB: its interrupt order, its depth, the gates' hold times, the input that is heard and the program gain. Why:
/// the engine runs each IFB with it.
#[derive(Clone)]
struct Ifb {
    /// The interrupt order: five inputs. The first open gate is heard ("" = an empty slot).
    order: [String; IFB_ORDER],
    depth_decibels: f64,
    /// The hold of each gate (the samples that it stays open).
    hold: [f64; IFB_ORDER],
    /// The slot that is heard (0-based).
    live: Option<usize>,
    program_gain: f64,
}

/// The whole state of the rack: receivers, keys, levels, crosspoints, IFBs, turrets, meters and errors.
/// Why: the API (Application Programming Interface) and the engine share it under one lock.
struct Coms {
    receivers: BTreeMap<String, String>,
    labels: BTreeMap<String, String>,
    operator_talk: bool,
    producer_talk: bool,
    slate: bool,
    threshold_decibels: f64,
    level_decibels: f64,
    crosspoints: BTreeMap<(String, String), Crosspoint>,
    ifb: [Ifb; IFBS],
    turrets: [Turret; LINES],
    /// The peaks of the last block (linear): sources, destinations and the IFBs.
    source_peak: BTreeMap<String, f64>,
    destination_peak: BTreeMap<String, f64>,
    ifb_peak: [f64; IFBS],
    /// The peak of the last block of each IFB's return (the talkback of the talent).
    return_peak: [f64; IFBS],
    gain_reduction_decibels: f64,
    errors: Vec<String>,
    /// The error of each endpoint (a line's, panel's or turret's receiver), by slot (endpoint.rs).
    endpoint_errors: BTreeMap<String, String>,
    /// The A/B select of each panel that has a WebRTC backup leg (#91): slot → "A", "B" or "DEAD".
    ab: BTreeMap<String, &'static str>,
    /// The four talk groups of the TALK row (talk_groups.rs).
    talk_groups: talk_groups::TalkGroups,
    dirty: bool,
}

/// Gives the GET /api/coms/talk-groups reply: the OPERATOR microphone and the four talk groups (talk_groups.rs).
///
/// Why: the TALK row asks it each second; the whole /api/coms reply is far larger.
pub fn talk_groups_status() -> Value {
    let coms = lock(state());
    talk_groups_reply(&coms)
}

/// Gives the talk groups reply of a state. The microphone is the label of the OPERATOR receiver, else its flow.
fn talk_groups_reply(coms: &Coms) -> Value {
    let flow = coms.receivers.get("op").map_or("", String::as_str);
    let label = coms.labels.get("op").map(String::as_str).filter(|label| !label.is_empty()).unwrap_or(flow);
    coms.talk_groups.status(label, !flow.is_empty())
}

/// Applies a POST /api/coms/talk-groups body and gives the new state. A talking group keeps the Tap awake with no
/// page (demand hold); the name and the destinations are saved, the talk key never.
///
/// Why: the TALK row, LOGIC and each control protocol set a group through it.
pub fn talk_groups_post(body: &Map<String, Value>) -> Result<Value, String> {
    let (reply, talking) = {
        let mut coms = lock(state());
        coms.talk_groups.apply(body)?;
        coms.dirty |= body.contains_key("name") || body.contains_key("destinations");
        (talk_groups_reply(&coms), coms.talk_groups.talking())
    };
    wbs_rackio::demand::hold("coms talk group", talking);
    Ok(reply)
}

/// Gives the state of the rack, made at the first call. Why: the API, the engine and the store use one state.
fn state() -> &'static Mutex<Coms> {
    static STATE: OnceLock<Mutex<Coms>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(Coms::new()))
}

impl Coms {
    /// Makes the default state. IFB n is interrupted first by TB n (TB 1 … 4, then again for 5 … 8). Why: the start
    /// state and the tests.
    fn new() -> Coms {
        let ifb = Ifb { order: ifb_default("TB1"), depth_decibels: -24.0, hold: [0.0; IFB_ORDER], live: None, program_gain: 1.0 };
        Coms {
            receivers: BTreeMap::new(),
            labels: BTreeMap::new(),
            operator_talk: false,
            producer_talk: false,
            slate: false,
            threshold_decibels: -20.0,
            level_decibels: 0.0,
            // Auxiliary bus n pre-routed to announcer n: A n on `STN n` at 0 decibels (user, 2026-12-17: "pre-route the
            // `aux` to the announcers")
            crosspoints: (1..=LINES)
                .map(|number| ((format!("A{number}"), format!("STN{number}")), Crosspoint { on: true, decibels: 0.0 }))
                .collect(),
            // IFB n is interrupted first by TB n (TB 1 … 4, then again for 5 … 8).
            ifb: std::array::from_fn(|ifb_index| Ifb { order: ifb_default(IFB_BUSES[ifb_index % 4]), ..ifb.clone() }),
            turrets: [Turret::default(); LINES],
            source_peak: BTreeMap::new(),
            destination_peak: BTreeMap::new(),
            ifb_peak: [0.0; IFBS],
            return_peak: [0.0; IFBS],
            gain_reduction_decibels: 0.0,
            errors: Vec::new(),
            endpoint_errors: BTreeMap::new(),
            ab: BTreeMap::new(),
            talk_groups: talk_groups::TalkGroups::new(),
            dirty: true,
        }
    }
}

/// Gives the MXL flow id of a COMS output (wbs-coms-<name>). Why: the engine, the devices and the face name the flows
/// the same way.
pub fn flow_id(destination: &str) -> String {
    format!("wbs-coms-{}", destination.to_ascii_lowercase())
}

/// Gives a linear peak in dBFS, to 0.1 decibels (−120 for silence). Why: the meters in GET.
fn dbfs(linear_peak: f64) -> f64 {
    if linear_peak > 1e-6 { (20.0 * linear_peak.log10() * 10.0).round() / 10.0 } else { -120.0 }
}
/// Gives the linear gain of a level in decibels. Why: the send levels and the depths are set in decibels.
fn linear_gain(decibels: f64) -> f64 {
    10f64.powf(decibels / 20.0)
}


impl Coms {
    /// Gives the crosspoint from `source` to `destination` (off at 0 decibels when not set). Why: most crosspoints are
    /// not stored.
    fn crosspoint(&self, source: &str, destination: &str) -> Crosspoint {
        self.crosspoints
            .get(&(source.to_string(), destination.to_string()))
            .copied()
            .unwrap_or(Crosspoint { on: false, decibels: 0.0 })
    }
    /// Gives the state as the typed GET reply (types.rs), with `out` (what is read outside the state). Why: the face
    /// draws the rack from it.
    fn reply(&self, out: &Outside) -> types::Coms {
        let to_strings = |names: &[&str]| names.iter().map(|name| name.to_string()).collect::<Vec<_>>();
        let crosspoints = SOURCES
            .iter()
            .flat_map(|source| DESTINATIONS.iter().map(move |destination| (*source, *destination)))
            .map(|(source, destination)| {
                let crosspoint = self.crosspoint(source, destination);
                (format!("{source}>{destination}"), types::CrosspointState { on: crosspoint.on, decibels: crosspoint.decibels })
            })
            .collect();
        let receivers = RECEIVER_SLOTS
            .iter()
            .map(|slot| {
                let flow = self.receivers.get(*slot).cloned().unwrap_or_default();
                (slot.to_string(), types::Receiver { flow, label: self.labels.get(*slot).cloned().unwrap_or_default() })
            })
            .collect();
        let meter_levels = |peaks: &BTreeMap<String, f64>, keys: &[&str]| {
            keys.iter().map(|key| (key.to_string(), dbfs(*peaks.get(*key).unwrap_or(&0.0)))).collect()
        };
        let text = |device: &Value, key: &str| device.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        types::Coms {
            sources: to_strings(&SOURCES), destinations: to_strings(&DESTINATIONS), receiver_slots: to_strings(&RECEIVER_SLOTS),
            sound_card_inputs: out.hardware_inputs.iter().map(|input| types::SoundCardInput { id: text(input, "id"), label: text(input, "label") }).collect(),
            receivers, operator_talk: self.operator_talk, producer_talk: self.producer_talk, slate: self.slate,
            threshold_decibels: self.threshold_decibels, level_decibels: self.level_decibels,
            gain_reduction_decibels: (self.gain_reduction_decibels * 10.0).round() / 10.0,
            crosspoints,
            ifb_inputs: IFB_BUSES.iter().chain(SOURCES.iter()).map(|input| input.to_string()).collect(),
            ifb: self.ifb.iter().enumerate().map(|(index, ifb)| types::Ifb {
                number: index + 1, bus: ifb.order[0].clone(), order: ifb.order.to_vec(), depth_decibels: ifb.depth_decibels,
                open: ifb.hold.iter().map(|hold| *hold > 0.0).collect(), live: ifb.live.map(|slot| slot + 1), keyed: ifb.live.is_some(),
                flow: flow_id(&format!("ifb{}", index + 1)), dbfs: dbfs(self.ifb_peak[index]),
                talent_return: self.receivers.get(&format!("ret{}", index + 1)).cloned().unwrap_or_default(),
                talent_return_dbfs: dbfs(self.return_peak[index]),
            }).collect(),
            turrets: self.turrets.iter().enumerate().map(|(index, turret)| types::TurretState {
                number: index + 1, microphone: turret.microphone_on, talkback: turret.talkback, flick: turret.flick.now(), open: turret.open(),
                speaker_decibels: turret.speaker_decibels, headset_left_decibels: turret.headset_left_decibels, headset_right_decibels: turret.headset_right_decibels,
                dim_decibels: turret.dim_decibels, dimmed: turret.dim_gain < 0.999,
                flow: flow_id(&format!("stn{}", index + 1)), dbfs: dbfs(turret.peak),
                receiver: self.receivers.get(&format!("stn{}", index + 1)).cloned().unwrap_or_default(),
                microphone_flow: flow_id(&format!("mic{}", index + 1)),
                chain: (0..CHAIN.len()).map(|chain_position| chain_module(index + 1, chain_position)).collect(),
                chain_live: turret.chain_live,
                program: out.program[index],
            }).collect(),
            kinds: to_strings(&KINDS),
            source_dbfs: meter_levels(&self.source_peak, &SOURCES), destination_dbfs: meter_levels(&self.destination_peak, &DESTINATIONS),
            router: ROUTER.iter().map(|(source, flow)| (source.to_string(), flow.to_string())).collect(),
            // The output of each destination: its own mono flow, or for a turret its three-channel wbs-coms-stn<n>.
            flows: DESTINATIONS
                .iter()
                .filter(|destination| own_flow(destination) || destination.starts_with("STN"))
                .map(|destination| (destination.to_string(), flow_id(destination)))
                .collect(),
            // Only the panels with a WebRTC (Web Real-Time Communication) backup leg (wbs-webrtc-<slot>): which leg is
            // heard.
            ab: self.ab.iter().map(|(slot, leg)| (slot.clone(), leg.to_string())).collect(),
            error: self.errors.iter().chain(self.endpoint_errors.values()).cloned().collect::<Vec<_>>().join("; "),
        }
    }
}

/// What the GET reply shows from outside the COMS state: the sound card inputs, and whether each turret's microphone
/// is on program (the tally).
///
/// Why: both can wait: `sound_card_inputs` runs `pactl` (each 5 seconds), and in a split Tap the tally store is in another
/// process (`is07`), one HTTP (HyperText Transfer Protocol) call each. Read under the state lock, they held the 1
/// millisecond COMS worker (real time) behind a page's GET for 165 milliseconds, and each ring of the mix jumped
/// (Ward-Beck-Audio-Tap#35). They are read first, then the lock is taken.
pub(crate) struct Outside {
    hardware_inputs: Vec<Value>,
    program: [bool; LINES],
}

impl Outside {
    /// Reads them now, with no lock of the state held. Why: see `Outside`.
    pub(crate) fn read() -> Outside {
        Outside {
            hardware_inputs: sound_card_inputs(),
            program: std::array::from_fn(|turret_index| on_program(&flow_id(&format!("mic{}", turret_index + 1)))),
        }
    }
}

/// Tells if `flow` is on program: the tally program/<flow> in the Tap's tally store is true (the NDI rack sets it), or
/// vmix/program/<flow> (the VISION MIXER sets it while a camera of that turret's announcer is on air).
///
/// Why: the M755 of a turret lights red while its voice is on air over NDI (NDI.WBSps.ca#4) or its camera is
/// (XTM.WBSps.ca#226). Each writer has its own tally, so neither clears the other's. The tally store is a library, so
/// COMS reads it without a dependency on either plugin.
fn on_program(flow: &str) -> bool {
    ["program", "vmix/program"].iter().any(|writer| wbs_tally::value(&format!("{writer}/{flow}")) == Some(Value::Bool(true)))
}

/// Gives the GET /api/coms reply. Why: plugin.rs serves it.
pub fn status() -> Value {
    let out = Outside::read();
    // The audio thread waits for this lock: it is held for the copy only, and the text is built after that.
    let reply = lock(state()).reply(&out);
    serde_json::to_value(reply).unwrap_or_default()
}

/// Gives the devices of the COMS engine (GET /api/plugins): the M451 master, the eight M7887 lines, the eight M7880
/// panels, the eight M7886 turrets, the eight IFBs and the matrix.
///
/// Why: the Tap lists each plugin's devices. It is fast: it reads the state under its lock (no sound-card scan).
pub fn devices() -> Vec<wbs_plugin::Device> {
    devices_of(&lock(state()))
}

/// Gives the devices of a state. Why: `devices` and the tests use it.
fn devices_of(coms: &Coms) -> Vec<wbs_plugin::Device> {
    use wbs_plugin::Device;
    let receiver = |slot: &str| coms.receivers.get(slot).cloned().unwrap_or_default();
    let reads = |slots: &[String]| slots.iter().map(|slot| receiver(slot)).filter(|flow| !flow.is_empty()).collect::<Vec<_>>();
    let endpoints = |id: &str| vec![format!("/api/coms#{id}")];
    let mut devices = vec![Device {
        id: "m451".into(),
        label: "M451 MASTER".into(),
        kind: "intercom-master".into(),
        on: coms.operator_talk || coms.producer_talk,
        writes: ["TB1", "TB2", "TB3", "TB4", "PARTY"].iter().map(|bus| flow_id(bus)).collect(),
        reads: reads(&["op".into(), "prod".into(), "program".into()]),
        endpoints: endpoints("m451"),
        extra: json!({"op_talk": coms.operator_talk, "prod_talk": coms.producer_talk, "slate": coms.slate,
            "threshold_db": coms.threshold_decibels, "level_db": coms.level_decibels}),
    }];
    for (kind, model, label) in [("LINE", "intercom-line", "M7887 LINE"), ("PNL", "intercom-panel", "M7880 PANEL")] {
        for number in 1..=LINES {
            let id = format!("{}{number}", kind.to_ascii_lowercase());
            let slots = [id.clone(), cue_slot(&format!("{kind}{number}")).unwrap_or_default()];
            devices.push(Device {
                label: format!("{label} {number}"),
                kind: model.into(),
                on: !receiver(&id).is_empty(),
                writes: vec![flow_id(&id)],
                reads: reads(&slots),
                endpoints: endpoints(&id),
                extra: json!({"rx": receiver(&id), "cue": receiver(&slots[1])}),
                id,
            });
        }
    }
    for (index, turret) in coms.turrets.iter().enumerate() {
        let number = index + 1;
        let id = format!("stn{number}");
        let mut turret_reads = reads(std::slice::from_ref(&id));
        turret_reads.push(rack_out(&chain_module(number, CHAIN.len() - 1)));
        let chain = (0..CHAIN.len()).map(|chain_position| chain_module(number, chain_position)).collect::<Vec<_>>();
        devices.push(Device {
            label: format!("M7886 ANNOUNCER {number}"),
            kind: "announcer-turret".into(),
            on: turret.open(),
            writes: vec![flow_id(&id), flow_id(&format!("mic{number}")), flow_id(&format!("stnin{number}"))],
            reads: turret_reads,
            endpoints: endpoints(&id),
            extra: json!({"mic": turret.microphone_on, "talkback": turret.talkback, "chain": chain, "chain_live": turret.chain_live}),
            id,
        });
    }
    for (index, ifb) in coms.ifb.iter().enumerate() {
        let number = index + 1;
        let id = format!("ifb{number}");
        devices.push(Device {
            label: format!("IFB {number}"),
            kind: "ifb".into(),
            on: !receiver(&id).is_empty(),
            writes: vec![flow_id(&id)],
            reads: reads(&[id.clone(), format!("ret{number}")]),
            endpoints: endpoints(&id),
            extra: json!({"order": ifb.order, "depth_db": ifb.depth_decibels, "keyed": ifb.live.is_some()}),
            id,
        });
    }
    let crosspoints_on = coms.crosspoints.values().filter(|crosspoint| crosspoint.on).count();
    devices.push(Device {
        id: "matrix".into(),
        label: "MATRIX".into(),
        kind: "matrix".into(),
        on: crosspoints_on > 0,
        writes: DESTINATIONS
            .iter()
            .filter(|destination| destination.starts_with("AUX") || destination.starts_with("ZONE"))
            .map(|destination| flow_id(destination))
            .collect(),
        reads: ROUTER.iter().map(|(_, flow)| flow.to_string()).collect(),
        endpoints: endpoints("matrix"),
        extra: json!({"sources": SOURCES.len(), "dests": DESTINATIONS.len(), "crosspoints_on": crosspoints_on}),
    });
    devices
}

/// Refuses `flow` for receiver `slot` when a COMS output, or (for a turret's microphone `stn<n>`) that turret's own
/// chain output, is the flow or is on its signal path (wbs_plugin::path::upstream). Ok when the flow is empty.
///
/// Why: these make feedback. A loop through another application (COMS.WBSps.ca#2: a turret output out on an NDI
/// transmitter and back on an NDI receiver) shows only on the path. The caller must not hold the COMS state lock: the
/// walk reads the COMS status. Limit: a loop through another machine has no hop on this Tap, so the walk cannot see it.
fn feeds_back(slot: &str, flow: &str) -> Result<(), String> {
    if flow.is_empty() {
        return Ok(());
    }
    let turret = slot.strip_prefix("stn").and_then(|number_text| number_text.parse::<usize>().ok());
    for upstream_flow in wbs_plugin::path::upstream(flow) {
        let via = if upstream_flow == flow { String::new() } else { format!(" through {upstream_flow}") };
        if upstream_flow.starts_with("wbs-coms-") {
            return Err(format!("a COMS receiver cannot take a COMS output: {flow} would feed back{via}"));
        }
        // A turret's microphone cannot take its own chain's output. The chain takes that microphone, so this makes
        // feedback.
        if let Some(number) = turret {
            if (0..CHAIN.len()).any(|chain_position| rack_out(&chain_module(number, chain_position)) == upstream_flow) {
                return Err(format!("TURRET {number}'s mic cannot take its own chain's output: {flow} would feed back{via}"));
            }
        }
    }
    Ok(())
}


/// Applies a POST /api/coms body to the state, saves it and gives the new GET reply.
///
/// Why: the face, IS-07, IS-12 and LOGIC change the rack through it. It refuses a COMS output as a receiver and a
/// turret's own chain output as its microphone, because these make feedback. It also refuses them further up the
/// signal path of the flow (for example out on an NDI transmitter and back on an NDI receiver), as far as the
/// applications of this Tap tell it.
pub fn post(request_body: &Map<String, Value>) -> Result<Value, String> {
    // The body is read into its typed form first (body.rs): every key that is read is a key of the faces' schema, and
    // a bad key changes nothing.
    let change = body::parse(request_body)?;
    // The path walk asks each application, also COMS (its status), so it runs before the state lock.
    for (slot, flow) in change.receivers.iter().flatten() {
        feeds_back(slot, flow)?;
    }
    // The NDI LINE preset sets NDI through the host, also before the lock (NDI's guard reads the COMS status). It
    // gives the line's new receiver; nothing in COMS changes until the rest of the body is applied below.
    let ndi_receiver = match &change.ndi_line {
        Some(line) => {
            let slot = format!("line{}", line.number);
            let current_flow = lock(state()).receivers.get(&slot).cloned().unwrap_or_default();
            let flow = ndi_line::apply(line.number, line.on, line.source.as_deref(), &current_flow, |flow| feeds_back(&slot, flow))?;
            Some((slot.clone(), flow))
        }
        None => None,
    };
    let out = Outside::read();
    let mut guard = lock(state());
    let coms = &mut *guard;
    if let Some((slot, flow)) = ndi_receiver {
        coms.labels.remove(&slot);
        coms.receivers.insert(slot, flow);
        coms.dirty = true;
    }
    if let Some(receivers) = change.receivers {
        for (slot, flow) in receivers {
            coms.labels.remove(&slot);
            coms.receivers.insert(slot, flow);
        }
        coms.dirty = true;
    }
    for (value, target) in [(change.operator_talk, &mut coms.operator_talk), (change.producer_talk, &mut coms.producer_talk), (change.slate, &mut coms.slate)] {
        if let Some(value) = value {
            *target = value;
        }
    }
    if let Some(value) = change.threshold_decibels {
        coms.threshold_decibels = value;
    }
    if let Some(value) = change.level_decibels {
        coms.level_decibels = value;
    }
    if let Some(crosspoint_change) = change.crosspoint {
        let mut crosspoint = coms.crosspoint(&crosspoint_change.source, &crosspoint_change.destination);
        if let Some(on) = crosspoint_change.on {
            crosspoint.on = on;
        }
        if let Some(decibels) = crosspoint_change.decibels {
            crosspoint.decibels = decibels;
        }
        coms.crosspoints.insert((crosspoint_change.source, crosspoint_change.destination), crosspoint);
    }
    if let Some(on) = change.all {
        // The ALL key of the M451: the talk to each talk bus and to the party bus at once.
        for bus in ["TB1", "TB2", "TB3", "TB4", "PARTY"] {
            let mut crosspoint = coms.crosspoint("TALK", bus);
            crosspoint.on = on;
            coms.crosspoints.insert(("TALK".into(), bus.into()), crosspoint);
        }
    }
    if let Some(ifb_change) = change.ifb {
        let ifb = &mut coms.ifb[ifb_change.number - 1];
        if let Some(new_order) = ifb_change.order {
            let mut order: [String; IFB_ORDER] = Default::default();
            for (slot_index, input) in new_order.into_iter().enumerate() {
                order[slot_index] = input;
            }
            ifb.order = order;
        }
        if let (Some(slot), Some(input)) = (ifb_change.slot, ifb_change.input) {
            ifb.order[slot - 1] = input;
        }
        if let Some(bus) = ifb_change.bus {
            ifb.order[0] = bus;
        }
        if let Some(depth) = ifb_change.depth_decibels {
            ifb.depth_decibels = depth;
        }
    }
    if let Some(turret_change) = change.turret {
        let turret = &mut coms.turrets[turret_change.number - 1];
        for (value, target) in [(turret_change.microphone, &mut turret.microphone_on), (turret_change.talkback, &mut turret.talkback)] {
            if let Some(value) = value {
                *target = value;
            }
        }
        if let Some(flick) = turret_change.flick {
            turret.flick.set(flick);
        }
        for (value, target) in [
            (turret_change.speaker_decibels, &mut turret.speaker_decibels),
            (turret_change.headset_left_decibels, &mut turret.headset_left_decibels),
            (turret_change.headset_right_decibels, &mut turret.headset_right_decibels),
            (turret_change.dim_decibels, &mut turret.dim_decibels),
        ] {
            if let Some(value) = value {
                *target = value;
            }
        }
    }
    let reply = coms.reply(&out);
    drop(guard);
    save();
    Ok(serde_json::to_value(reply).unwrap_or_default())
}

/// Tests the API, the devices, the mix and the load of old saves. Why: these rules must not change without a test.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::mix_block;
    use crate::store::{load, LAYOUT};

    /// Posts one key of a POST body. Why: each test sends one change at a time.
    fn post_one(key: &str, value: Value) -> Result<Value, String> {
        let mut request_body = Map::new();
        request_body.insert(key.into(), value);
        post(&request_body)
    }

    #[test]
    fn a_short_flick_still_blinks() {
        let mut flick = Flick::default();
        assert!(!flick.now());
        flick.set(true);
        assert!(flick.now());
        flick.set(false);
        assert!(flick.now(), "three blinks at least");
        flick.since = std::time::Instant::now().checked_sub(Flick::SHORTEST);
        assert!(!flick.now());
        flick.held = true;
        assert!(flick.now(), "held: it goes on");
        flick.since = std::time::Instant::now().checked_sub(Flick::LONGEST);
        assert!(!flick.now(), "a window that closed does not leave it on");
    }

    #[test]
    fn crosspoints_and_keys() {
        let reply = post_one("xp", json!({"src": "talk", "dst": "tb3", "on": true, "db": -6})).unwrap();
        assert_eq!(reply["xp"]["TALK>TB3"], json!({"on": true, "db": -6.0}));
        let reply = post_one("all", json!(true)).unwrap();
        for bus in ["TB1", "TB2", "TB3", "TB4", "PARTY"] {
            assert_eq!(reply["xp"][format!("TALK>{bus}")]["on"], json!(true));
        }
        assert!(post_one("xp", json!({"src": "LINE1", "dst": "LINE1", "on": true})).is_err(), "a line cannot feed itself");
        assert_eq!(post_one("xp", json!({"src": "LINE8", "dst": "PARTY", "on": true})).unwrap()["xp"]["LINE8>PARTY"]["on"], json!(true), "eight coms lines");
        assert!(post_one("rx", json!({"op": "wbs-coms-tb1"})).is_err(), "no feedback through a COMS output");
    }

    /// Checks the guard through another application (COMS.WBSps.ca#2): a fake NDI receiver that a COMS output feeds,
    /// and one that turret 1's chain output feeds, are refused; a clean one is taken.
    #[test]
    fn no_feedback_through_another_application() {
        wbs_plugin::path::provide(|flow| match flow {
            "coms-test-ndi-rx1" => Some(wbs_plugin::path::Hop::new().origin("NDI").flow("coms-test-ndi-tx1")),
            "coms-test-ndi-tx1" => Some(wbs_plugin::path::Hop::new().flow("wbs-coms-stn1")),
            "coms-test-ndi-rx2" => Some(wbs_plugin::path::Hop::new().flow("wbs-rack-m466-41")),
            _ => None,
        });
        let receive = |slot: &str, flow: &str| post_one("rx", json!({ slot: flow }));
        let error = receive("line1", "coms-test-ndi-rx1").unwrap_err();
        assert!(error.contains("through wbs-coms-stn1"), "{error}");
        assert!(receive("stn1", "coms-test-ndi-rx2").unwrap_err().contains("TURRET 1"));
        assert!(receive("stn2", "coms-test-ndi-rx2").is_ok(), "another turret's chain is not a loop");
        assert!(receive("line1", "coms-test-clean").is_ok());
        receive("stn2", "").unwrap();
        receive("line1", "").unwrap();
    }

    #[test]
    fn ifb_interrupt_order() {
        let reply = post_one("ifb", json!({"n": 2, "order": ["line3", "TB1", "", "PARTY", "MXL67-2"]})).unwrap();
        assert_eq!(reply["ifb"][1]["order"], json!(["LINE3", "TB1", "", "PARTY", "MXL67-2"]));
        assert_eq!(reply["ifb"][1]["bus"], json!("LINE3"), "bus is the first of the order");
        assert_eq!(post_one("ifb", json!({"n": 2, "slot": 3, "input": "TB4"})).unwrap()["ifb"][1]["order"][2], json!("TB4"));
        assert!(post_one("ifb", json!({"n": 2, "slot": 6, "input": "TB4"})).is_err(), "five inputs");
        assert!(post_one("ifb", json!({"n": 1, "slot": 1, "input": "nowhere"})).is_err(), "only buses and sources");
        assert_eq!(ifb_default("TB2"), ["TB2", "TB1", "TB3", "TB4", "PARTY"].map(String::from));
    }

    #[test]
    fn devices_master_lines_panels_turrets_ifbs_matrix() {
        let devices = devices_of(&Coms::new());
        let ids: Vec<&str> = devices.iter().map(|device| device.id.as_str()).collect();
        let mut want = vec!["m451".to_string()];
        for prefix in ["line", "pnl", "stn", "ifb"] {
            want.extend((1..=8).map(|number| format!("{prefix}{number}")));
        }
        want.push("matrix".into());
        assert_eq!(ids, want);
        let kind = |id: &str| devices.iter().find(|device| device.id == id).unwrap().kind.clone();
        assert_eq!([kind("m451"), kind("line3"), kind("ifb8"), kind("matrix")], ["intercom-master", "intercom-line", "ifb", "matrix"]);
        assert_eq!(devices[1].writes, ["wbs-coms-line1"]);
    }

    #[test]
    fn eight_ifbs_each_with_a_return() {
        let reply = status();
        assert_eq!(reply["ifb"].as_array().unwrap().len(), IFBS);
        assert_eq!(reply["ifb"][7]["flow"], json!(flow_id("ifb8")));
        assert_eq!(reply["ifb"][4]["order"][0], json!("TB1"), "IFB 5 starts on TB1 again");
        assert_eq!(post_one("ifb", json!({"n": 8, "depth_db": -12})).unwrap()["ifb"][7]["depth_db"], json!(-12.0));
        assert!(post_one("ifb", json!({"n": 9, "depth_db": -12})).is_err(), "eight IFBs");
        assert_eq!(post_one("rx", json!({"ret3": "wbs-flow-ref-tone"})).unwrap()["ifb"][2]["ret"], json!("wbs-flow-ref-tone"), "IFB 3's return");
    }

    #[test]
    fn announcer_turret_station() {
        let reply = post_one("stn", json!({"n": 5, "mic": false, "spk_db": -6, "hs_l_db": 20})).unwrap();
        let turret = &reply["stn"][4];
        assert_eq!((turret["mic"].clone(), turret["open"].clone()), (json!(false), json!(false)), "MIC OFF shuts the line's mic");
        assert_eq!(turret["hs_l_db"], json!(10.0), "levels top out at +10");
        assert_eq!(turret["flow"], json!("wbs-coms-stn5"));
        assert_eq!(turret["dim_db"], json!(-20.0), "the speaker dim is 20 dB by default");
        assert_eq!(post_one("stn", json!({"n": 5, "dim_db": 6})).unwrap()["stn"][4]["dim_db"], json!(0.0), "the dim tops out at 0 dB (no dim)");
        assert_eq!(post_one("stn", json!({"n": 5, "talkback": true})).unwrap()["stn"][4]["open"], json!(true), "TALKBACK holds it open");
        assert!(post_one("stn", json!({"n": 9})).is_err(), "eight stations");
    }

    #[test]
    fn every_panel_its_own_endpoint() {
        // Three kinds × eight, each with a row and a column.
        for kind in ["LINE", "PNL", "STN"] {
            for number in 1..=8 {
                let endpoint = format!("{kind}{number}");
                assert!(SOURCES.contains(&endpoint.as_str()) && DESTINATIONS.contains(&endpoint.as_str()), "{endpoint} a source and a destination");
                assert!(RECEIVER_SLOTS.contains(&endpoint.to_ascii_lowercase().as_str()), "{endpoint} its own receiver");
                assert_eq!(panel(&endpoint), Some((kind, number)));
            }
        }
        assert_eq!(panel("PNL9"), None);
        assert!(RECEIVER_SLOTS.contains(&"pnlcue8") && cue_slot("PNL8").as_deref() == Some("pnlcue8") && cue_slot("STN1").is_none());
        let reply = post_one("xp", json!({"src": "pnl2", "dst": "stn7", "on": true, "db": -3})).unwrap();
        assert_eq!(reply["xp"]["PNL2>STN7"], json!({"on": true, "db": -3.0}), "a panel talks to a turret");
        assert_eq!(reply["flows"]["PNL2"], json!("wbs-coms-pnl2"));
        assert_eq!(reply["flows"]["STN7"], json!("wbs-coms-stn7"), "a turret's column is its 3-channel flow");
        assert_eq!(reply["stn"][6]["mic_flow"], json!("wbs-coms-mic7"));
        assert!(post_one("xp", json!({"src": "STN3", "dst": "STN3", "on": true})).is_err(), "a turret cannot feed itself");
        let reply = post_one("rx", json!({"stn4": "wbs-flow-ref-tone", "pnl4": "wbs-flow-ref-tone-low"})).unwrap();
        assert_eq!((reply["rx"]["stn4"]["flow"].clone(), reply["rx"]["pnl4"]["flow"].clone()), (json!("wbs-flow-ref-tone"), json!("wbs-flow-ref-tone-low")));
        assert_eq!(reply["stn"][3]["rx"], json!("wbs-flow-ref-tone"));
    }

    /// Checks that a turret is on program while the tally program/<its microphone flow> is true (NDI.WBSps.ca#4).
    #[test]
    fn ndi_program_lights_the_turret() {
        assert_eq!(status()["stn"][2]["program"], json!(false));
        wbs_tally::set("program/wbs-coms-mic3", "PROGRAM · wbs-coms-mic3", "NDI", json!(true), "ndi");
        assert_eq!(status()["stn"][2]["program"], json!(true));
        assert_eq!(status()["stn"][3]["program"], json!(false));
        wbs_tally::set("program/wbs-coms-mic3", "PROGRAM · wbs-coms-mic3", "NDI", json!(false), "ndi");
        assert_eq!(status()["stn"][2]["program"], json!(false));
    }

    /// Checks that a turret is on program while the VISION MIXER has its announcer's camera on air (XTM.WBSps.ca#226).
    #[test]
    fn vision_mixer_camera_lights_the_turret() {
        wbs_tally::set("vmix/program/wbs-coms-mic6", "VISION MIXER · STATION 6 · CAMERA ON AIR", "VISION MIXER", json!(true), "tap");
        assert_eq!(status()["stn"][5]["program"], json!(true));
        wbs_tally::set("vmix/program/wbs-coms-mic6", "VISION MIXER · STATION 6 · CAMERA ON AIR", "VISION MIXER", json!(false), "tap");
        assert_eq!(status()["stn"][5]["program"], json!(false));
    }

    #[test]
    fn mix_minus_for_every_kind_and_own_cues() {
        let mut coms = Coms::new();
        let on = |decibels| Crosspoint { on: true, decibels };
        for endpoint in ["LINE1", "PNL1", "STN1"] {
            coms.crosspoints.insert((endpoint.into(), "PARTY".into()), on(0.0));
        }
        coms.crosspoints.insert(("PROGRAM".into(), "PNL2".into()), on(0.0));
        coms.crosspoints.insert(("PROGRAM".into(), "LINE2".into()), on(0.0));
        coms.crosspoints.insert(("PNL3".into(), "STN3".into()), on(-6.0));
        let sample_count = 4;
        let signal = |level: f64| vec![level; sample_count];
        let (line_one, panel_one, turret_one, silence, program, panel_two_cue, panel_three) =
            (signal(0.1), signal(0.2), signal(0.4), signal(0.0), signal(0.5), signal(0.05), signal(0.3));
        let mut sources: BTreeMap<&str, &Vec<f64>> = SOURCES.iter().map(|source| (*source, &silence)).collect();
        sources.insert("LINE1", &line_one);
        sources.insert("PNL1", &panel_one);
        sources.insert("STN1", &turret_one);
        sources.insert("PROGRAM", &program);
        sources.insert("PNL3", &panel_three);
        let cues: BTreeMap<&str, &Vec<f64>> = [("PNL2", &panel_two_cue)].into_iter().collect();
        let mix = mix_block(&coms, &sources, &cues, sample_count);
        let close = |actual: f64, expected: f64| (actual - expected).abs() < 1e-9;
        assert!(close(mix["PARTY"][0], 0.7));
        assert!(close(mix["LINE1"][0], 0.6) && close(mix["PNL1"][0], 0.5) && close(mix["STN1"][0], 0.3), "each hears the party less its own voice");
        assert!(close(mix["PNL2"][0], 0.05), "a panel's own CUE input in place of PROGRAM");
        assert!(close(mix["LINE2"][0], 0.5), "no CUE input: PROGRAM");
        assert!(close(mix["STN3"][0], 0.3 * linear_gain(-6.0)), "a panel into a turret at its level");
        assert!(close(mix["LINE3"][0], 0.0), "LINE 3 is not PNL 3's or STN 3's");
    }

    #[test]
    fn each_turret_has_its_chain() {
        assert_eq!((chain_module(1, 0), chain_module(1, 1), chain_module(1, 2)), ("M467.41".into(), "M462B.41".into(), "M466.41".into()));
        assert_eq!(chain_module(8, 2), "M466.48");
        assert_eq!(chain_source(3, 0), "wbs-coms-stnin3", "the gate takes the turret's mic send");
        assert_eq!(chain_source(3, 1), "wbs-rack-m467-43", "the EQ the gate's output");
        assert_eq!(chain_source(3, 2), "wbs-rack-m462b-43", "the compressor the EQ's");
        let reply = status();
        assert_eq!(reply["stn"][2]["chain"], json!(["M467.43", "M462B.43", "M466.43"]));
        assert!(post_one("rx", json!({"stn3": "wbs-rack-m466-43"})).is_err(), "a turret's mic never its own chain's output");
        assert!(post_one("rx", json!({"stn3": "wbs-rack-m467-44"})).is_ok(), "another turret's chain is any flow");
        post_one("rx", json!({"stn3": ""})).unwrap();
    }

    #[test]
    fn an_old_save_loads() {
        // Before each panel was its own endpoint, the turret was the far end of LINE 2.
        let mut coms = Coms::new();
        load(&mut coms, &json!({
            "rx": {"line2": "wbs-flow-bit-spitter", "line3": ""},
            "xp": {"TALK>LINE2": {"on": true, "db": -4}, "PROGRAM>LINE2": {"on": false, "db": 0}, "LINE5>LINE2": {"on": true, "db": 0}},
            "stn": [{}, {"mic": false, "spk_db": -12}],
        }));
        assert_eq!(coms.receivers.get("stn2").map(String::as_str), Some("wbs-flow-bit-spitter"), "the turret's mic: its line's receiver");
        assert!(!coms.receivers.contains_key("stn3"), "an empty receiver not copied");
        assert!(coms.crosspoint("TALK", "STN2").on && coms.crosspoint("TALK", "STN2").decibels == -4.0, "it hears what its line heard");
        assert!(coms.crosspoint("LINE5", "STN2").on && !coms.crosspoint("PROGRAM", "STN2").on);
        assert!(coms.crosspoint("TALK", "LINE2").on, "the line keeps its own");
        assert!(!coms.turrets[1].microphone_on && coms.turrets[1].speaker_decibels == -12.0, "the turret's levels kept, its mic OFF");
        // A save of this layout loads as it is.
        let mut coms = Coms::new();
        load(&mut coms, &json!({"layout": LAYOUT, "rx": {"line2": "x"}, "xp": {"TALK>LINE2": {"on": true, "db": 0}}}));
        assert!(!coms.receivers.contains_key("stn2") && !coms.crosspoint("TALK", "STN2").on);
    }

    #[test]
    fn a_restart_leaves_every_turret_microphone_off() {
        // A saved `MIC ON` does not come back (COMS#4): the levels do, the microphone is `OFF`.
        let mut coms = Coms::new();
        assert!(coms.turrets[3].microphone_on, "a line with no turret and no save talks as it always did");
        load(&mut coms, &json!({"layout": LAYOUT, "rx": {"stn4": "wbs-flow-x"},
            "stn": [{"mic": true, "spk_db": -6}, {"mic": false}]}));
        assert!(!coms.turrets[0].microphone_on && coms.turrets[0].speaker_decibels == -6.0, "a saved MIC ON loads as OFF, its level kept");
        assert!(!coms.turrets[1].microphone_on, "a saved MIC OFF stays OFF");
        assert!(!coms.turrets[3].microphone_on && !coms.turrets[3].open(), "a patched turret with no saved state starts OFF");
        assert!(coms.turrets[5].microphone_on, "an unpatched line with no saved state keeps its default");
    }

    #[test]
    fn the_speaker_dim_loads() {
        // COMS#3: the depth of each turret's speaker dim comes back from coms.json, inside -60 … 0 decibels.
        let mut coms = Coms::new();
        load(&mut coms, &json!({"layout": LAYOUT, "stn": [{"dim_db": -12}, {"dim_db": -90}, {}]}));
        assert!(coms.turrets[0].dim_decibels == -12.0 && coms.turrets[1].dim_decibels == -60.0 && coms.turrets[2].dim_decibels == -20.0);
    }
}
