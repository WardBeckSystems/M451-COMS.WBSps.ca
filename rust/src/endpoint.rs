// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! One intercom endpoint: the receive of one M7887 line (LINE n), one M7880 panel (`PNL n`) or one M7886 announcer
//! turret (`STN n`), as its own worker. In a split Tap each endpoint is its own process (ward-beck-line-n,
//! ward-beck-panel-n, ward-beck-turret-n), started at its first want: a receiver or a WebRTC backup leg (`wake_split`,
//! Tap #38); in one process it is a thread of its own (coms-<slot>).
//!
//! User, 2026-12-13: "Each turret and each panel and each NMOS and each control should be a process there", "I would
//! like one `PID` per thread". The matrix stays one worker (engine.rs): a mix needs every source in one place.
//!
//! What one endpoint does, each 5 milliseconds (an endpoint with no receiver rests: one pass each 80 milliseconds, Tap #38):
//! - It reads its receiver (an MXL (Media eXchange Layer) flow or a sound card input), as the engine did before.
//! - It picks the PCM (Pulse-Code Modulation) receive (A) or its WebRTC backup leg (B) when the PCM stops (failover.rs, XTM.WBSps.ca#91).
//! - A turret sends that raw microphone to its chain (wbs-coms-stnin<n>: GATE → EQUALISER → COMPRESSOR) and takes the chain's output
//!   back when the chain runs (else the dry microphone).
//! - It writes the result on its own flow `wbs-coms-<slot>rx` ("M7886 Announcer n Receive" …). The matrix reads that
//!   flow as the source LINE n / `PNL n` / `STN n`. The audio between the processes goes through the MXL ring.
//! - It tells the COMS state its label, error, A/B leg and (a turret) whether the chain runs, when one changes.
//!
//! The state between the processes: an endpoint reads its receiver from GET /api/coms/endpoint?slot=<slot> each 1 s,
//! and reports with POST /api/coms/endpoint (wbs_plugin::route_get / route_post: in a split Tap the host sends them to
//! the COMS process), both from its link thread (coms-<slot>-link), never from the audio loop (Tap #35). In one
//! process it reads and writes the state itself.
//!
//! Why a separate file: one endpoint is one job, apart from the matrix (engine.rs).

use crate::chain::{chain_module, rack_out, ChainReturn, CHAIN};
use crate::failover::Select;
use crate::inputs::ReceiverInput;
use crate::{lock, state, Coms, LINES, RATE};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use wbs_mxl::MxlFlow;
use wbs_rackio::{IdleWait, Reader, MAXIMUM_BLOCK};

/// The kinds of endpoint, as their receiver slots name them (line1 …, pnl1 …, stn1 …). Why: the plan of a split Tap
/// names the workers by these kinds (host/racks.toml).
pub const ENDPOINT_KINDS: [&str; 3] = ["line", "pnl", "stn"];

/// Gives the flow id of the endpoint `slot`'s receive: `wbs-coms-<slot>rx`. Why: the endpoint writes it, the matrix
/// reads it.
pub fn receive_flow(slot: &str) -> String {
    crate::flow_id(&format!("{slot}rx"))
}

/// Gives the label of the endpoint `slot`'s receive flow. Why: the router and the signal map show it.
fn receive_label(slot: &str) -> String {
    let number: String = slot.chars().filter(|character| character.is_ascii_digit()).collect();
    match slot.trim_end_matches(|character: char| character.is_ascii_digit()) {
        "stn" => format!("M7886 Announcer {number} Receive"),
        "pnl" => format!("M7880 Panel {number} Receive"),
        _ => format!("M7887 Line {number} Receive"),
    }
}

/// Starts each endpoint that runs in this process, as a thread: all 24 in one process, none that a worker process of
/// a split Tap runs. Why: engine.rs calls it at the start, so each endpoint runs one time.
pub(crate) fn start_local() {
    for kind in ENDPOINT_KINDS {
        for number in 1..=LINES as u32 {
            if wbs_plugin::process::worker_elsewhere(env!("CARGO_PKG_NAME"), kind, number) {
                continue;
            }
            std::thread::Builder::new().name(format!("coms-{kind}{number}")).spawn(move || run(kind, number)).ok();
        }
    }
}

/// Tells if an endpoint has something to do: a receiver is set (`receiver`: a flow or `hw:` sound card) or its WebRTC
/// backup leg is open. Why: a worker process of a split Tap starts only then (`wake_split`, Tap #38).
pub(crate) fn wants_endpoint(receiver: &str, backup_open: bool) -> bool {
    !receiver.trim().is_empty() || backup_open
}

/// How long an endpoint process runs on after its last want: 10 s. Why: a receiver that is changed, or taken out and
/// put back, must not cost a start of the process.
const SLEEP_AFTER: Duration = Duration::from_secs(10);

/// What `wake_split` knows of one endpoint process. Why: `Want::step` is the rule, testable without processes.
#[derive(Default)]
struct Want {
    /// What the supervisor took last: awake, asleep, or nothing yet (after a start of COMS the process may run).
    awake: Option<bool>,
    /// Since when nothing wants it.
    idle: Option<Instant>,
}

impl Want {
    /// Gives what to ask of the supervisor now: Some(true) wake it, Some(false) put it to sleep, None nothing.
    fn step(&mut self, want: bool, now: Instant) -> Option<bool> {
        if want {
            self.idle = None;
            return (self.awake != Some(true)).then_some(true);
        }
        let idle = *self.idle.get_or_insert(now);
        (self.awake != Some(false) && now - idle >= SLEEP_AFTER).then_some(false)
    }
}

/// In a split Tap, starts the worker process of each endpoint when it is wanted and puts it to sleep when it is not:
/// each 1 s it looks at each endpoint that runs elsewhere, and asks the supervisor (wbs_plugin::process::wake_worker)
/// once it has a receiver or a WebRTC backup leg, and to stop it (`sleep_worker`) when it had neither for
/// `SLEEP_AFTER`. Does nothing in one process.
///
/// Why: Ward-Beck-Audio-Tap#38: 24 endpoint processes ran with nothing routed to them. The endpoints are lazy in the
/// plan (host/racks.toml `lazy`); this is their want.
pub(crate) fn wake_split() {
    if wbs_plugin::process::rack().is_none() {
        return;
    }
    let crate_name = env!("CARGO_PKG_NAME");
    let mut slots: Vec<(&'static str, u32, Want)> = ENDPOINT_KINDS.iter().flat_map(|kind| (1..=LINES as u32).map(move |number| (*kind, number, Want::default()))).filter(|(kind, number, _)| wbs_plugin::process::worker_elsewhere(crate_name, kind, *number)).collect();
    if slots.is_empty() {
        return;
    }
    std::thread::Builder::new()
        .name("coms-wake".into())
        .spawn(move || loop {
            std::thread::sleep(Duration::from_secs(1));
            for (kind, number, want_state) in &mut slots {
                let slot = format!("{kind}{number}");
                let receiver = lock(state()).receivers.get(&slot).cloned().unwrap_or_default();
                let want = wants_endpoint(&receiver, receiver.trim().is_empty() && Reader::open(&format!("wbs-webrtc-{slot}")).is_some());
                match want_state.step(want, Instant::now()) {
                    Some(true) if wbs_plugin::process::wake_worker(crate_name, kind, *number) => {
                        want_state.awake = Some(true);
                        wbs_log::information("coms", &format!("{slot}: wanted ({}), its process runs", if receiver.is_empty() { "WebRTC backup leg" } else { receiver.as_str() }));
                    }
                    Some(false) if wbs_plugin::process::sleep_worker(crate_name, kind, *number) => want_state.awake = Some(false),
                    _ => {}
                }
            }
        })
        .ok();
}

/// Gives the endpoint `slot`'s part of the state (GET /api/coms/endpoint?slot=): its receiver.
/// Why: a worker process reads it each 1 s.
pub(crate) fn status(slot: &str) -> Value {
    let coms = lock(state());
    json!({"slot": slot, "rx": coms.receivers.get(slot).cloned().unwrap_or_default()})
}

/// Takes a report of the endpoint (POST /api/coms/endpoint {slot, label?, error?, ab?, chain_live?}) into the state.
/// Why: GET /api/coms shows the label, the errors, the A/B leg and the chain of each endpoint as before.
///
/// A report of a slot that is no endpoint is not taken, and its texts are cut to `LONGEST_TEXT` characters.
pub(crate) fn apply(coms: &mut Coms, report: &Value) {
    let Some(slot) = report["slot"].as_str().filter(|slot| is_endpoint(slot)) else { return };
    let short = |text: &str| text.chars().take(LONGEST_TEXT).collect::<String>();
    if let Some(label) = report["label"].as_str() {
        if label.is_empty() {
            coms.labels.remove(slot);
        } else {
            coms.labels.insert(slot.to_string(), short(label));
        }
    }
    if let Some(error) = report["error"].as_str() {
        if error.is_empty() {
            coms.endpoint_errors.remove(slot);
        } else {
            coms.endpoint_errors.insert(slot.to_string(), short(error));
        }
    }
    match report["ab"].as_str() {
        Some("A") => {
            coms.ab.insert(slot.to_string(), "A");
        }
        Some("B") => {
            coms.ab.insert(slot.to_string(), "B");
        }
        Some("DEAD") => {
            coms.ab.insert(slot.to_string(), "DEAD");
        }
        Some(_) => {
            coms.ab.remove(slot);
        }
        None => {}
    }
    if let (Some(number), Some(live)) = (slot.strip_prefix("stn").and_then(|number| number.parse::<usize>().ok()), report["chain_live"].as_bool()) {
        if (1..=LINES).contains(&number) {
            coms.turrets[number - 1].chain_live = live;
        }
    }
}

/// The most characters of a label or an error in a report.
const LONGEST_TEXT: usize = 256;

/// Tells if `slot` is an endpoint: a kind of `ENDPOINT_KINDS` and a number from 1 to `LINES`, as `stn1`.
fn is_endpoint(slot: &str) -> bool {
    ENDPOINT_KINDS.iter().any(|kind| (1..=LINES).any(|number| slot.strip_prefix(kind).is_some_and(|rest| rest == number.to_string())))
}

/// The talk of a worker process with the COMS process: the receiver it last heard, and the report to send.
///
/// Why: both go over HTTP (HyperText Transfer Protocol) through the supervisor (wbs_plugin::route_get / route_post), and under load one answer took
/// seconds. On the audio thread that stopped the endpoint's ring; the matrix then read old audio and jumped, hundreds
/// of times a minute (Ward-Beck-Audio-Tap#35). Its own thread does the HTTP; the audio thread only swaps values.
#[derive(Default)]
struct Link {
    want: Mutex<Option<String>>,
    say: Mutex<Option<Value>>,
}

impl Link {
    /// Starts the link thread of `slot` (coms-<slot>-link): each 50 milliseconds it sends the newest report, each 1 s it reads
    /// the receiver. Why: see `Link`.
    fn start(slot: &str) -> Arc<Link> {
        let link = Arc::new(Link::default());
        let (me, slot) = (link.clone(), slot.to_string());
        std::thread::Builder::new()
            .name(format!("coms-{slot}-link"))
            .spawn(move || {
                let mut asked = Instant::now() - Duration::from_secs(10);
                loop {
                    if asked.elapsed() >= Duration::from_secs(1) {
                        asked = Instant::now();
                        if let Some(receiver) = wanted_remote(&slot) {
                            *lock(&me.want) = Some(receiver);
                        }
                    }
                    let say = lock(&me.say).take();
                    if let Some(report) = say {
                        let _ = wbs_plugin::route_post("/api/coms/endpoint", &report.to_string());
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            })
            .ok();
        link
    }
}

/// Gives the receiver of `slot`: from the state (this process holds it) or the last one that the link heard (a
/// worker process). Never waits on another thread for long. Why: see the file comment and `Link`.
fn wanted(slot: &str, link: Option<&Link>) -> Option<String> {
    match link {
        None => Some(lock(state()).receivers.get(slot).cloned().unwrap_or_default()),
        Some(link) => link.want.try_lock().ok().and_then(|receiver| receiver.clone()),
    }
}

/// Asks the COMS process for the receiver of `slot` (GET /api/coms/endpoint?slot=). Why: the link thread reads it.
fn wanted_remote(slot: &str) -> Option<String> {
    let reply = wbs_plugin::route_get("/api/coms/endpoint", &format!("slot={slot}"))?;
    let value = wbs_plugin::params::reply_value(&reply)?;
    value["rx"].as_str().map(String::from)
}

/// Sends a report: into the state, or to the link, which sends it to the COMS process. Gives false when the link was
/// busy (the caller sends it again next pass). Why: see `apply` and `Link`.
fn report(report: &Value, link: Option<&Link>) -> bool {
    match link {
        None => {
            apply(&mut lock(state()), report);
            true
        }
        Some(link) => match link.say.try_lock() {
            Ok(mut slot_value) => {
                *slot_value = Some(report.clone());
                true
            }
            Err(_) => false,
        },
    }
}

/// The pass of an endpoint with a receiver: 5 milliseconds, as before. Why: the matrix reads each endpoint on a 5 millisecond clock.
const ACTIVE_WAKE: Duration = Duration::from_millis(5);
/// The pass of an endpoint with no receiver: one block of silence each 80 milliseconds (under MAXIMUM_BLOCK, 100 milliseconds, so the readers
/// downstream do not skip ahead), as a resting rack module (racks worker.rs) and a resting place (venues mix.rs).
const REST_WAKE: Duration = Duration::from_millis(80);

/// Tells if an endpoint rests: no receiver of its own is open (no MXL reader, no sound card), no WebRTC backup leg is
/// open, and the chain return of a turret carries nothing that has to be followed closely.
///
/// Why: 24 endpoints on a 5 millisecond loop took about 25 % of one core with nothing routed (Ward-Beck-Audio-Tap#38). With
/// no receiver the endpoint writes silence: once each 80 milliseconds is enough to keep its flow and the turret's chain clocked.
fn resting(receiver: &ReceiverInput, select: &Select) -> bool {
    receiver.reader.is_none() && receiver.sound_card.is_none() && select.backup.reader.is_none()
}

/// Runs the endpoint `kind` `number` until the Tap stops. Why: see the file comment.
pub fn run(kind: &str, number: u32) {
    // Real-time first: a 1 millisecond loop must not wait behind the load (Ward-Beck-Audio-Tap#34).
    let _ = wbs_rackio::real_time::promote(wbs_rackio::real_time::PRIORITY);
    let slot = format!("{kind}{number}");
    let turret = kind == "stn";
    // A worker process talks to the COMS process from its own thread (Link); a thread of the COMS process uses the
    // state.
    let link: Option<Arc<Link>> = wbs_plugin::process::worker().is_some().then(|| Link::start(&slot));
    let out: Arc<MxlFlow> = crate::engine::open(&format!("{slot}rx"), &receive_label(&slot), 1);
    // A turret's raw microphone goes out to its chain, and the end of the chain comes back.
    let send: Option<Arc<MxlFlow>> = turret.then(|| crate::engine::open(&format!("stnin{number}"), &format!("M7886 Announcer {number} Mic Send"), 1));
    let mut chain_return: Option<ChainReturn> = turret.then(|| ChainReturn::new(rack_out(&chain_module(number as usize, CHAIN.len() - 1))));
    let mut receiver = ReceiverInput { name: slot.clone(), ..ReceiverInput::default() };
    let mut select = Select::new(&slot);
    let mut block: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
    let dropouts = wbs_rackio::dropouts::counter("coms");
    let mut clock = Instant::now();
    let mut tries = Instant::now() - Duration::from_secs(10);
    // The last report, sent again only when it changes (and each 10 s, for a COMS process that restarted).
    let mut said = Value::Null;
    let mut said_at = Instant::now();
    let (mut label, mut error) = (String::new(), String::new());
    let mut live = false;
    // The wait for the receiver's next commit (Tap #30): an endpoint whose source writes late, or rests, waits for
    // it (at most 20 milliseconds more) instead of padding its block with silence each 5 milliseconds.
    let mut idle = IdleWait::new(Duration::ZERO);
    let mut seen = 0u32;
    let mut was_resting = false;
    loop {
        let rest = resting(&receiver, &select);
        if rest {
            // Nothing to follow: sleep one rest pass. The 1 s look at the receiver below still runs each pass.
            dropouts.rest();
            std::thread::sleep(REST_WAKE);
        } else {
            let since = clock.elapsed();
            if since < ACTIVE_WAKE {
                std::thread::sleep(ACTIVE_WAKE - since);
            }
            // A MXL receiver that did not write since the last pass: wait for its commit (20 milliseconds at the most).
            if let Some(reader) = receiver.reader.as_ref() {
                if idle.seen() == seen {
                    idle.wait(seen, reader);
                }
            }
        }
        if was_resting && !rest {
            // Awake again: the chain return was read in rest-sized blocks; read it from its head, so that the microphone
            // does not stay up to one rest pass late.
            if let Some(chain) = chain_return.as_mut() {
                if let Some(head) = chain.reader.as_ref().and_then(Reader::head) {
                    chain.cursor = head;
                }
            }
        }
        was_resting = rest;
        seen = idle.seen();
        dropouts.tick(Duration::from_millis(50));
        if wbs_rackio::demand::wait_awake() {
            dropouts.rest();
            clock = Instant::now();
            for input in [&mut receiver, &mut select.backup] {
                input.restart();
            }
        }
        // Open the receiver again when it changes, and each second.
        if tries.elapsed() >= Duration::from_secs(1) {
            tries = Instant::now();
            if let Some(want) = wanted(&slot, link.as_deref()) {
                if receiver.source != want {
                    receiver = ReceiverInput { name: slot.clone(), source: want.clone(), ..ReceiverInput::default() };
                    idle.clear();
                    label.clear();
                    error.clear();
                }
                if let Some(device) = want.strip_prefix("hw:") {
                    // Opened by a helper thread: this thread never waits for it.
                    receiver.want_sound_card(device);
                    error.clone_from(&receiver.card_refusal);
                    label.clone_from(&receiver.card_label);
                } else if !want.is_empty() && receiver.reader.is_none() {
                    match Reader::open(&want) {
                        Some(reader) => {
                            error = if reader.rate() != RATE { format!("{slot}: {} Hz (COMS runs at {RATE})", reader.rate()) } else { String::new() };
                            label = reader.label();
                            idle.follow(&reader);
                            receiver.reader = Some(reader);
                            receiver.restart();
                        }
                        None => error = format!("{slot}: {want} not found"),
                    }
                } else if want.is_empty() {
                    error.clear();
                }
            }
            if let Some(chain) = chain_return.as_mut().filter(|chain| chain.reader.is_none()) {
                if let Some(reader) = Reader::open(&chain.source) {
                    chain.cursor = reader.head().unwrap_or(0);
                    chain.reader = Some(reader);
                }
            }
            if select.backup.reader.is_none() {
                if let Some(reader) = Reader::open(&select.backup.source) {
                    select.backup.reader = Some(reader);
                    select.backup.restart();
                }
            }
        }
        let sample_count = ((clock.elapsed().as_secs_f64() * RATE as f64) as usize).min(MAXIMUM_BLOCK);
        if sample_count == 0 {
            continue;
        }
        clock += Duration::from_secs_f64(sample_count as f64 / RATE as f64);
        receiver.take_into(sample_count, false, &mut block);
        let block_milliseconds = sample_count as f64 * 1000.0 / RATE as f64;
        let leg: Option<&'static str> = select.pick(&receiver, &mut block[0], block_milliseconds, Instant::now()).map(|leg| leg.name());
        if let (Some(send), Some(chain)) = (&send, chain_return.as_mut()) {
            wbs_mxl::write_planar(send, std::slice::from_ref(&block[0]));
            live = false;
            if chain.alive() {
                if let Some(wet) = chain.take(sample_count) {
                    block[0] = wet;
                    live = true;
                }
            }
        }
        wbs_mxl::write_planar(&out, std::slice::from_ref(&block[0]));
        let now = json!({"slot": slot, "label": label, "error": error, "ab": leg.unwrap_or(""), "chain_live": turret.then_some(live)});
        if (now != said || said_at.elapsed() >= Duration::from_secs(10)) && report(&now, link.as_deref()) {
            said = now;
            said_at = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_endpoint_with_no_receiver_rests() {
        let (receiver, select) = (ReceiverInput::default(), Select::new("stn1"));
        assert!(resting(&receiver, &select), "no reader, no sound card, no backup leg");
        let wanted = ReceiverInput { source: "wbs-nothing-here".into(), ..ReceiverInput::default() };
        assert!(resting(&wanted, &select), "a receiver that is not found yet rests too (the 1 s look still runs)");
    }

    #[test]
    fn only_a_real_endpoint_is_taken_and_its_texts_are_short() {
        let mut coms = Coms::new();
        for slot in ["stn1", "pnl8", "stn0", "stn01", "stn99", "other", "é"] {
            apply(&mut coms, &json!({"slot": slot, "label": "é".repeat(1000), "error": "e".repeat(1000), "ab": "A"}));
        }
        assert_eq!((coms.labels.len(), coms.endpoint_errors.len(), coms.ab.len()), (2, 2, 2));
        assert_eq!((coms.labels["stn1"].chars().count(), coms.endpoint_errors["pnl8"].len()), (LONGEST_TEXT, LONGEST_TEXT));
    }

    #[test]
    fn an_endpoint_process_starts_on_want() {
        assert!(!wants_endpoint("", false), "nothing routed: no process");
        assert!(!wants_endpoint("  ", false));
        assert!(wants_endpoint("wbs-flow-x", false), "a receiver");
        assert!(wants_endpoint("hw:alsa_input.usb", false), "a sound card");
        assert!(wants_endpoint("", true), "a WebRTC backup leg");
    }

    /// Why: Ward-Beck-Audio-Tap#38: an endpoint that is unrouted goes back to sleep, after its tail, one time.
    #[test]
    fn an_endpoint_process_sleeps_when_unrouted() {
        let (start, second) = (Instant::now(), Duration::from_secs(1));
        let mut want_state = Want::default();
        assert_eq!(want_state.step(true, start), Some(true));
        assert_eq!(want_state.step(true, start), Some(true), "not taken yet: asked again");
        want_state.awake = Some(true);
        assert_eq!(want_state.step(true, start + second), None);
        assert_eq!(want_state.step(false, start + 2 * second), None, "its tail");
        assert_eq!(want_state.step(true, start + 9 * second), None, "routed again within the tail: it ran on");
        assert_eq!(want_state.step(false, start + 10 * second), None);
        assert_eq!(want_state.step(false, start + 20 * second), Some(false));
        want_state.awake = Some(false);
        assert_eq!(want_state.step(false, start + 99 * second), None);
        assert_eq!(want_state.step(true, start + 100 * second), Some(true));
        // COMS started again: a process that nobody wants is put to sleep too.
        let mut want_state = Want::default();
        assert_eq!(want_state.step(false, start), None);
        assert_eq!(want_state.step(false, start + SLEEP_AFTER), Some(false));
    }

    #[test]
    fn a_rest_pass_stays_under_the_skip() {
        // A rest pass writes about REST_WAKE of silence in one block: under MAXIMUM_BLOCK, or the readers skip ahead.
        assert!((REST_WAKE.as_secs_f64() * RATE as f64) < MAXIMUM_BLOCK as f64);
        assert!(ACTIVE_WAKE < REST_WAKE);
    }
}
