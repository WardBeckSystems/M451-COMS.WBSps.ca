// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Tests of the engine's pass, driven with no thread.

use super::*;
use crate::own_process::alone;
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
    if alone(module_path!(), "one_pass_carries_an_announcer_microphone_while_it_is_on", &[]) {
        return;
    }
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

/// The worker sets the engine up (every output flow, every receiver) and carries announcer 1's receive to the
/// microphone flow. It runs in a process of its own: `worker` never returns, and it registers the same flow ids as the
/// other tests of this file.
#[test]
fn worker_opens_every_output_and_reads_the_endpoint_receivers() {
    if !alone(module_path!(), "worker_opens_every_output_and_reads_the_endpoint_receivers", &[]) {
        run_worker();
    }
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
