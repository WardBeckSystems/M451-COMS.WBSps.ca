// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The COMS engine: the 48 kHz worker thread that reads the receivers, runs the M451, the matrix, the turrets and the
//! IFBs, and writes each output flow.
//!
//! Why a separate file: the audio loop is one job, apart from the API (Application Programming Interface) (lib.rs), the receivers (inputs.rs), the chains
//! (chain.rs) and the store (store.rs). plugin.rs calls `start` (re-exported from lib.rs).

use crate::chain::wire_chains;
use crate::endpoint::{receive_flow, start_local};
use crate::inputs::ReceiverInput;
use crate::store::restore;
use crate::turret::turret_into;
use crate::{cue_slot, flow_id, linear_gain, own_flow, panel, state, Coms, DESTINATIONS, IFBS, IFB_BUSES, IFB_HOLD_SECONDS, IFB_KEY_DBFS, IFB_ORDER, KINDS, LINES, RATE, ROUTER, RECEIVER_SLOTS, SLATE_DBFS, SLATE_HERTZ, SOURCES};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::{lock, Reader, MAX_BLOCK, RING_S};

/// Makes and registers an MXL (Media eXchange Layer) output flow wbs-coms-<id> with `channel_count` channels at 48 kHz. Why: each COMS output is a flow
/// that the router and the receivers can take.
pub(crate) fn open(id: &str, label: &str, channel_count: usize) -> Arc<MxlFlow> {
    let mxl_engine = engine();
    let flow = Arc::new(MxlFlow::new(&mxl_engine.shm_base_dir(), &mxl_engine.domain_id(), &flow_id(id), label, RATE, channel_count, RATE as usize * RING_S, 256, "rack"));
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
    // POD16s of the P160, P160.WBSps.ca/rust start): its own receive (`stn<n>`) while `MIC ON` is latched or TALKBACK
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
    /// The receiver slot of each panel.
    slots: Vec<String>,
    /// What the endpoint of each panel sends back, in the order of `slots`.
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
}

impl Inputs {
    /// Makes every receiver, none of them open yet: the worker opens them in its loop.
    fn new() -> Inputs {
        // Each receiver in the order of `RECEIVER_SLOTS`, with its block (two channels: mono in [0], or stereo), kept from pass to pass.
        let receivers: Vec<ReceiverInput> = RECEIVER_SLOTS.iter().map(|slot| ReceiverInput { name: slot.to_string(), ..ReceiverInput::default() }).collect();
        let receiver_blocks: Vec<[Vec<f64>; 2]> = RECEIVER_SLOTS.iter().map(|_| [Vec::new(), Vec::new()]).collect();
        // The router's transmitters: always read (a missing one is silence, not an error).
        let router: Vec<ReceiverInput> = ROUTER.iter().map(|(slot, flow)| ReceiverInput { name: slot.to_string(), source: flow.to_string(), ..ReceiverInput::default() }).collect();
        let router_blocks: Vec<[Vec<f64>; 2]> = ROUTER.iter().map(|_| [Vec::new(), Vec::new()]).collect();
        // The receiver slot of each panel: line1 … 8, pnl1 … 8, stn1 … 8 (the order of SOURCES), and its place in `RECEIVER_SLOTS`.
        let slots: Vec<String> = KINDS.iter().flat_map(|slot| (1..=LINES).map(move |number| format!("{}{number}", slot.to_ascii_lowercase()))).collect();
        // Each panel's receive comes from its endpoint (its own thread or process): `wbs-coms-<slot>rx`, in the order of
        // `slots`. A missing one is silence.
        let endpoints: Vec<ReceiverInput> = slots.iter().map(|slot| ReceiverInput { name: slot.clone(), source: receive_flow(slot), ..ReceiverInput::default() }).collect();
        let endpoint_blocks: Vec<[Vec<f64>; 2]> = slots.iter().map(|_| [Vec::new(), Vec::new()]).collect();
        // The program and the return of each IFB (Interruptible Foldback), the own CUE input of each destination, in `RECEIVER_SLOTS`; the IFB destinations.
        let ifb_receivers: Vec<usize> = (1..=IFBS).map(|number| receiver_index(&format!("ifb{number}"))).collect();
        let return_receivers: Vec<usize> = (1..=IFBS).map(|number| receiver_index(&format!("ret{number}"))).collect();
        let cue_receivers: Vec<Option<(String, usize)>> = DESTINATIONS.iter().map(|destination| cue_slot(destination).map(|cue| { let place = receiver_index(&cue); (cue, place) })).collect();
        let ifb_destinations: Vec<usize> = (1..=IFBS).map(|number| destination_index(&format!("IFB{number}"))).collect();
        let turret_destination = destination_index("STN1");
        let turret_slots: Vec<String> = (1..=LINES).map(|number| format!("stn{number}")).collect();
        Inputs { receivers, receiver_blocks, router, router_blocks, slots, endpoints, endpoint_blocks, ifb_receivers, return_receivers, cue_receivers, ifb_destinations, turret_destination, turret_slots }
    }
}

/// Runs the engine until the Tap stops: each 5 milliseconds it takes the new samples of each receiver, mixes one block and
/// writes each output.
///
/// Why: the intercom must run all the time, also when no face shows. While the Tap sleeps (#36), it waits, then
/// starts again from the head of each receiver.
fn worker() {
    // Real-time first: a 1 millisecond loop must not wait behind the load (Ward-Beck-Audio-Tap#34).
    let _ = wbs_rackio::rt::promote(wbs_rackio::rt::PRIO);
    let Outputs { destinations: outputs, ifb_sends: ifb_outputs, turrets: turret_outputs, microphones: microphone_outputs } = open_outputs();
    wbs_log::info("coms", "COMS: talk buses, lines, party bus and IFBs transmitting");
    let Inputs {
        receivers: mut inputs,
        mut receiver_blocks,
        mut router,
        mut router_blocks,
        slots,
        mut endpoints,
        mut endpoint_blocks,
        ifb_receivers,
        return_receivers,
        cue_receivers,
        ifb_destinations,
        turret_destination,
        turret_slots,
    } = Inputs::new();
    // The blocks that the mix makes, kept from pass to pass (no allocation per pass: docs/ELASTIC-DSP.md R4).
    let mut talk: Vec<f64> = Vec::new();
    let mut silent: Vec<f64> = Vec::new();
    let mut mix: Vec<Vec<f64>> = DESTINATIONS.iter().map(|_| Vec::new()).collect();
    let mut party: Vec<f64> = Vec::new();
    let mut turret_block: [Vec<f64>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let mut ifb_block: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
    let dropouts = wbs_rackio::dropouts::counter("coms");
    let mut clock = Instant::now();
    let mut tries = Instant::now() - Duration::from_secs(10);
    // The next router / endpoint return to try to open (see REOPENS).
    let mut cursor = 0usize;
    let (mut envelope, mut phase) = (0.0f64, 0.0f64);
    let (attack, release) = (1.0 - (-1.0 / (0.001 * RATE as f64)).exp(), 1.0 - (-1.0 / (1.0 * RATE as f64)).exp());
    // The pace: 5 milliseconds while sound comes in or goes out, 20 milliseconds once all was silent for 4 s (Ward-Beck-Audio-Tap#38).
    // Why: with nothing routed the matrix mixed silence 200 times a second, 4-7 % of one core on an idle Tap.
    let mut pace = wbs_rackio::pace::Pace::new(Instant::now(), Duration::from_millis(5), wbs_rackio::pace::MIXER_REST);
    let mut wait = Duration::from_millis(5);
    loop {
        std::thread::sleep(wait);
        wait = pace.after(false, Instant::now());
        // A pass is due each 5 milliseconds; one 50 milliseconds late has lost its margin (docs/ELASTIC-DSP.md step 1).
        dropouts.tick(Duration::from_millis(50));
        // Asleep (#36: nothing needs the Tap): wait here, then start from now, with each receiver at its head.
        if wbs_rackio::demand::wait_awake() {
            dropouts.rest();
            clock = Instant::now();
            for input in inputs.iter_mut().chain(router.iter_mut()).chain(endpoints.iter_mut()) {
                input.restart();
            }
        }
        // Open the receivers again when they change, and each second. The state lock is held only to take the wanted
        // receivers and to give back the labels and errors: to open one reads files and may wait, and the GET reply and
        // the endpoints must not wait behind it (WBSps.ca-Site-building-tools#42).
        let wanted = {
            let mut coms = lock(state());
            (coms.dirty || tries.elapsed() >= Duration::from_secs(1)).then(|| {
                if coms.dirty {
                    pace.wake(Instant::now()); // a change by the user runs at the short pace at once
                }
                coms.dirty = false;
                coms.receivers.clone()
            })
        };
        if let Some(receivers) = wanted {
            tries = Instant::now();
            let mut errors = Vec::new();
            // (slot, the source that it was opened for, label)
            let mut labels = Vec::new();
            for (place, slot) in RECEIVER_SLOTS.iter().enumerate() {
                // A panel's receiver is its endpoint's (endpoint.rs).
                if slots.iter().any(|other| other == slot) {
                    continue;
                }
                let want = receivers.get(*slot).cloned().unwrap_or_default();
                let input = &mut inputs[place];
                if input.source != want {
                    *input = ReceiverInput { name: slot.to_string(), source: want.clone(), ..ReceiverInput::default() };
                }
                if let Some(device) = want.strip_prefix("hw:") {
                    // Opened by a helper thread: this thread never waits for it.
                    input.want_sound_card(device);
                    if !input.card_refusal.is_empty() {
                        errors.push(input.card_refusal.clone());
                    }
                    labels.push((*slot, want.clone(), input.card_label.clone()));
                } else if !want.is_empty() && input.reader.is_none() {
                    match Reader::open(&want) {
                        Some(reader) => {
                            if reader.rate() != RATE {
                                errors.push(format!("{slot}: {} Hz (COMS runs at {RATE})", reader.rate()));
                            }
                            labels.push((*slot, want.clone(), reader.label()));
                            input.reader = Some(reader);
                            input.restart();
                        }
                        None => errors.push(format!("{slot}: {want} not found")),
                    }
                }
            }
            {
                let mut coms = lock(state());
                coms.errors = errors;
                // Only for a receiver that still wants that source: a change meanwhile removed its label.
                for (slot, source, label) in labels {
                    if coms.receivers.get(slot) == Some(&source) {
                        coms.labels.insert(slot.to_string(), label);
                    }
                }
            }
            // The router and endpoint returns not open yet: at most REOPENS of them a second, in turn. Why: an
            // asleep endpoint (#38: it starts on its first want) never makes its flow, and each miss scans every
            // MXL domain; 24 misses a second in this real-time thread got it killed by RLIMIT_RTTIME (SIGKILL).
            const REOPENS: usize = 2;
            let missing: Vec<usize> = router.iter().chain(endpoints.iter()).enumerate().filter(|(_, input)| input.reader.is_none()).map(|(index, _)| index).collect();
            if !missing.is_empty() {
                let start = missing.iter().position(|&index| index >= cursor).unwrap_or(0);
                for slot in 0..REOPENS.min(missing.len()) {
                    let index = missing[(start + slot) % missing.len()];
                    cursor = index + 1;
                    let input = if index < router.len() { &mut router[index] } else { &mut endpoints[index - router.len()] };
                    if let Some(reader) = Reader::open(&input.source) {
                        input.reader = Some(reader);
                        input.restart();
                    }
                }
            }
        }
        let sample_count = ((clock.elapsed().as_secs_f64() * RATE as f64) as usize).min(MAX_BLOCK);
        if sample_count == 0 {
            continue;
        }
        clock += Duration::from_secs_f64(sample_count as f64 / RATE as f64);
        // One block of each receiver: the IFB programs stereo, the others mono.
        for (place, (input, block)) in inputs.iter_mut().zip(receiver_blocks.iter_mut()).enumerate() {
            input.take_into(sample_count, ifb_receivers.contains(&place), block);
        }
        for (input, block) in router.iter_mut().zip(router_blocks.iter_mut()) {
            input.take_into(sample_count, false, block);
        }
        // Each panel's receive, as its endpoint made it (A/B failover, a turret's chain: endpoint.rs).
        for (input, block) in endpoints.iter_mut().zip(endpoint_blocks.iter_mut()) {
            input.take_into(sample_count, false, block);
        }
        let mut coms = lock(state());
        // The microphone of each turret: its own receive is heard only while `MIC ON` is latched or TALKBACK held.
        let mut microphone_heard = false;
        for turret_index in 0..LINES {
            let block = &mut endpoint_blocks[2 * LINES + turret_index][0];
            if !coms.turrets[turret_index].open() { block.fill(0.0); }
            microphone_heard |= peak(block) > wbs_rackio::pace::QUIET;
            wbs_mxl::write_planar(&microphone_outputs[turret_index], std::slice::from_ref(block));
        }
        // The M451: the keyed microphones, the compressor, the level and the slate.
        let (threshold, level) = (coms.threshold_decibels, linear_gain(coms.level_decibels));
        talk.clear();
        talk.resize(sample_count, 0.0);
        silent.clear();
        silent.resize(sample_count, 0.0);
        let (operator, producer) = (&receiver_blocks[receiver_index("op")][0], &receiver_blocks[receiver_index("prod")][0]);
        let mut most_reduction = 0.0f64;
        // No key held and no slate: the talk is silence, and the envelope only falls. Why: a log10 for each sample
        // of silence, 48,000 a second, on an idle Tap (Tap #38). The fall is the same as sample by sample.
        let keyed = coms.operator_talk || coms.producer_talk || coms.slate;
        if !keyed {
            envelope *= (1.0 - release).powi(sample_count as i32);
        }
        for sample_index in (0..sample_count).filter(|_| keyed) {
            let mut sample = 0.0;
            if coms.operator_talk { sample += operator[sample_index]; }
            if coms.producer_talk { sample += producer[sample_index]; }
            let magnitude = sample.abs();
            envelope += (magnitude - envelope) * if magnitude > envelope { attack } else { release };
            let over = 20.0 * envelope.max(1e-9).log10() - threshold;
            let reduction = if over > 0.0 { (over * (1.0 - 1.0 / 5.0)).min(30.0) } else { 0.0 };
            most_reduction = most_reduction.max(reduction);
            let mut output = sample * linear_gain(-reduction) * level;
            if coms.slate {
                phase = (phase + SLATE_HERTZ / RATE as f64) % 1.0;
                output += linear_gain(SLATE_DBFS) * (std::f64::consts::TAU * phase).sin();
            }
            talk[sample_index] = output;
        }
        coms.gain_reduction_decibels = most_reduction;
        // The sources in the order of SOURCES: TALK, PROGRAM, the 24 panels, the router's transmitters.
        let program_receiver = receiver_index("program");
        let source_of = |index: usize| -> &[f64] {
            match index {
                0 => &talk,
                1 => &receiver_blocks[program_receiver][0],
                index if index < 2 + 3 * LINES => &endpoint_blocks[index - 2][0],
                index => &router_blocks[index - 2 - 3 * LINES][0],
            }
        };
        for (index, name) in SOURCES.iter().enumerate() {
            set_peak(&mut coms.source_peak, name, peak(source_of(index)));
        }
        // The own CUE input of a line or panel, when it has one, in place of PROGRAM.
        let cue = |destination: usize| -> Option<&[f64]> {
            let (cue, place) = cue_receivers[destination].as_ref()?;
            coms.receivers.get(cue).is_some_and(|flow| !flow.is_empty()).then(|| receiver_blocks[*place][0].as_slice())
        };
        mix_into(&coms, &source_of, &cue, sample_count, &mut mix, &mut party);
        for (place, destination) in DESTINATIONS.iter().enumerate() {
            set_peak(&mut coms.destination_peak, destination, peak(&mix[place]));
            if let Some(output) = &outputs[place] {
                wbs_mxl::write_planar(output, std::slice::from_ref(&mix[place]));
            }
        }
        // Each turret hears its own `STN n` mix: the speaker and the two headset sides at their levels. The speaker is
        // dimmed while the turret's patched microphone is open (COMS#3, turret.rs).
        for (turret_index, output) in turret_outputs.iter().enumerate() {
            let patched = coms.receivers.get(&turret_slots[turret_index]).is_some_and(|flow| !flow.is_empty());
            turret_into(&mut coms.turrets[turret_index], &mix[turret_destination + turret_index], patched, &mut turret_block);
            coms.turrets[turret_index].peak = turret_block.iter().map(|channel| peak(channel)).fold(0.0, f64::max);
            wbs_mxl::write_planar(output, &turret_block);
        }
        // The IFBs: each input of the order is a gate that is open while it talks. The first open input is heard over
        // the program, and the program goes down while one is open.
        let (down, up) = (1.0 / (0.01 * RATE as f64), 1.0 / (0.5 * RATE as f64));
        for (ifb_index, place) in return_receivers.iter().enumerate() { coms.return_peak[ifb_index] = peak(&receiver_blocks[*place][0]); }
        for ifb_index in 0..IFBS {
            let low = linear_gain(coms.ifb[ifb_index].depth_decibels);
            let signals: [&[f64]; IFB_ORDER] = std::array::from_fn(|slot| {
                let input = coms.ifb[ifb_index].order[slot].as_str();
                if IFB_BUSES.contains(&input) {
                    mix[destination_index(input)].as_slice()
                } else {
                    SOURCES.iter().position(|source| *source == input).map_or(silent.as_slice(), &source_of)
                }
            });
            let hot: [bool; IFB_ORDER] = std::array::from_fn(|slot| peak(signals[slot]) > linear_gain(IFB_KEY_DBFS));
            let ifb = &mut coms.ifb[ifb_index];
            for slot in 0..IFB_ORDER {
                ifb.hold[slot] = if hot[slot] && !ifb.order[slot].is_empty() { IFB_HOLD_SECONDS * RATE as f64 } else { (ifb.hold[slot] - sample_count as f64).max(0.0) };
            }
            ifb.live = (0..IFB_ORDER).find(|slot| ifb.hold[*slot] > 0.0);
            let talk: &[f64] = ifb.live.map(|slot| signals[slot]).unwrap_or(&silent);
            // The matrix's own crosspoints into this IFB are always heard. The program goes down while they talk.
            let direct = &mix[ifb_destinations[ifb_index]];
            let target = if ifb.live.is_some() || peak(direct) > linear_gain(IFB_KEY_DBFS) { low } else { 1.0 };
            let ifb_program = &receiver_blocks[ifb_receivers[ifb_index]];
            for block in ifb_block.iter_mut() {
                block.clear();
                block.resize(sample_count, 0.0);
            }
            for sample_index in 0..sample_count {
                ifb.program_gain = if ifb.program_gain > target { (ifb.program_gain - down).max(target) } else { (ifb.program_gain + up).min(target) };
                for channel in 0..2 {
                    ifb_block[channel][sample_index] = ifb_program[channel][sample_index] * ifb.program_gain + talk[sample_index] + direct[sample_index];
                }
            }
            coms.ifb_peak[ifb_index] = peak(&ifb_block[0]).max(peak(&ifb_block[1]));
            wbs_mxl::write_planar(&ifb_outputs[ifb_index], &ifb_block);
        }
        // Sound out (a destination, an IFB, an announcer's microphone) or a slate keeps the short pace; the next sleep
        // follows it. Why outputs only: a source that no crosspoint takes (a tone on a router transmitter) is no work.
        let quiet = wbs_rackio::pace::QUIET;
        let heard = coms.slate || microphone_heard || mix.iter().any(|block| peak(block) > quiet) || coms.ifb_peak.iter().any(|peak_level| *peak_level > quiet);
        wait = pace.after(heard, Instant::now());
    }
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
    let silent: Vec<bool> = (0..SOURCES.len()).map(|index| zero(source_of(index))).collect();
    for ((source, destination), crosspoint) in coms.crosspoints.iter().filter(|(_, crosspoint)| crosspoint.on) {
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
        let crosspoint = coms.crosspoint(endpoint, "PARTY");
        if !crosspoint.on {
            continue;
        }
        if silent[source_index] && zero(party) {
            continue; // the party and this voice are silence: nothing to add
        }
        let (gain, own) = (linear_gain(crosspoint.decibels), source_of(source_index));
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
