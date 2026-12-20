// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The COMS engine: the 48 kHz worker thread that reads the receivers, runs the M451, the matrix, the turrets and the
//! IFBs, and writes each output flow.
//!
//! Why a separate file: the audio loop is one job, apart from the API (lib.rs), the receivers (inputs.rs), the chains
//! (chain.rs) and the store (store.rs). plugin.rs calls `start` (re-exported from lib.rs).

use crate::chain::wire_chains;
use crate::endpoint::{rx_flow, start_local};
use crate::inputs::{hw_inputs, Hw, In};
use crate::store::restore;
use crate::turret::turret_into;
use crate::{cue_slot, flow_id, linear_gain, own_flow, panel, state, Coms, DESTS, IFBS, IFB_BUSES, IFB_HOLD_SECONDS, IFB_KEY_DBFS, IFB_ORDER, KINDS, LINES, RATE, ROUTER, RECEIVER_SLOTS, SLATE_DBFS, SLATE_HERTZ, SOURCES};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wbs_mxl::{engine, MxlFlow};
use wbs_rackio::{lock, Reader, MAX_BLOCK, RING_S};

/// Makes and registers an MXL output flow wbs-coms-<id> with `ch` channels at 48 kHz. Why: each COMS output is a flow
/// that the router and the receivers can take.
pub(crate) fn open(id: &str, label: &str, ch: usize) -> Arc<MxlFlow> {
    let e = engine();
    let f = Arc::new(MxlFlow::new(&e.shm_base_dir(), &e.domain_id(), &flow_id(id), label, RATE, ch, RATE as usize * RING_S, 256, "rack"));
    wbs_mxl::register_flow(f.clone());
    f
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
    // Wire the turrets' chains when the racks are up and the mic sends exist.
    // Named, so the COMPUTER SPREAD bills it to COMS (Ward-Beck-Audio-Tap#29).
    std::thread::Builder::new()
        .name("coms-wire".into())
        .spawn(|| {
            std::thread::sleep(Duration::from_secs(2));
            wire_chains();
        })
        .ok();
}

/// Runs the engine until the Tap stops: each 5 ms it takes the new samples of each receiver, mixes one block and
/// writes each output.
///
/// Why: the intercom must run all the time, also when no face shows. While the Tap sleeps (#36), it waits, then
/// starts again from the head of each receiver.
fn worker() {
    // Real-time first: a 1 ms loop must not wait behind the load (Ward-Beck-Audio-Tap#34).
    let _ = wbs_rackio::rt::promote(wbs_rackio::rt::PRIO);
    let outs: Vec<Option<Arc<MxlFlow>>> = DESTS
        .iter()
        .map(|d| {
            let label = match *d {
                "PARTY" => "COMS Party Bus".to_string(),
                d if d.starts_with("TB") => format!("COMS Talk Bus {}", &d[2..]),
                d if d.starts_with("AUX") => format!("COMS Talk to AUX {}", &d[3..]),
                d if d.starts_with("ZONE") => format!("COMS Talk to ZONE {}", &d[4..]),
                d if !own_flow(d) => return None,
                d => match panel(d) {
                    Some(("PNL", n)) => format!("COMS Panel {n} Transmit"),
                    Some((_, n)) => format!("COMS Line {n} Transmit"),
                    None => format!("COMS {d}"),
                },
            };
            Some(open(d, &label, 1))
        })
        .collect();
    let ifb_out: Vec<Arc<MxlFlow>> = (1..=IFBS).map(|i| open(&format!("ifb{i}"), &format!("IFB SEND {i}"), 2)).collect();
    let stn_out: Vec<Arc<MxlFlow>> = (1..=LINES).map(|i| open(&format!("stn{i}"), &format!("M7886 Announcer {i} (speaker, headset L, R)"), 3)).collect();
    // The voice of each announcer alone (user, 2026-12-06: "all the announcers should feed this by default"; the
    // POD16s of the P160, P160.WBSps.ca/rust start): its own receive (stn<n>) while MIC ON is latched or TALKBACK
    // held, on wbs-coms-mic1 … 8.
    let mic_out: Vec<Arc<MxlFlow>> = (1..=LINES).map(|i| open(&format!("mic{i}"), &format!("M7886 Announcer {i} Mic"), 1)).collect();
    // The raw mic of each turret goes out to its chain, and comes back, in its endpoint (endpoint.rs).
    wbs_log::info("coms", "COMS: talk buses, lines, party bus and IFBs transmitting");
    // Each receiver in the order of RX, with its block (two channels: mono in [0], or stereo), kept from pass to pass.
    let mut ins: Vec<In> = RECEIVER_SLOTS.iter().map(|k| In { name: k.to_string(), ..In::default() }).collect();
    let mut rx_buf: Vec<[Vec<f64>; 2]> = RECEIVER_SLOTS.iter().map(|_| [Vec::new(), Vec::new()]).collect();
    // The router's transmitters: always read (a missing one is silence, not an error).
    let mut rtr: Vec<In> = ROUTER.iter().map(|(k, f)| In { name: k.to_string(), src: f.to_string(), ..In::default() }).collect();
    let mut rtr_buf: Vec<[Vec<f64>; 2]> = ROUTER.iter().map(|_| [Vec::new(), Vec::new()]).collect();
    // The receiver slot of each panel: line1 … 8, pnl1 … 8, stn1 … 8 (the order of SOURCES), and its place in RX.
    let slots: Vec<String> = KINDS.iter().flat_map(|k| (1..=LINES).map(move |i| format!("{}{i}", k.to_ascii_lowercase()))).collect();
    // Each panel's receive comes from its endpoint (its own thread or process): wbs-coms-<slot>rx, in the order of
    // `slots`. A missing one is silence.
    let mut ep: Vec<In> = slots.iter().map(|k| In { name: k.clone(), src: rx_flow(k), ..In::default() }).collect();
    let mut ep_buf: Vec<[Vec<f64>; 2]> = slots.iter().map(|_| [Vec::new(), Vec::new()]).collect();
    // The program and the return of each IFB, the own CUE input of each destination, in RX; the IFB destinations.
    let ifb_rx: Vec<usize> = (1..=IFBS).map(|i| rx_index(&format!("ifb{i}"))).collect();
    let ret_rx: Vec<usize> = (1..=IFBS).map(|i| rx_index(&format!("ret{i}"))).collect();
    let cue_rx: Vec<Option<(String, usize)>> = DESTS.iter().map(|d| cue_slot(d).map(|c| { let j = rx_index(&c); (c, j) })).collect();
    let ifb_dst: Vec<usize> = (1..=IFBS).map(|i| dst_index(&format!("IFB{i}"))).collect();
    let stn_dst = dst_index("STN1");
    let stn_keys: Vec<String> = (1..=LINES).map(|i| format!("stn{i}")).collect();
    // The blocks that the mix makes, kept from pass to pass (no allocation per pass: docs/ELASTIC-DSP.md R4).
    let mut talk: Vec<f64> = Vec::new();
    let mut silent: Vec<f64> = Vec::new();
    let mut mix: Vec<Vec<f64>> = DESTS.iter().map(|_| Vec::new()).collect();
    let mut party: Vec<f64> = Vec::new();
    let mut stn_buf: [Vec<f64>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let mut ifb_buf: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
    let dropouts = wbs_rackio::dropouts::counter("coms");
    let mut clock = Instant::now();
    let mut tries = Instant::now() - Duration::from_secs(10);
    // The next router / endpoint return to try to open (see REOPENS).
    let mut cursor = 0usize;
    let (mut env, mut phase) = (0.0f64, 0.0f64);
    let (atk, rel) = (1.0 - (-1.0 / (0.001 * RATE as f64)).exp(), 1.0 - (-1.0 / (1.0 * RATE as f64)).exp());
    // The pace: 5 ms while sound comes in or goes out, 20 ms once all was silent for 4 s (Ward-Beck-Audio-Tap#38).
    // Why: with nothing routed the matrix mixed silence 200 times a second, 4-7 % of one core on an idle Tap.
    let mut pace = wbs_rackio::pace::Pace::new(Instant::now(), Duration::from_millis(5), wbs_rackio::pace::MIXER_REST);
    let mut wait = Duration::from_millis(5);
    loop {
        std::thread::sleep(wait);
        wait = pace.after(false, Instant::now());
        // A pass is due each 5 ms; one 50 ms late has lost its margin (docs/ELASTIC-DSP.md step 1).
        dropouts.tick(Duration::from_millis(50));
        // Asleep (#36: nothing needs the Tap): wait here, then start from now, with each receiver at its head.
        if wbs_rackio::demand::wait_awake() {
            dropouts.rest();
            clock = Instant::now();
            for i in ins.iter_mut().chain(rtr.iter_mut()).chain(ep.iter_mut()) {
                i.restart();
            }
        }
        // Open the receivers again when they change, and each second.
        {
            let mut g = lock(state());
            if g.dirty || tries.elapsed() >= Duration::from_secs(1) {
                if g.dirty {
                    pace.wake(Instant::now()); // a change by the user runs at the short pace at once
                }
                g.dirty = false;
                tries = Instant::now();
                let mut errs = Vec::new();
                for (j, k) in RECEIVER_SLOTS.iter().enumerate() {
                    // A panel's receiver is its endpoint's (endpoint.rs).
                    if slots.iter().any(|s| s == k) {
                        continue;
                    }
                    let want = g.receivers.get(*k).cloned().unwrap_or_default();
                    let i = &mut ins[j];
                    if i.src != want {
                        *i = In { name: k.to_string(), src: want.clone(), ..In::default() };
                    }
                    if let Some(dev) = want.strip_prefix("hw:") {
                        if i.hw.is_none() {
                            match Hw::open(dev, k) {
                                Ok(h) => { i.hw = Some(h); }
                                Err(e) => errs.push(e),
                            }
                        }
                        let label = hw_inputs().iter().find(|x| x["id"] == want.as_str()).and_then(|x| x["label"].as_str().map(String::from)).unwrap_or_else(|| dev.to_string());
                        g.labels.insert(k.to_string(), label);
                    } else if !want.is_empty() && i.r.is_none() {
                        match Reader::open(&want) {
                            Some(r) => {
                                if r.rate() != RATE {
                                    errs.push(format!("{k}: {} Hz (COMS runs at {RATE})", r.rate()));
                                }
                                g.labels.insert(k.to_string(), r.label());
                                i.r = Some(r);
                                i.restart();
                            }
                            None => errs.push(format!("{k}: {want} not found")),
                        }
                    }
                }
                g.errors = errs;
                // The router and endpoint returns not open yet: at most REOPENS of them a second, in turn. Why: an
                // asleep endpoint (#38: it starts on its first want) never makes its flow, and each miss scans every
                // MXL domain; 24 misses a second in this real-time thread got it killed by RLIMIT_RTTIME (SIGKILL).
                const REOPENS: usize = 2;
                let missing: Vec<usize> = rtr.iter().chain(ep.iter()).enumerate().filter(|(_, i)| i.r.is_none()).map(|(n, _)| n).collect();
                if !missing.is_empty() {
                    let start = missing.iter().position(|&n| n >= cursor).unwrap_or(0);
                    for k in 0..REOPENS.min(missing.len()) {
                        let n = missing[(start + k) % missing.len()];
                        cursor = n + 1;
                        let i = if n < rtr.len() { &mut rtr[n] } else { &mut ep[n - rtr.len()] };
                        if let Some(r) = Reader::open(&i.src) {
                            i.r = Some(r);
                            i.restart();
                        }
                    }
                }
            }
        }
        let n = ((clock.elapsed().as_secs_f64() * RATE as f64) as usize).min(MAX_BLOCK);
        if n == 0 {
            continue;
        }
        clock += Duration::from_secs_f64(n as f64 / RATE as f64);
        // One block of each receiver: the IFB programs stereo, the others mono.
        for (j, (i, b)) in ins.iter_mut().zip(rx_buf.iter_mut()).enumerate() {
            i.take_into(n, ifb_rx.contains(&j), b);
        }
        for (i, b) in rtr.iter_mut().zip(rtr_buf.iter_mut()) {
            i.take_into(n, false, b);
        }
        // Each panel's receive, as its endpoint made it (A/B failover, a turret's chain: endpoint.rs).
        for (i, b) in ep.iter_mut().zip(ep_buf.iter_mut()) {
            i.take_into(n, false, b);
        }
        let mut g = lock(state());
        // The mic of each turret: its own receive is heard only while MIC ON is latched or TALKBACK held.
        let mut mic_heard = false;
        for i in 0..LINES {
            let l = &mut ep_buf[2 * LINES + i][0];
            if !g.turrets[i].open() { l.fill(0.0); }
            mic_heard |= peak(l) > wbs_rackio::pace::QUIET;
            wbs_mxl::write_planar(&mic_out[i], std::slice::from_ref(l));
        }
        // The M451: the keyed mics, the compressor, the level and the slate.
        let (thr, lvl) = (g.threshold_decibels, linear_gain(g.level_decibels));
        talk.clear();
        talk.resize(n, 0.0);
        silent.clear();
        silent.resize(n, 0.0);
        let (op, prod) = (&rx_buf[rx_index("op")][0], &rx_buf[rx_index("prod")][0]);
        let mut gr_max = 0.0f64;
        // No key held and no slate: the talk is silence, and the envelope only falls. Why: a log10 for each sample
        // of silence, 48,000 a second, on an idle Tap (Tap #38). The fall is the same as sample by sample.
        let keyed = g.operator_talk || g.producer_talk || g.slate;
        if !keyed {
            env *= (1.0 - rel).powi(n as i32);
        }
        for i in (0..n).filter(|_| keyed) {
            let mut v = 0.0;
            if g.operator_talk { v += op[i]; }
            if g.producer_talk { v += prod[i]; }
            let a = v.abs();
            env += (a - env) * if a > env { atk } else { rel };
            let over = 20.0 * env.max(1e-9).log10() - thr;
            let gr = if over > 0.0 { (over * (1.0 - 1.0 / 5.0)).min(30.0) } else { 0.0 };
            gr_max = gr_max.max(gr);
            let mut s = v * linear_gain(-gr) * lvl;
            if g.slate {
                phase = (phase + SLATE_HERTZ / RATE as f64) % 1.0;
                s += linear_gain(SLATE_DBFS) * (std::f64::consts::TAU * phase).sin();
            }
            talk[i] = s;
        }
        g.gain_reduction_decibels = gr_max;
        // The sources in the order of SOURCES: TALK, PROGRAM, the 24 panels, the router's transmitters.
        let pgm = rx_index("program");
        let src = |k: usize| -> &[f64] {
            match k {
                0 => &talk,
                1 => &rx_buf[pgm][0],
                k if k < 2 + 3 * LINES => &ep_buf[k - 2][0],
                k => &rtr_buf[k - 2 - 3 * LINES][0],
            }
        };
        for (k, name) in SOURCES.iter().enumerate() {
            set_peak(&mut g.source_peak, name, peak(src(k)));
        }
        // The own CUE input of a line or panel, when it has one, in place of PROGRAM.
        let cue = |d: usize| -> Option<&[f64]> {
            let (c, j) = cue_rx[d].as_ref()?;
            g.receivers.get(c).is_some_and(|f| !f.is_empty()).then(|| rx_buf[*j][0].as_slice())
        };
        mix_into(&g, &src, &cue, n, &mut mix, &mut party);
        for (j, d) in DESTS.iter().enumerate() {
            set_peak(&mut g.destination_peak, d, peak(&mix[j]));
            if let Some(o) = &outs[j] {
                wbs_mxl::write_planar(o, std::slice::from_ref(&mix[j]));
            }
        }
        // Each turret hears its own STN n mix: the speaker and the two headset sides at their levels. The speaker is
        // dimmed while the turret's patched mic is open (COMS#3, turret.rs).
        for (i, o) in stn_out.iter().enumerate() {
            let patched = g.receivers.get(&stn_keys[i]).is_some_and(|f| !f.is_empty());
            turret_into(&mut g.turrets[i], &mix[stn_dst + i], patched, &mut stn_buf);
            g.turrets[i].peak = stn_buf.iter().map(|c| peak(c)).fold(0.0, f64::max);
            wbs_mxl::write_planar(o, &stn_buf);
        }
        // The IFBs: each input of the order is a gate that is open while it talks. The first open input is heard over
        // the program, and the program goes down while one is open.
        let (down, up) = (1.0 / (0.01 * RATE as f64), 1.0 / (0.5 * RATE as f64));
        for (k, j) in ret_rx.iter().enumerate() { g.return_peak[k] = peak(&rx_buf[*j][0]); }
        for k in 0..IFBS {
            let low = linear_gain(g.ifb[k].depth_decibels);
            let sigs: [&[f64]; IFB_ORDER] = std::array::from_fn(|j| {
                let o = g.ifb[k].order[j].as_str();
                if IFB_BUSES.contains(&o) {
                    mix[dst_index(o)].as_slice()
                } else {
                    SOURCES.iter().position(|s| *s == o).map_or(silent.as_slice(), &src)
                }
            });
            let hot: [bool; IFB_ORDER] = std::array::from_fn(|j| peak(sigs[j]) > linear_gain(IFB_KEY_DBFS));
            let f = &mut g.ifb[k];
            for j in 0..IFB_ORDER {
                f.hold[j] = if hot[j] && !f.order[j].is_empty() { IFB_HOLD_SECONDS * RATE as f64 } else { (f.hold[j] - n as f64).max(0.0) };
            }
            f.live = (0..IFB_ORDER).find(|j| f.hold[*j] > 0.0);
            let talk: &[f64] = f.live.map(|j| sigs[j]).unwrap_or(&silent);
            // The matrix's own crosspoints into this IFB are always heard. The program goes down while they talk.
            let direct = &mix[ifb_dst[k]];
            let target = if f.live.is_some() || peak(direct) > linear_gain(IFB_KEY_DBFS) { low } else { 1.0 };
            let ifb_pgm = &rx_buf[ifb_rx[k]];
            for o in ifb_buf.iter_mut() {
                o.clear();
                o.resize(n, 0.0);
            }
            for i in 0..n {
                f.program_gain = if f.program_gain > target { (f.program_gain - down).max(target) } else { (f.program_gain + up).min(target) };
                for c in 0..2 {
                    ifb_buf[c][i] = ifb_pgm[c][i] * f.program_gain + talk[i] + direct[i];
                }
            }
            g.ifb_peak[k] = peak(&ifb_buf[0]).max(peak(&ifb_buf[1]));
            wbs_mxl::write_planar(&ifb_out[k], &ifb_buf);
        }
        // Sound out (a destination, an IFB, an announcer's mic) or a slate keeps the short pace; the next sleep
        // follows it. Why outputs only: a source that no crosspoint takes (a tone on a router transmitter) is no work.
        let quiet = wbs_rackio::pace::QUIET;
        let heard = g.slate || mic_heard || mix.iter().any(|m| peak(m) > quiet) || g.ifb_peak.iter().any(|p| *p > quiet);
        wait = pace.after(heard, Instant::now());
    }
}

/// Gives the place of receiver `k` in RX. Why: the engine keeps its receivers in a Vec in the order of RX.
fn rx_index(k: &str) -> usize {
    RECEIVER_SLOTS.iter().position(|r| *r == k).expect("a COMS receiver")
}

/// Gives the place of destination `d` in DESTS. Why: the mix keeps one block for each destination, in this order.
fn dst_index(d: &str) -> usize {
    DESTS.iter().position(|x| *x == d).expect("a COMS destination")
}

/// Sets the peak of `k` in a meter map: in place, a new key only the first time. Why: no String per pass.
fn set_peak(m: &mut BTreeMap<String, f64>, k: &str, v: f64) {
    match m.get_mut(k) {
        Some(p) => *p = v,
        None => {
            m.insert(k.to_string(), v);
        }
    }
}

/// Gives the loudest sample of a block (linear). Why: the meters and the IFB gates.
fn peak(v: &[f64]) -> f64 {
    v.iter().fold(0.0f64, |m, x| m.max(x.abs()))
}

/// Mixes one block of the matrix into `mix` (one block for each destination, in the order of DESTS, kept by the
/// caller). Each destination is the sum of its crosspoints that are on, each at its send level. For a line or a
/// panel, PROGRAM is its own CUE input when `cue` gives one. Then the party line: each LINE, PNL and STN on it hears
/// the party minus its own voice (mix-minus). `src(k)` gives source k of SOURCES; `party` is a buffer for the copy.
///
/// Why: the worker and the tests use it. Only the crosspoints that are on are added. It does not allocate once the
/// buffers have the capacity (docs/ELASTIC-DSP.md R4, Ward-Beck-Audio-Tap#17).
pub(crate) fn mix_into<'a>(
    g: &Coms,
    src: &impl Fn(usize) -> &'a [f64],
    cue: &impl Fn(usize) -> Option<&'a [f64]>,
    n: usize,
    mix: &mut Vec<Vec<f64>>,
    party: &mut Vec<f64>,
) {
    mix.resize_with(DESTS.len(), Vec::new);
    for m in mix.iter_mut() {
        m.clear();
        m.resize(n, 0.0);
    }
    // Only the crosspoints that are on (most of the 32 × 57 are off), and only sources that carry a sample: adding a
    // block of zeros changes nothing. Why: the pre-routed crosspoints summed silence for every frame on an idle Tap
    // (Ward-Beck-Audio-Tap#38). Each source is looked at once a pass.
    let zero = |v: &[f64]| v.iter().all(|x| *x == 0.0);
    let silent: Vec<bool> = (0..SOURCES.len()).map(|k| zero(src(k))).collect();
    for ((s, d), x) in g.crosspoints.iter().filter(|(_, x)| x.on) {
        if s == d {
            continue;
        }
        let (Some(di), Some(si)) = (DESTS.iter().position(|x| x == d), SOURCES.iter().position(|x| x == s)) else { continue };
        let v = match (s == "PROGRAM").then(|| cue(di)).flatten() {
            Some(c) if zero(c) => continue,
            Some(c) => c,
            None if silent[si] => continue,
            None => src(si),
        };
        let k = linear_gain(x.decibels);
        for (o, v) in mix[di].iter_mut().zip(v.iter()) {
            *o += k * v;
        }
    }
    party.clear();
    party.extend_from_slice(&mix[dst_index("PARTY")]);
    for (si, l) in SOURCES.iter().enumerate().take(2 + 3 * LINES).skip(2) {
        let x = g.crosspoint(l, "PARTY");
        if !x.on {
            continue;
        }
        if silent[si] && zero(party) {
            continue; // the party and this voice are silence: nothing to add
        }
        let (k, own) = (linear_gain(x.decibels), src(si));
        let m = &mut mix[dst_index(l)];
        for i in 0..n.min(own.len()) {
            m[i] += party[i] - k * own[i];
        }
    }
}

/// Mixes one block like `mix_into`, from maps by name, and gives each destination's block by name.
/// Why: the tests set the sources by name.
#[cfg(test)]
pub(crate) fn mix_block(g: &Coms, src: &BTreeMap<&str, &Vec<f64>>, cues: &BTreeMap<&str, &Vec<f64>>, n: usize) -> BTreeMap<&'static str, Vec<f64>> {
    let silent = vec![0.0; n];
    let by_k = |k: usize| -> &[f64] { src.get(SOURCES[k]).map_or(silent.as_slice(), |v| v.as_slice()) };
    let cue = |d: usize| -> Option<&[f64]> { cues.get(DESTS[d]).map(|v| v.as_slice()) };
    let (mut mix, mut party) = (Vec::new(), Vec::new());
    mix_into(g, &by_k, &cue, n, &mut mix, &mut party);
    DESTS.iter().copied().zip(mix).collect()
}
