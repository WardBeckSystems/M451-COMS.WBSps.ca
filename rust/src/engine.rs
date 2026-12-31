// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The COMS engine: the 48 kHz worker thread that reads the receivers, runs the M451, the matrix, the turrets and the
//! IFBs, and writes each output flow.
//!
//! The opener thread of the engine (coms-open: wbs_rackio opener.rs, clerk.rs) opens the flows and the sound cards, so that a pass
//! opens no file and allocates nothing (WardBeckSystems/WBSps.ca-Site-building-tools#64).
//!
//! Why a separate file: the audio loop is one job, apart from the API (Application Programming Interface) (lib.rs), the receivers (inputs.rs), the chains
//! (chain.rs) and the store (store.rs). plugin.rs calls `start` (re-exported from lib.rs).

use crate::chain::wire_chains;
use crate::clerk::MatrixClerk;
use crate::endpoint::{receive_flow, start_local};
use crate::inputs::{InputShare, ReceiverInput};
use crate::store::restore;
use crate::turret::turret_into;
use crate::{cue_slot, flow_id, linear_gain, own_flow, panel, state, Coms, Ifb, DESTINATIONS, IFBS, IFB_BUSES, IFB_HOLD_SECONDS, IFB_KEY_DBFS, IFB_ORDER, KINDS, LINES, RATE, ROUTER, RECEIVER_SLOTS, SLATE_DBFS, SLATE_HERTZ, SOURCES};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::block_loop::{self, BlockWorker, Every};
use wbs_rackio::opener::Opener;
use wbs_rackio::pace::Pace;
use wbs_rackio::{lock, MAXIMUM_BLOCK, RING_SECONDS};

/// Makes and registers an MXL (Media eXchange Layer) output flow wbs-coms-<id> with `channel_count` channels at 48 kHz. Why: each COMS output is a flow
/// that the router and the receivers can take.
pub(crate) fn open(id: &str, label: &str, channel_count: usize) -> Arc<MxlFlow> {
    let mxl_engine = engine();
    let flow = Arc::new(MxlFlow::new(&mxl_engine.shared_memory_base_folder(), &mxl_engine.domain_id(), &flow_id(id), label, RATE, channel_count, RATE as usize * RING_SECONDS, 256, "rack"));
    wbs_mxl::register_flow(flow.clone());
    flow
}

/// Starts the engine once: it loads coms.json, starts the worker and wires the turrets' chains after 2 s.
///
/// Why: the plugin starts it when the MXL engine is up. The clock of this machine sets the 48 kHz rate.
pub fn start() {
    restore();
    std::thread::Builder::new().name("coms".into()).spawn(worker).ok();
    // The 24 endpoints (lines, panels, turrets): threads here, or their own processes in a split Tap (endpoint.rs).
    start_local();
    // In a split Tap the endpoint processes start on their first want (Tap #38).
    crate::endpoint::wake_split();
    // Wire the turrets' chains when the racks are up and the microphone sends exist.
    // Named, so the COMPUTER SPREAD bills it to COMS (Ward-Beck-Audio-Tap#29).
    std::thread::Builder::new()
        .name("coms-wire".into())
        .spawn(|| {
            std::thread::sleep(Duration::from_secs(2));
            wire_chains();
        })
        .ok();
}

/// The output flows of the engine, open and registered. Why: the worker writes each one every pass.
struct Outputs {
    /// One for each of `DESTINATIONS` (None: a destination with no flow of its own).
    destinations: Vec<Option<Arc<MxlFlow>>>,
    /// The send of each IFB (Interruptible Foldback).
    ifb_sends: Vec<Arc<MxlFlow>>,
    /// The speaker and headset of each announcer's turret.
    turrets: Vec<Arc<MxlFlow>>,
    /// The microphone of each announcer alone.
    microphones: Vec<Arc<MxlFlow>>,
}

/// Opens every output flow: the destinations, the IFB sends, the turrets and the announcers' microphones.
fn open_outputs() -> Outputs {
    let destinations: Vec<Option<Arc<MxlFlow>>> = DESTINATIONS
        .iter()
        .map(|destination| {
            let label = match *destination {
                "PARTY" => "COMS Party Bus".to_string(),
                destination if destination.starts_with("TB") => format!("COMS Talk Bus {}", &destination[2..]),
                destination if destination.starts_with("AUX") => format!("COMS Talk to AUX {}", &destination[3..]),
                destination if destination.starts_with("ZONE") => format!("COMS Talk to ZONE {}", &destination[4..]),
                destination if !own_flow(destination) => return None,
                destination => match panel(destination) {
                    Some(("PNL", number)) => format!("COMS Panel {number} Transmit"),
                    Some((_, number)) => format!("COMS Line {number} Transmit"),
                    None => format!("COMS {destination}"),
                },
            };
            Some(open(destination, &label, 1))
        })
        .collect();
    let ifb_sends = (1..=IFBS).map(|number| open(&format!("ifb{number}"), &format!("IFB SEND {number}"), 2)).collect();
    let turrets = (1..=LINES).map(|number| open(&format!("stn{number}"), &format!("M7886 Announcer {number} (speaker, headset L, R)"), 3)).collect();
    // The voice of each announcer alone (user, 2026-12-06: "all the announcers should feed this by default"; the
    // POD16s of the P160, SUB MODULE - P160.WBSps.ca/rust start): its own receive (`stn<n>`) while `MIC ON` is latched or TALKBACK
    // held, on wbs-coms-mic1 … 8.
    let microphones = (1..=LINES).map(|number| open(&format!("mic{number}"), &format!("M7886 Announcer {number} Mic"), 1)).collect();
    // The raw microphone of each turret goes out to its chain, and comes back, in its endpoint (endpoint.rs).
    Outputs { destinations, ifb_sends, turrets, microphones }
}

/// The receivers of the engine, the block of each (two channels: mono in [0], or stereo), kept from pass to pass, and
/// the places that the mix looks them up by.
struct Inputs {
    /// Each receiver in the order of `RECEIVER_SLOTS`.
    receivers: Vec<ReceiverInput>,
    receiver_blocks: Vec<[Vec<f64>; 2]>,
    /// The router's transmitters, in the order of `ROUTER`.
    router: Vec<ReceiverInput>,
    router_blocks: Vec<[Vec<f64>; 2]>,
    /// What the endpoint of each panel sends back: line1 …, pnl1 …, stn1 ….
    endpoints: Vec<ReceiverInput>,
    endpoint_blocks: Vec<[Vec<f64>; 2]>,
    /// The place in `receivers` of each IFB (Interruptible Foldback) program.
    ifb_receivers: Vec<usize>,
    /// The place in `receivers` of each IFB return.
    return_receivers: Vec<usize>,
    /// The own CUE input of each destination that has one: its slot and its place in `receivers`.
    cue_receivers: Vec<Option<(String, usize)>>,
    /// The place in `DESTINATIONS` of each IFB.
    ifb_destinations: Vec<usize>,
    /// The place in `DESTINATIONS` of the first turret's mix.
    turret_destination: usize,
    turret_slots: Vec<String>,
    /// For each of `receivers`: a panel's, which its endpoint reads (endpoint.rs).
    is_panel: Vec<bool>,
}

impl Inputs {
    /// Makes every receiver, none of them open yet. `shares` has one for each place of the opener.
    fn new(shares: &[Arc<InputShare>]) -> Inputs {
        // Each receiver in the order of `RECEIVER_SLOTS`, with its block (two channels: mono in [0], or stereo), kept from pass to pass.
        let receivers: Vec<ReceiverInput> = RECEIVER_SLOTS.iter().zip(shares).map(|(slot, share)| ReceiverInput::new(slot, "", share.clone())).collect();
        let (router_shares, endpoint_shares) = shares[RECEIVER_SLOTS.len()..].split_at(ROUTER.len());
        let receiver_blocks: Vec<[Vec<f64>; 2]> = RECEIVER_SLOTS.iter().map(|_| [Vec::new(), Vec::new()]).collect();
        // The router's transmitters: always read (a missing one is silence, not an error).
        let router: Vec<ReceiverInput> = ROUTER.iter().zip(router_shares).map(|((slot, flow), share)| ReceiverInput::new(slot, flow, share.clone())).collect();
        let router_blocks: Vec<[Vec<f64>; 2]> = ROUTER.iter().map(|_| [Vec::new(), Vec::new()]).collect();
        // The receiver slot of each panel: line1 … 8, pnl1 … 8, stn1 … 8 (the order of SOURCES), and its place in `RECEIVER_SLOTS`.
        let slots: Vec<String> = KINDS.iter().flat_map(|slot| (1..=LINES).map(move |number| format!("{}{number}", slot.to_ascii_lowercase()))).collect();
        // Each panel's receive comes from its endpoint (its own thread or process): `wbs-coms-<slot>rx`, in the order of
        // `slots`. A missing one is silence.
        let endpoints: Vec<ReceiverInput> = slots.iter().zip(endpoint_shares).map(|(slot, share)| ReceiverInput::new(slot, &receive_flow(slot), share.clone())).collect();
        let endpoint_blocks: Vec<[Vec<f64>; 2]> = slots.iter().map(|_| [Vec::new(), Vec::new()]).collect();
        // The program and the return of each IFB (Interruptible Foldback), the own CUE input of each destination, in `RECEIVER_SLOTS`; the IFB destinations.
        let ifb_receivers: Vec<usize> = (1..=IFBS).map(|number| receiver_index(&format!("ifb{number}"))).collect();
        let return_receivers: Vec<usize> = (1..=IFBS).map(|number| receiver_index(&format!("ret{number}"))).collect();
        let cue_receivers: Vec<Option<(String, usize)>> = DESTINATIONS.iter().map(|destination| cue_slot(destination).map(|cue| { let place = receiver_index(&cue); (cue, place) })).collect();
        let ifb_destinations: Vec<usize> = (1..=IFBS).map(|number| destination_index(&format!("IFB{number}"))).collect();
        let turret_destination = destination_index("STN1");
        let turret_slots: Vec<String> = (1..=LINES).map(|number| format!("stn{number}")).collect();
        let is_panel = RECEIVER_SLOTS.iter().map(|slot| slots.iter().any(|panel_slot| panel_slot == slot)).collect();
        Inputs { receivers, receiver_blocks, router, router_blocks, endpoints, endpoint_blocks, ifb_receivers, return_receivers, cue_receivers, ifb_destinations, turret_destination, turret_slots, is_panel }
    }
}

/// The M451: the keyed microphones through the compressor, the level and the slate, and the talk block that it makes.
struct Talk {
    block: Vec<f64>,
    /// The envelope of the compressor and the phase of the slate tone, kept from pass to pass.
    envelope: f64,
    phase: f64,
    attack: f64,
    release: f64,
}

impl Talk {
    /// Makes the M451 at rest.
    fn new() -> Talk {
        Talk { block: Vec::new(), envelope: 0.0, phase: 0.0, attack: 1.0 - (-1.0 / (0.001 * RATE as f64)).exp(), release: 1.0 - (-1.0 / (1.0 * RATE as f64)).exp() }
    }

    /// Makes `sample_count` samples of talk from the `operator` and `producer` microphones whose keys are held, and the
    /// slate. Tells the state the gain reduction.
    fn run(&mut self, coms: &mut Coms, operator: &[f64], producer: &[f64], sample_count: usize) {
        let (threshold, level) = (coms.threshold_decibels, linear_gain(coms.level_decibels));
        self.block.clear();
        self.block.resize(sample_count, 0.0);
        let mut most_reduction = 0.0f64;
        // No key held and no slate: the talk is silence, and the envelope only falls. Why: a log10 for each sample
        // of silence, 48,000 a second, on an idle Tap (Tap #38). The fall is the same as sample by sample.
        let keyed = coms.operator_talk || coms.producer_talk || coms.slate;
        if !keyed {
            self.envelope *= (1.0 - self.release).powi(sample_count as i32);
        }
        for sample_index in (0..sample_count).filter(|_| keyed) {
            let mut sample = 0.0;
            if coms.operator_talk { sample += operator[sample_index]; }
            if coms.producer_talk { sample += producer[sample_index]; }
            let magnitude = sample.abs();
            self.envelope += (magnitude - self.envelope) * if magnitude > self.envelope { self.attack } else { self.release };
            let over = 20.0 * self.envelope.max(1e-9).log10() - threshold;
            let reduction = if over > 0.0 { (over * (1.0 - 1.0 / 5.0)).min(30.0) } else { 0.0 };
            most_reduction = most_reduction.max(reduction);
            let mut output = sample * linear_gain(-reduction) * level;
            if coms.slate {
                self.phase = (self.phase + SLATE_HERTZ / RATE as f64) % 1.0;
                output += linear_gain(SLATE_DBFS) * (std::f64::consts::TAU * self.phase).sin();
            }
            self.block[sample_index] = output;
        }
        coms.gain_reduction_decibels = most_reduction;
    }
}

/// The block of each source of the matrix, in the order of SOURCES: TALK, PROGRAM, the 24 panels, the router's
/// transmitters.
struct SourceBlocks<'a> {
    talk: &'a [f64],
    program: &'a [f64],
    endpoints: &'a [[Vec<f64>; 2]],
    router: &'a [[Vec<f64>; 2]],
}

impl<'a> SourceBlocks<'a> {
    /// Gives the block of source `index` of SOURCES.
    fn get(&self, index: usize) -> &'a [f64] {
        match index {
            0 => self.talk,
            1 => self.program,
            index if index < 2 + 3 * LINES => &self.endpoints[index - 2][0],
            index => &self.router[index - 2 - 3 * LINES][0],
        }
    }

    /// Sets the meter of each source.
    fn meter(&self, coms: &mut Coms) {
        for (index, name) in SOURCES.iter().enumerate() {
            set_peak(&mut coms.source_peak, name, peak(self.get(index)));
        }
    }
}

impl Inputs {
    /// Starts each receiver from its head. Why: what came while the Tap slept is old audio.
    fn restart(&mut self) {
        for input in self.receivers.iter_mut().chain(self.router.iter_mut()).chain(self.endpoints.iter_mut()) {
            input.restart();
        }
    }

    /// Wants the flow of each receiver whose source in `sources` is another one now. Tells if a sound card is awaited.
    ///
    /// Why: the opener thread opens it, and tells the errors and the labels (clerk.rs).
    fn follow_receivers(&mut self, sources: &BTreeMap<String, String>, opener: &mut Opener, now: Instant) -> bool {
        let mut awaits_card = false;
        for (place, input) in self.receivers.iter_mut().enumerate() {
            // A panel's receiver is its endpoint's (endpoint.rs).
            if self.is_panel[place] {
                continue;
            }
            let want = sources.get(RECEIVER_SLOTS[place]).map_or("", String::as_str);
            if input.source != want {
                if let Some(reader) = input.reader.take() {
                    opener.give_back(reader);
                }
                input.change(want);
                opener.want(place, if input.wants_card() { "" } else { want }, now);
            }
            awaits_card |= input.wants_card() && !input.has_card();
        }
        awaits_card
    }

    /// Gives the return at `index`: the router's transmitters, then the endpoints.
    fn return_at(&mut self, index: usize) -> &mut ReceiverInput {
        let router_count = self.router.len();
        if index < router_count { &mut self.router[index] } else { &mut self.endpoints[index - router_count] }
    }

    /// Wants the router and endpoint returns that are not open: at most REOPENS of them a second, in turn from `cursor`.
    ///
    /// Why: an asleep endpoint (#38: it starts on its first want) never makes its flow, and each miss scans every
    /// MXL domain; 24 misses a second were too much work for nothing.
    fn reopen_returns(&mut self, cursor: &mut usize, opener: &mut Opener, now: Instant) {
        const REOPENS: usize = 2;
        let count = self.router.len() + self.endpoints.len();
        // Those of the last turn that were not found wait for their next turn.
        for index in 0..count {
            let place = RECEIVER_SLOTS.len() + index;
            if self.return_at(index).reader.is_none() && !opener.source(place).is_empty() {
                opener.want(place, "", now);
            }
        }
        let first = *cursor;
        let mut wanted = 0;
        for index in (0..count).map(|offset| (first + offset) % count) {
            let input = self.return_at(index);
            if input.reader.is_some() {
                continue;
            }
            opener.want(RECEIVER_SLOTS.len() + index, &input.source, now);
            *cursor = index + 1;
            wanted += 1;
            if wanted == REOPENS {
                return;
            }
        }
    }

    /// Gives back the flows that are gone, and takes those that were opened, each from its head.
    fn meet(&mut self, opener: &mut Opener, now: Instant) {
        for (place, input) in self.receivers.iter_mut().chain(self.router.iter_mut()).chain(self.endpoints.iter_mut()).enumerate() {
            if let Some(gone) = input.reader.take_if(|reader| reader.is_let_go()) {
                opener.again(place, gone, now);
            }
        }
        opener.meet(|place, opened| {
            let input = match place.checked_sub(RECEIVER_SLOTS.len()) {
                None => &mut self.receivers[place],
                Some(index) => self.return_at(index),
            };
            input.take_reader(opened)
        });
    }

    /// Reads one block of `sample_count` samples of each receiver: the IFB programs stereo, the others mono.
    fn take_blocks(&mut self, sample_count: usize) {
        for (place, (input, block)) in self.receivers.iter_mut().zip(self.receiver_blocks.iter_mut()).enumerate() {
            input.take_into(sample_count, self.ifb_receivers.contains(&place), block);
        }
        for (input, block) in self.router.iter_mut().zip(self.router_blocks.iter_mut()) {
            input.take_into(sample_count, false, block);
        }
        // Each panel's receive, as its endpoint made it (A/B failover, a turret's chain: endpoint.rs).
        for (input, block) in self.endpoints.iter_mut().zip(self.endpoint_blocks.iter_mut()) {
            input.take_into(sample_count, false, block);
        }
    }

    /// Writes the microphone of each announcer: its own receive is heard only while `MIC ON` is latched or TALKBACK
    /// held. Tells if one carries sound.
    fn write_microphones(&mut self, coms: &Coms, outputs: &[Arc<MxlFlow>]) -> bool {
        let mut microphone_heard = false;
        for turret_index in 0..LINES {
            let block = &mut self.endpoint_blocks[2 * LINES + turret_index][0];
            if !coms.turrets[turret_index].open() { block.fill(0.0); }
            microphone_heard |= peak(block) > wbs_rackio::pace::QUIET;
            wbs_mxl::write_planar(&outputs[turret_index], std::slice::from_ref(block));
        }
        microphone_heard
    }
}

/// The blocks that the mix makes, kept from pass to pass (no allocation per pass: docs/ELASTIC-DSP.md R4).
struct Buses {
    silent: Vec<f64>,
    mix: Vec<Vec<f64>>,
    party: Vec<f64>,
    turret_block: [Vec<f64>; 3],
    ifb_block: [Vec<f64>; 2],
}

impl Buses {
    /// Makes the empty blocks.
    fn new() -> Buses {
        Buses { silent: Vec::new(), mix: DESTINATIONS.iter().map(|_| Vec::new()).collect(), party: Vec::new(), turret_block: [Vec::new(), Vec::new(), Vec::new()], ifb_block: [Vec::new(), Vec::new()] }
    }

    /// Mixes the matrix, sets the meter of each destination and writes its flow.
    fn run_matrix(&mut self, coms: &mut Coms, sources: &SourceBlocks, inputs: &Inputs, outputs: &[Option<Arc<MxlFlow>>], sample_count: usize) {
        self.silent.clear();
        self.silent.resize(sample_count, 0.0);
        // The own CUE input of a line or panel, when it has one, in place of PROGRAM.
        let cue = |destination: usize| -> Option<&[f64]> {
            let (cue, place) = inputs.cue_receivers[destination].as_ref()?;
            coms.receivers.get(cue).is_some_and(|flow| !flow.is_empty()).then(|| inputs.receiver_blocks[*place][0].as_slice())
        };
        mix_into(coms, &|index| sources.get(index), &cue, sample_count, &mut self.mix, &mut self.party);
        for (place, destination) in DESTINATIONS.iter().enumerate() {
            set_peak(&mut coms.destination_peak, destination, peak(&self.mix[place]));
            if let Some(output) = &outputs[place] {
                wbs_mxl::write_planar(output, std::slice::from_ref(&self.mix[place]));
            }
        }
    }

    /// Writes each turret: it hears its own `STN n` mix, the speaker and the two headset sides at their levels. The
    /// speaker is dimmed while the turret's patched microphone is open (COMS#3, turret.rs).
    fn run_turrets(&mut self, coms: &mut Coms, inputs: &Inputs, outputs: &[Arc<MxlFlow>]) {
        for (turret_index, output) in outputs.iter().enumerate() {
            let patched = coms.receivers.get(&inputs.turret_slots[turret_index]).is_some_and(|flow| !flow.is_empty());
            turret_into(&mut coms.turrets[turret_index], &self.mix[inputs.turret_destination + turret_index], patched, &mut self.turret_block);
            coms.turrets[turret_index].peak = self.turret_block.iter().map(|channel| peak(channel)).fold(0.0, f64::max);
            wbs_mxl::write_planar(output, &self.turret_block);
        }
    }

    /// Runs the IFBs: each input of the order is a gate that is open while it talks. The first open input is heard over
    /// the program, and the program goes down while one is open.
    fn run_ifbs(&mut self, coms: &mut Coms, sources: &SourceBlocks, inputs: &Inputs, outputs: &[Arc<MxlFlow>], sample_count: usize) {
        for (ifb_index, place) in inputs.return_receivers.iter().enumerate() { coms.return_peak[ifb_index] = peak(&inputs.receiver_blocks[*place][0]); }
        for ifb_index in 0..IFBS {
            let ifb = &mut coms.ifb[ifb_index];
            let low = linear_gain(ifb.depth_decibels);
            let signals = ifb_signals(ifb, &self.mix, &self.silent, sources);
            gate_ifb(ifb, &signals, sample_count);
            let talk: &[f64] = ifb.live.map(|slot| signals[slot]).unwrap_or(&self.silent);
            // The matrix's own crosspoints into this IFB are always heard. The program goes down while they talk.
            let direct = &self.mix[inputs.ifb_destinations[ifb_index]];
            let target = if ifb.live.is_some() || peak(direct) > linear_gain(IFB_KEY_DBFS) { low } else { 1.0 };
            let program = &inputs.receiver_blocks[inputs.ifb_receivers[ifb_index]];
            duck_into(ifb, program, [talk, direct], target, sample_count, &mut self.ifb_block);
            coms.ifb_peak[ifb_index] = peak(&self.ifb_block[0]).max(peak(&self.ifb_block[1]));
            wbs_mxl::write_planar(&outputs[ifb_index], &self.ifb_block);
        }
    }

    /// Tells if a destination carries sound.
    fn heard(&self) -> bool {
        self.mix.iter().any(|block| peak(block) > wbs_rackio::pace::QUIET)
    }
}

/// Gives the block of each input of an IFB's interrupt order: a talk bus, the party bus, a source, or silence.
fn ifb_signals<'a>(ifb: &Ifb, mix: &'a [Vec<f64>], silent: &'a [f64], sources: &SourceBlocks<'a>) -> [&'a [f64]; IFB_ORDER] {
    std::array::from_fn(|slot| {
        let input = ifb.order[slot].as_str();
        if IFB_BUSES.contains(&input) {
            mix[destination_index(input)].as_slice()
        } else {
            SOURCES.iter().position(|source| *source == input).map_or(silent, |index| sources.get(index))
        }
    })
}

/// Holds open each gate of an IFB whose input talks, and picks the first open one.
fn gate_ifb(ifb: &mut Ifb, signals: &[&[f64]; IFB_ORDER], sample_count: usize) {
    let hot: [bool; IFB_ORDER] = std::array::from_fn(|slot| peak(signals[slot]) > linear_gain(IFB_KEY_DBFS));
    for slot in 0..IFB_ORDER {
        ifb.hold[slot] = if hot[slot] && !ifb.order[slot].is_empty() { IFB_HOLD_SECONDS * RATE as f64 } else { (ifb.hold[slot] - sample_count as f64).max(0.0) };
    }
    ifb.live = (0..IFB_ORDER).find(|slot| ifb.hold[*slot] > 0.0);
}

/// Makes the two channels of an IFB send: the program on its ramp towards `target`, plus the talk and the direct mix.
fn duck_into(ifb: &mut Ifb, program: &[Vec<f64>; 2], [talk, direct]: [&[f64]; 2], target: f64, sample_count: usize, out: &mut [Vec<f64>; 2]) {
    let (down, up) = (1.0 / (0.01 * RATE as f64), 1.0 / (0.5 * RATE as f64));
    for block in out.iter_mut() {
        block.clear();
        block.resize(sample_count, 0.0);
    }
    for sample_index in 0..sample_count {
        ifb.program_gain = if ifb.program_gain > target { (ifb.program_gain - down).max(target) } else { (ifb.program_gain + up).min(target) };
        for channel in 0..2 {
            out[channel][sample_index] = program[channel][sample_index] * ifb.program_gain + talk[sample_index] + direct[sample_index];
        }
    }
}

/// What the engine's thread keeps from one pass to the next.
///
/// Why: `pass` (wbs_rackio `BlockWorker`) does one block and comes back, so a test can drive the mix one pass at a time.
struct Mixer {
    outputs: Outputs,
    inputs: Inputs,
    talk: Talk,
    buses: Buses,
    dropouts: &'static wbs_rackio::dropouts::Counts,
    /// The time up to which the blocks are made.
    clock: Instant,
    /// The monotonic clock. A test gives its own.
    now: fn() -> Instant,
    opener: Opener,
    /// Looks at the wanted receivers each second.
    tries: Every,
    /// Asks for a sound card that is not open yet, until it is.
    card_tries: Every,
    awaits_card: bool,
    /// The next router / endpoint return to want (see `Inputs::reopen_returns`).
    cursor: usize,
    /// The pace: 5 milliseconds while sound comes in or goes out, 20 milliseconds once all was silent for 4 s
    /// (Ward-Beck-Audio-Tap#38). Why: with nothing routed the matrix mixed silence 200 times a second, 4-7 % of one core on
    /// an idle Tap.
    pace: Pace,
    /// The wait that the last look at the pace gave.
    wait: Duration,
}

impl Mixer {
    /// Opens the output flows and makes every receiver, none of them open yet.
    fn new(now: fn() -> Instant, opener: Opener, shares: &[Arc<InputShare>]) -> Mixer {
        let outputs = open_outputs();
        wbs_log::information("coms", "COMS: talk buses, lines, party bus and IFBs transmitting");
        Mixer {
            outputs,
            inputs: Inputs::new(shares),
            talk: Talk::new(),
            buses: Buses::new(),
            dropouts: wbs_rackio::dropouts::counter("coms"),
            clock: now(),
            now,
            opener,
            tries: Every::new(Duration::from_secs(1)),
            card_tries: Every::new(Duration::from_millis(100)),
            awaits_card: false,
            cursor: 0,
            pace: Pace::new(now(), Duration::from_millis(5), wbs_rackio::pace::MIXER_REST),
            wait: Duration::from_millis(5),
        }
    }

    /// Follows the wanted receivers when they change, and each second, and takes what was opened. The state lock is held only
    /// to compare them: the opener thread opens the flows, and gives back the labels and errors
    /// (WBSps.ca-Site-building-tools#42, #64).
    fn reopen(&mut self) {
        let now = (self.now)();
        let is_due = {
            let mut coms = lock(state());
            if coms.dirty {
                self.pace.wake(now); // a change by the user runs at the short pace at once
                self.tries.now();
                coms.dirty = false;
            }
            let is_due = self.tries.due(now);
            if is_due {
                self.awaits_card = self.inputs.follow_receivers(&coms.receivers, &mut self.opener, now);
            }
            is_due
        };
        if is_due {
            self.inputs.reopen_returns(&mut self.cursor, &mut self.opener, now);
        }
        if self.awaits_card && self.card_tries.due(now) {
            self.opener.ask();
        }
        self.inputs.meet(&mut self.opener, now);
    }

    /// Mixes one block of `sample_count` samples from the blocks that were read, and writes every output. Tells if
    /// something is heard.
    ///
    /// Sound out (a destination, an IFB, an announcer's microphone) or a slate keeps the short pace. Why outputs only: a
    /// source that no crosspoint takes (a tone on a router transmitter) is no work.
    fn mix_and_write(&mut self, sample_count: usize) -> bool {
        let mut coms = lock(state());
        let microphone_heard = self.inputs.write_microphones(&coms, &self.outputs.microphones);
        let blocks = &self.inputs.receiver_blocks;
        self.talk.run(&mut coms, &blocks[receiver_index("op")][0], &blocks[receiver_index("prod")][0], sample_count);
        let sources = SourceBlocks { talk: &self.talk.block, program: &blocks[receiver_index("program")][0], endpoints: &self.inputs.endpoint_blocks, router: &self.inputs.router_blocks };
        sources.meter(&mut coms);
        self.buses.run_matrix(&mut coms, &sources, &self.inputs, &self.outputs.destinations, sample_count);
        self.buses.run_turrets(&mut coms, &self.inputs, &self.outputs.turrets);
        self.buses.run_ifbs(&mut coms, &sources, &self.inputs, &self.outputs.ifb_sends, sample_count);
        coms.slate || microphone_heard || self.buses.heard() || coms.ifb_peak.iter().any(|peak_level| *peak_level > wbs_rackio::pace::QUIET)
    }
}

impl BlockWorker for Mixer {
    /// Starts from now, with each receiver at its head. Why: what came while the Tap slept is old audio.
    fn resume(&mut self) {
        self.dropouts.rest();
        self.clock = (self.now)();
        self.inputs.restart();
    }

    /// Looks at the pace and the deadline, waits while the Tap sleeps, and opens the receivers again when due.
    ///
    /// Why the demand wait is here and not in the shared loop (`SLEEPS_WITH_THE_TAP`): it comes after the look at the
    /// pace and the dropout count of the pass, as it always did here.
    fn rewire(&mut self) {
        self.wait = self.pace.after(false, (self.now)());
        // A pass is due each 5 milliseconds; one 50 milliseconds late has lost its margin (docs/ELASTIC-DSP.md step 1).
        self.dropouts.tick(Duration::from_millis(50));
        // Asleep (#36: nothing needs the Tap): wait here.
        if wbs_rackio::demand::wait_awake() {
            self.resume();
        }
        self.reopen();
    }

    /// Mixes the block that is due and writes every output. Gives the time to wait before the next pass.
    fn mix_block(&mut self) -> Duration {
        let sample_count = (((self.now)().saturating_duration_since(self.clock).as_secs_f64() * RATE as f64) as usize).min(MAXIMUM_BLOCK);
        if sample_count == 0 {
            return self.wait;
        }
        self.clock += Duration::from_secs_f64(sample_count as f64 / RATE as f64);
        self.inputs.take_blocks(sample_count);
        let heard = self.mix_and_write(sample_count);
        self.wait = self.pace.after(heard, (self.now)());
        self.wait
    }
}

/// The places of the engine in its opener: the receivers, the router's transmitters, the endpoints.
const OPENER_PLACES: usize = RECEIVER_SLOTS.len() + ROUTER.len() + 3 * LINES;

/// Makes what the audio thread shares with its clerk, for each place of the opener.
fn input_shares() -> Vec<Arc<InputShare>> {
    (0..OPENER_PLACES).map(|_| Arc::default()).collect()
}

/// Runs the engine until the Tap stops, on this thread, in the loop that the audio workers share (wbs_rackio
/// `block_loop`): each 5 milliseconds it takes the new samples of each receiver, mixes one block and writes each output.
///
/// Why: the intercom must run all the time, also when no face shows. While the Tap sleeps (#36), it waits, then
/// starts again from the head of each receiver.
fn worker() {
    let shares = input_shares();
    let opener = Opener::start("coms-open", OPENER_PLACES, MatrixClerk::new(&shares));
    block_loop::run(
        || {
            let mixer = Mixer::new(Instant::now, opener, &shares);
            std::thread::sleep(mixer.wait); // the first block is due one pass after the start
            mixer
        },
        None,
    );
}

/// Gives the place of receiver `slot` in `RECEIVER_SLOTS`. Why: the engine keeps its receivers in a vector in the order of `RECEIVER_SLOTS`.
fn receiver_index(slot: &str) -> usize {
    RECEIVER_SLOTS.iter().position(|other| *other == slot).expect("a COMS receiver")
}

/// Gives the place of destination `destination` in `DESTINATIONS`. Why: the mix keeps one block for each destination, in this order.
fn destination_index(destination: &str) -> usize {
    DESTINATIONS.iter().position(|other| *other == destination).expect("a COMS destination")
}

/// Sets the peak of `key` in a meter map: in place, a new key only the first time. Why: no String per pass.
fn set_peak(meters: &mut BTreeMap<String, f64>, key: &str, level: f64) {
    match meters.get_mut(key) {
        Some(stored) => *stored = level,
        None => {
            meters.insert(key.to_string(), level);
        }
    }
}

/// Gives the loudest sample of a block (linear). Why: the meters and the IFB gates.
fn peak(block: &[f64]) -> f64 {
    block.iter().fold(0.0f64, |loudest, sample| loudest.max(sample.abs()))
}

/// Mixes one block of the matrix into `mix` (one block for each destination, in the order of `DESTINATIONS`, kept by the
/// caller). Each destination is the sum of its crosspoints that are on, each at its send level. For a line or a
/// panel, PROGRAM is its own CUE input when `cue` gives one. Then the party line: each `LINE`, `PNL` and `STN` on it hears
/// the party minus its own voice (mix-minus). `source_of(index)` gives source `index` of SOURCES; `party` is a buffer for the copy.
///
/// Why: the worker and the tests use it. Only the crosspoints that are on are added. It does not allocate once the
/// buffers have the capacity (docs/ELASTIC-DSP.md R4, Ward-Beck-Audio-Tap#17).
pub(crate) fn mix_into<'a>(
    coms: &Coms,
    source_of: &impl Fn(usize) -> &'a [f64],
    cue: &impl Fn(usize) -> Option<&'a [f64]>,
    sample_count: usize,
    mix: &mut Vec<Vec<f64>>,
    party: &mut Vec<f64>,
) {
    mix.resize_with(DESTINATIONS.len(), Vec::new);
    for block in mix.iter_mut() {
        block.clear();
        block.resize(sample_count, 0.0);
    }
    // Only the crosspoints that are on (most of the 32 × 57 are off), and only sources that carry a sample: adding a
    // block of zeros changes nothing. Why: the pre-routed crosspoints summed silence for every frame on an idle Tap
    // (Ward-Beck-Audio-Tap#38). Each source is looked at once a pass.
    let zero = |block: &[f64]| block.iter().all(|sample| *sample == 0.0);
    let silent: [bool; SOURCES.len()] = std::array::from_fn(|index| zero(source_of(index)));
    // The send level of each source that is on the party line.
    let mut party_sends = [None; SOURCES.len()];
    for ((source, destination), crosspoint) in coms.crosspoints.iter().filter(|(_, crosspoint)| crosspoint.on) {
        if destination == "PARTY" {
            if let Some(source_index) = SOURCES.iter().position(|other| other == source) {
                party_sends[source_index] = Some(crosspoint.decibels);
            }
        }
        if source == destination {
            continue;
        }
        let (Some(destination_index), Some(source_index)) = (DESTINATIONS.iter().position(|other| other == destination), SOURCES.iter().position(|other| other == source)) else { continue };
        let block = match (source == "PROGRAM").then(|| cue(destination_index)).flatten() {
            Some(cue_block) if zero(cue_block) => continue,
            Some(cue_block) => cue_block,
            None if silent[source_index] => continue,
            None => source_of(source_index),
        };
        let gain = linear_gain(crosspoint.decibels);
        for (output, sample) in mix[destination_index].iter_mut().zip(block.iter()) {
            *output += gain * sample;
        }
    }
    party.clear();
    party.extend_from_slice(&mix[destination_index("PARTY")]);
    for (source_index, endpoint) in SOURCES.iter().enumerate().take(2 + 3 * LINES).skip(2) {
        let Some(decibels) = party_sends[source_index] else { continue };
        if silent[source_index] && zero(party) {
            continue; // the party and this voice are silence: nothing to add
        }
        let (gain, own) = (linear_gain(decibels), source_of(source_index));
        let block = &mut mix[destination_index(endpoint)];
        for sample_index in 0..sample_count.min(own.len()) {
            block[sample_index] += party[sample_index] - gain * own[sample_index];
        }
    }
}

/// Mixes one block like `mix_into`, from maps by name, and gives each destination's block by name.
/// Why: the tests set the sources by name.
#[cfg(test)]
pub(crate) fn mix_block(coms: &Coms, sources: &BTreeMap<&str, &Vec<f64>>, cues: &BTreeMap<&str, &Vec<f64>>, sample_count: usize) -> BTreeMap<&'static str, Vec<f64>> {
    let silent = vec![0.0; sample_count];
    let source_by_index = |index: usize| -> &[f64] { sources.get(SOURCES[index]).map_or(silent.as_slice(), |block| block.as_slice()) };
    let cue = |destination: usize| -> Option<&[f64]> { cues.get(DESTINATIONS[destination]).map(|block| block.as_slice()) };
    let (mut mix, mut party) = (Vec::new(), Vec::new());
    mix_into(coms, &source_by_index, &cue, sample_count, &mut mix, &mut party);
    DESTINATIONS.iter().copied().zip(mix).collect()
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod engine_tests;

/// The recorded blocks of a run, the proof that a warm pass allocates nothing, and what comes later.
#[cfg(test)]
#[path = "matrix_tests.rs"]
pub(crate) mod matrix_tests;

/// Drives the engine's `pass` with no thread and reads the samples that come out.
#[cfg(test)]
mod pass_tests {
    use super::*;
    use wbs_rackio::block_loop::BlockWorker;
    use wbs_rackio::{HeldReader, Reader};

    /// Gives the last block of the largest size that was written into flow `id`.
    fn last_block(id: &str) -> Vec<f32> {
        let reader = Reader::open(id).expect("the flow is registered");
        let head = reader.head().expect("the flow was written");
        reader.read((head + reader.ring_length() - MAXIMUM_BLOCK) % reader.ring_length(), MAXIMUM_BLOCK).swap_remove(0)
    }

    /// The receive of announcer 8 comes out on its microphone flow sample by sample while `MIC ON` is latched, and as
    /// silence when it is off.
    #[test]
    fn one_pass_carries_an_announcer_microphone_while_it_is_on() {
        let home = engine();
        let source = Arc::new(MxlFlow::new(&home.shared_memory_base_folder(), &home.domain_id(), "coms-pass-input", "coms-pass-input", RATE, 1, 480_000, 256, "rack"));
        source.set_clock_locked(false);
        source.birth();
        wbs_mxl::register_flow(source.clone());
        let mut mixer = Mixer::new(Instant::now, Opener::new(OPENER_PLACES), &input_shares());
        // The output gets its ring before the block that the test reads, as a reader's want would give it one.
        let out = mixer.outputs.microphones[LINES - 1].clone();
        out.set_clock_locked(false);
        out.birth();
        let endpoint = &mut mixer.inputs.endpoints[3 * LINES - 1];
        endpoint.change(&source.flow_id);
        endpoint.reader = Reader::open(&source.flow_id).and_then(HeldReader::new);
        endpoint.restart();
        let block: Vec<f64> = (0..MAXIMUM_BLOCK).map(|sample_index| sample_index as f64 / MAXIMUM_BLOCK as f64).collect();
        for microphone_on in [true, false] {
            lock(state()).turrets[LINES - 1].microphone_on = microphone_on;
            wbs_mxl::write_planar(&source, std::slice::from_ref(&block));
            mixer.clock = Instant::now() - Duration::from_secs(1); // one block of the largest size is due
            mixer.pass();
            let expected: Vec<f32> = block.iter().map(|sample| if microphone_on { *sample as f32 } else { 0.0 }).collect();
            assert_eq!(last_block(&out.flow_id), expected, "MIC ON {microphone_on}");
        }
        lock(state()).turrets[LINES - 1].microphone_on = true;
    }

    /// Set in the child process that the worker test starts.
    const WORKER_CHILD: &str = "WBS_COMS_WORKER_TEST_CHILD";

    /// The worker sets the engine up (every output flow, every receiver) and carries announcer 1's receive to the
    /// microphone flow. It runs in a process of its own: `worker` never returns, and it registers the same flow ids as the
    /// other tests of this file. The MXL (Media eXchange Layer) rings of a test stand in a private folder.
    #[test]
    fn worker_opens_every_output_and_reads_the_endpoint_receivers() {
        if std::env::var_os(WORKER_CHILD).is_some() {
            return run_worker();
        }
        let status = std::process::Command::new(std::env::current_exe().expect("this test program"))
            .args(["--exact", "engine::pass_tests::worker_opens_every_output_and_reads_the_endpoint_receivers", "--nocapture"])
            .env(WORKER_CHILD, "1")
            .env_remove("WBS_SHM_BASE") // the process then has a private folder for its rings
            .output()
            .expect("the child process runs");
        let text = String::from_utf8_lossy(&status.stdout).into_owned() + &String::from_utf8_lossy(&status.stderr);
        assert!(status.status.success() && text.contains("1 passed"), "{text}");
    }

    /// Waits at most 90 seconds (the worker tries only two missing endpoint flows a second) for `done`, doing `meanwhile` before each look.
    fn wait_for(what: &str, mut meanwhile: impl FnMut(), done: impl Fn() -> bool) {
        let start = Instant::now();
        while !done() {
            assert!(start.elapsed() < Duration::from_secs(90), "waited for {what}");
            meanwhile();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// The body of the worker test, in the child process.
    fn run_worker() {
        let home = engine();
        // announcer 1's endpoint stands in the test: the worker must find it by the id that `Inputs::new` gives
        let source = Arc::new(MxlFlow::new(&home.shared_memory_base_folder(), &home.domain_id(), &receive_flow("stn1"), "test endpoint", RATE, 1, 480_000, 256, "rack"));
        source.set_clock_locked(false);
        source.birth();
        wbs_mxl::register_flow(source.clone());
        lock(state()).turrets[0].microphone_on = true;
        std::thread::spawn(worker);

        let mut wanted: Vec<(String, usize)> = DESTINATIONS.iter().filter(|destination| own_flow(destination)).map(|destination| (flow_id(destination), 1)).collect();
        wanted.extend((1..=IFBS).map(|number| (flow_id(&format!("ifb{number}")), 2)));
        wanted.extend((1..=LINES).map(|number| (flow_id(&format!("stn{number}")), 3)));
        wanted.extend((1..=LINES).map(|number| (flow_id(&format!("mic{number}")), 1)));
        // the last one that `open_outputs` makes
        let last = flow_id(&format!("mic{LINES}"));
        wait_for("the output flows", || {}, || engine().flow(&last).is_some());
        for (id, channel_count) in &wanted {
            let flow = engine().flow(id).unwrap_or_else(|| panic!("no output flow {id}"));
            flow.set_clock_locked(false);
            flow.birth();
            wait_for(id, || {}, || Reader::open(id).and_then(|reader| reader.head()).is_some_and(|head| head > 0));
            assert_eq!(Reader::open(id).expect("registered").read(0, 1).len(), *channel_count, "{id}");
        }

        let tone = vec![0.5f64; 240];
        let heard = || {
            let reader = Reader::open(&flow_id("mic1")).expect("registered");
            let head = reader.head().unwrap_or(0);
            head >= 64 && reader.read((head - 64) % reader.ring_length(), 64)[0].iter().all(|sample| *sample == 0.5)
        };
        wait_for("announcer 1 on the microphone flow", || wbs_mxl::write_planar(&source, std::slice::from_ref(&tone)), heard);
    }
}
