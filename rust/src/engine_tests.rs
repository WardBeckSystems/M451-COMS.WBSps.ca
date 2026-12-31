// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Tests of the running intercom: a receiver that is changed, the talk keys and the slate, the failover of an endpoint
//! on real rings, the chains of the turrets, and the sleep and the wake of the Tap.
//!
//! Why a process of its own for a test (`in_its_own_process`): the state of COMS, the registered flows and the demand
//! gate are one for the process, and the other tests of this crate use them too. The MXL (Media eXchange Layer) rings
//! of a test stand in a private folder. No test opens a sound card.

use super::*;
use crate::chain::{chain_module, chain_source, rack_out, CHAIN};
use crate::failover::{Leg, Select, HOLD_MILLISECONDS};
use serde_json::{json, Value};
use std::sync::Mutex;
use wbs_plugin::reply::{json_reply, RouteResult};
use wbs_plugin::Plugin;
use wbs_rackio::{HeldReader, Reader};

/// Set in the process that `in_its_own_process` starts.
const CHILD: &str = "WBS_COMS_ENGINE_TEST_CHILD";

/// Runs `body` in a new process of this test program that runs the test `name` only. The process wants the Tap for two
/// seconds after each want.
fn in_its_own_process(name: &str, body: fn()) {
    if std::env::var_os(CHILD).is_some() {
        return body();
    }
    let output = std::process::Command::new(std::env::current_exe().expect("this test program"))
        .args(["--exact", &format!("engine::engine_tests::{name}"), "--nocapture"])
        .env(CHILD, "1")
        .env("WBS_IDLE_SECS", "2")
        .env_remove("WBS_SHM_BASE") // each process then has a private folder for its rings
        .output()
        .expect("the child process runs");
    let text = String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success() && text.contains("1 passed"), "{text}");
}

/// Makes a flow that the test writes, not registered yet.
fn make_source(id: &str) -> Arc<MxlFlow> {
    let home = engine();
    let flow = Arc::new(MxlFlow::new(&home.shared_memory_base_folder(), &home.domain_id(), id, id, RATE, 1, 480_000, 256, "rack"));
    flow.set_clock_locked(false);
    flow.birth();
    flow
}

/// Makes a flow that the test writes, registered, so that a receiver finds it.
fn source(id: &str) -> Arc<MxlFlow> {
    let flow = make_source(id);
    wbs_mxl::register_flow(flow.clone());
    flow
}

/// Gives an output flow its ring, as a reader's want would, with a head that only its writer moves.
fn listen(flow: &Arc<MxlFlow>) {
    flow.set_clock_locked(false);
    flow.birth();
}

/// Writes `sample_count` samples of the constant `level`.
fn write_level(flow: &Arc<MxlFlow>, level: f64, sample_count: usize) {
    wbs_mxl::write_planar(flow, &[vec![level; sample_count]]);
}

/// Sends a POST /api/coms body and gives the reply.
fn post(body: Value) -> Value {
    crate::post(body.as_object().expect("an object")).expect("the body is taken")
}

/// Gives the last `sample_count` samples of a flow.
fn last_samples(flow: &Arc<MxlFlow>, sample_count: usize) -> Vec<f32> {
    let start = (flow.write_head() + flow.buffer_length - sample_count) % flow.buffer_length;
    flow.read_planar(start, sample_count).swap_remove(0)
}

/// Tells if each sample of `block` is `level` (to the rounding of the ring's 32-bit samples).
fn is_level(block: &[f32], level: f64) -> bool {
    block.iter().all(|sample| (f64::from(*sample) - level).abs() < 1e-6)
}

/// Takes what changed, with the work of the opener thread done between two passes. Each look is two seconds after the last,
/// so that a missing flow is tried again.
fn settle(mixer: &mut Mixer, clerk: &mut MatrixClerk) {
    static LOOKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    mixer.pass();
    let later = 2 * LOOKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    mixer.opener.desk().look(Instant::now() + Duration::from_secs(later), clerk);
    mixer.pass(); // a changed receiver starts here, at the head of its flow
}

/// Takes what changed, then mixes one block of the largest size from sources that write `levels`, and gives what comes
/// out on `output`.
fn mix_one_block((mixer, clerk): (&mut Mixer, &mut MatrixClerk), levels: &[(&Arc<MxlFlow>, f64)], output: &Arc<MxlFlow>) -> Vec<f32> {
    settle(mixer, clerk);
    for (flow, level) in levels {
        write_level(flow, *level, MAXIMUM_BLOCK);
    }
    mixer.clock = Instant::now() - Duration::from_secs(1);
    mixer.pass();
    last_samples(output, MAXIMUM_BLOCK)
}

/// The M451 while it runs: the receivers change under it, each microphone needs its key, the slate is a tone 20 decibels
/// under nominal, a source may come late, and a wake plays no old audio.
#[test]
fn the_talk_follows_its_receivers_and_its_keys() {
    in_its_own_process("the_talk_follows_its_receivers_and_its_keys", || {
        let (first, second, producer) = (source("coms-test-operator-1"), source("coms-test-operator-2"), source("coms-test-producer"));
        let shares = input_shares();
        let (mut mixer, mut clerk) = (Mixer::new(Instant::now, Opener::new(OPENER_PLACES), &shares), MatrixClerk::new(&shares));
        let bus = mixer.outputs.destinations[destination_index("TB1")].clone().expect("talk bus 1 has a flow");
        listen(&bus);
        // all levels stay under the threshold: the compressor is at rest and the talk is the sum of its microphones
        post(json!({"rx": {"op": "coms-test-operator-1", "prod": "coms-test-producer"}, "op_talk": true, "level_db": 0, "threshold_db": 0,
            "xp": {"src": "TALK", "dst": "TB1", "on": true, "db": 0}}));
        let levels = [(&first, 0.05), (&second, 0.02), (&producer, 0.04)];
        assert!(is_level(&mix_one_block((&mut mixer, &mut clerk), &levels, &bus), 0.05), "the operator alone");

        let reply = post(json!({"rx": {"op": "coms-test-operator-2"}}));
        assert_eq!(reply["rx"]["op"]["flow"], "coms-test-operator-2");
        assert!(is_level(&mix_one_block((&mut mixer, &mut clerk), &levels, &bus), 0.02), "the changed receiver, and nothing of the first");

        post(json!({"prod_talk": true}));
        assert!(is_level(&mix_one_block((&mut mixer, &mut clerk), &levels, &bus), 0.06), "the operator and the producer");
        post(json!({"op_talk": false}));
        assert!(is_level(&mix_one_block((&mut mixer, &mut clerk), &levels, &bus), 0.04), "the producer alone");

        // a source that is not there yet: named as the error, silent, and taken once it exists
        post(json!({"rx": {"prod": "coms-test-late"}}));
        assert!(is_level(&mix_one_block((&mut mixer, &mut clerk), &levels, &bus), 0.0), "nothing of the receiver before");
        assert!(crate::status()["error"].as_str().is_some_and(|error| error.contains("prod: coms-test-late not found")));
        let late = source("coms-test-late");
        mixer.tries.now();
        assert!(is_level(&mix_one_block((&mut mixer, &mut clerk), &[(&late, 0.03)], &bus), 0.03), "the late source");
        assert_eq!(crate::status()["error"], "");

        // the Tap slept: what the source wrote meanwhile is not played
        write_level(&late, 0.5, RATE as usize);
        mixer.resume();
        assert!(is_level(&mix_one_block((&mut mixer, &mut clerk), &[(&late, 0.03)], &bus), 0.03), "no old audio after a wake");

        post(json!({"rx": {"prod": ""}, "prod_talk": false, "slate": true}));
        let slate = mix_one_block((&mut mixer, &mut clerk), &[(&late, 0.5)], &bus);
        let half_period = (f64::from(RATE) / SLATE_HERTZ / 2.0) as usize;
        let loudest = slate.iter().fold(0.0f32, |loudest, sample| loudest.max(sample.abs()));
        assert!((f64::from(loudest) - linear_gain(SLATE_DBFS)).abs() < 1e-5, "the level of the slate: {loudest}");
        assert!(slate.iter().zip(&slate[half_period..]).all(|(now, later)| (now + later).abs() < 1e-5), "25 hertz");
        post(json!({"slate": false}));
        assert!(is_level(&mix_one_block((&mut mixer, &mut clerk), &[], &bus), 0.0), "each key is off");
    });
}

/// The select of an endpoint on two real rings, block by block with a clock of its own: the backup leg is heard once the
/// primary has not written for more than 20 milliseconds, the primary again after it is healthy for two seconds, and
/// silence when both stop.
#[test]
fn an_endpoint_hears_its_backup_leg_while_the_primary_is_stopped() {
    const BLOCK: usize = 240;
    let (primary_flow, backup_flow) = (make_source("coms-test-leg-a"), make_source("coms-test-leg-b"));
    let input = |flow: &Arc<MxlFlow>| ReceiverInput { source: flow.flow_id.clone(), reader: HeldReader::new(Reader::Own(flow.clone())), cursor: flow.write_head(), ..ReceiverInput::default() };
    let mut primary = input(&primary_flow);
    let mut select = Select::new("line1", Arc::default());
    let mut now = Instant::now();
    let mut block = [Vec::new(), Vec::new()];
    // Runs one block of 5 milliseconds. Gives the leg and the last sample of what is heard.
    let mut step = |select: &mut Select, primary_writes: bool, backup_writes: bool| {
        if primary_writes { write_level(&primary_flow, 0.5, BLOCK); }
        if backup_writes { write_level(&backup_flow, 0.25, BLOCK); }
        now += Duration::from_millis(5);
        primary.take_into(BLOCK, false, &mut block);
        let leg = select.pick(&primary, &mut block[0], 5.0, now);
        (leg, *block[0].last().expect("a block"))
    };

    assert_eq!(step(&mut select, true, true), (None, 0.5), "no backup flow is open: the primary, untouched");
    select.backup = input(&backup_flow);
    assert_eq!(step(&mut select, true, true), (Some(Leg::A), 0.5));
    for _ in 0..4 {
        assert_eq!(step(&mut select, false, true), (Some(Leg::A), 0.0), "stopped for 20 milliseconds at the most");
    }
    // the crossfade takes 5 milliseconds: at the end of the block the backup is there whole
    let (leg, sample) = step(&mut select, false, true);
    assert!(leg == Some(Leg::B) && (sample - 0.25).abs() < 1e-9, "{leg:?} {sample}");
    let healthy_blocks = (HOLD_MILLISECONDS / 5.0) as usize;
    for _ in 1..healthy_blocks {
        assert_eq!(step(&mut select, true, true), (Some(Leg::B), 0.25), "the primary is back, not yet for two seconds");
    }
    let (leg, sample) = step(&mut select, true, true);
    assert!(leg == Some(Leg::A) && (sample - 0.5).abs() < 1e-9, "{leg:?} {sample}");
    for _ in 0..5 {
        step(&mut select, false, false);
    }
    assert_eq!(step(&mut select, false, false), (Some(Leg::Dead), 0.0), "both stopped");
}

/// The source of each rack module of the stand-in for /api/racks.
static RACKS: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// A stand-in for the insert racks: it gives and takes the source of each module, as /api/racks does.
struct StandInRacks;

impl Plugin for StandInRacks {
    fn name(&self) -> &'static str {
        "coms-test-racks"
    }
    fn get(&self, path: &str, _query: &str) -> Option<RouteResult> {
        let racks: serde_json::Map<String, Value> = lock(&RACKS).iter().map(|(id, source)| (id.clone(), json!({"source": source}))).collect();
        (path == "/api/racks").then(|| Ok(json_reply(&json!({"racks": racks}))))
    }
    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        (path == "/api/racks").then(|| {
            let request: Value = serde_json::from_str(body).expect("JSON (JavaScript Object Notation)");
            let text = |key: &str| request[key].as_str().expect("a text").to_string();
            lock(&RACKS).insert(text("id"), text("source"));
            Ok(json_reply(&json!({})))
        })
    }
}

/// Writes `levels` every five milliseconds until `done` tells true, at most 90 seconds.
fn write_until(what: &str, levels: &[(&Arc<MxlFlow>, f64)], done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(90), "waited for {what}: {}", crate::status());
        wbs_rackio::demand::want();
        for (flow, level) in levels {
            write_level(flow, *level, 240);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The intercom as the Tap starts it: the engine, the threads of the endpoints, and the wiring of the turrets' chains.
#[test]
fn the_started_intercom_wires_its_chains_fails_over_and_wakes_again() {
    in_its_own_process("the_started_intercom_wires_its_chains_fails_over_and_wakes_again", run_the_started_intercom);
}

/// The body of the test above, in the child process.
fn run_the_started_intercom() {
    // turret 1 in the order of before (the equaliser took the microphone), turret 2 with a pick of the user
    lock(&RACKS).insert(chain_module(1, 1), chain_source(1, 0));
    lock(&RACKS).insert(chain_module(2, 0), "wbs-user-pick".into());
    wbs_plugin::register(&StandInRacks);
    let (line, announcer) = (source("coms-test-line"), source("coms-test-announcer"));
    start();

    let output = |id: &str| {
        write_until(id, &[], || engine().flow(id).is_some());
        let flow = engine().flow(id).expect("registered");
        listen(&flow);
        flow
    };
    let (line_receive, turret_receive, turret_send) = (output(&receive_flow("line1")), output(&receive_flow("stn1")), output(&flow_id("stnin1")));
    let heard = |flow: &Arc<MxlFlow>, level: f64| is_level(&last_samples(flow, 64), level);
    let leg = || crate::status()["ab"]["line1"].clone();
    let chain_live = || crate::status()["stn"][0]["chain_live"] == true;

    write_until("each chain wired", &[], || lock(&RACKS).len() == LINES * CHAIN.len());
    for turret_number in 1..=LINES {
        for place in 0..CHAIN.len() {
            let wanted = if (turret_number, place) == (2, 0) { "wbs-user-pick".to_string() } else { chain_source(turret_number, place) };
            assert_eq!(lock(&RACKS)[&chain_module(turret_number, place)], wanted, "turret {turret_number}, place {place}");
        }
    }

    post(json!({"rx": {"line1": "coms-test-line", "stn1": "coms-test-announcer"}}));
    write_until("line 1 on its primary leg", &[(&line, 0.3)], || heard(&line_receive, 0.3));
    let backup = source("wbs-webrtc-line1");
    write_until("line 1 on its backup leg", &[(&backup, 0.2)], || heard(&line_receive, 0.2) && leg() == "B");
    write_until("line 1 with no leg", &[], || heard(&line_receive, 0.0) && leg() == "DEAD");

    write_until("turret 1 dry", &[(&announcer, 0.4)], || heard(&turret_receive, 0.4) && heard(&turret_send, 0.4) && !chain_live());
    let chain_end = source(&rack_out(&chain_module(1, CHAIN.len() - 1)));
    write_until("turret 1 through its chain", &[(&announcer, 0.4), (&chain_end, 0.6)], || heard(&turret_receive, 0.6) && heard(&turret_send, 0.4) && chain_live());
    write_until("turret 1 dry again, its chain stopped", &[(&announcer, 0.4)], || heard(&turret_receive, 0.4) && !chain_live());

    // nothing wants the Tap: each writer stops; one want, and the intercom goes on
    wbs_rackio::demand::enable();
    let start = Instant::now();
    loop {
        let head = turret_receive.write_head();
        std::thread::sleep(Duration::from_millis(500));
        if !wbs_rackio::demand::awake() && turret_receive.write_head() == head {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(90), "waited for the sleep");
    }
    write_until("turret 1 after the wake", &[(&announcer, 0.45)], || heard(&turret_receive, 0.45));
}
