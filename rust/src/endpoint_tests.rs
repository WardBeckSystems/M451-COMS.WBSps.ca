// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The blocks of a line and of an announcer's turret in a run that is the same each time, compared with
//! `tests/golden/recorded-endpoints.json`, and the proof that a warm pass of an endpoint allocates nothing, frees nothing and
//! opens no file (WardBeckSystems/WBSps.ca-Site-building-tools#64).
//!
//! Each test runs in a process of its own (`in_its_own_process`), because the state of COMS and the flows are one for the
//! process. The test gives the clock (wbs-pass-proof `TestClock`). A meant change of the sound: `WBS_GOLDEN_BLESS=1 cargo
//! test -p wbs-coms recorded`, then commit the files. The whole recording: `WBS_RECORD_FOLDER=<folder>`.

use super::*;
use crate::engine::matrix_tests::{in_its_own_process, write_recording, STEP, STEP_FRAMES};
use serde_json::Map;
use wbs_pass_proof::{watch, Found, Noise, Recording, TestClock};

/// The passes with the clock standing still after each step. Why: what the opener thread opens is taken in them.
const STILL_PASSES: usize = 2;

/// Drives an endpoint: before each pass it calls `step` with the number of the pass and what the pass before it did, until
/// `step` gives false. One look of the opener thread follows each pass.
fn drive(kind: &str, number: u32, step: &mut dyn FnMut(usize, Found) -> bool) {
    let mut given = None;
    let mut endpoint = Endpoint::new(kind, number, TestClock::now, |_, clerk| {
        given = Some(clerk);
        Opener::new(ENDPOINT_PLACES)
    });
    let mut clerk = given.expect("a clerk");
    let mut found = Found::NOTHING;
    for pass in 0.. {
        if !step(pass, found) {
            return;
        }
        let rest = endpoint.rests();
        // The late passes of a busy test machine write a log line, which allocates: they are not the subject here.
        endpoint.dropouts.rest();
        found = watch(|| endpoint.pass(rest));
        endpoint.opener.desk().look(TestClock::now(), &mut clerk);
    }
}

/// The sources of an endpoint and its recording.
struct Studio {
    recording: Recording,
    sources: Vec<(Noise, bool)>,
    steps: usize,
}

impl Studio {
    fn new(slot: &str) -> Studio {
        TestClock::start_again();
        let number = slot.trim_start_matches(char::is_alphabetic);
        let chain = rack_out(&chain_module(number.parse().expect("a number"), CHAIN.len() - 1));
        let sources = [("test-coms-first".to_string(), 1), ("test-coms-second".into(), 2), (format!("wbs-webrtc-{slot}"), 1), (chain, 1)];
        let sources = sources.into_iter().map(|(id, width)| (Noise::new(&id, width, 0.3), true)).collect();
        Studio { recording: Recording::new("wbs-coms-"), sources, steps: 0 }
    }

    /// Takes what the last pass wrote. Moves the clock one step on after the passes with a clock that stands still. Gives the
    /// number of the step when it is a new one.
    fn step(&mut self, pass: usize) -> Option<usize> {
        self.recording.take();
        self.recording.follow();
        if pass < 4 || !pass.is_multiple_of(STILL_PASSES + 1) {
            return None;
        }
        TestClock::advance(STEP);
        self.steps += 1;
        for (source_index, (source, is_on)) in self.sources.iter_mut().enumerate() {
            // Each source rests one pass in seven, another one each time, and gives its frames on the next.
            match (self.steps + source_index) % 7 {
                _ if !*is_on => {}
                0 => {}
                1 => source.write(2 * STEP_FRAMES),
                _ => source.write(STEP_FRAMES),
            }
        }
        Some(self.steps)
    }
}

/// Gives what the state tells of `slot`.
fn told(slot: &str) -> Value {
    let coms = lock(state());
    let turret = slot.strip_prefix("stn").and_then(|number| number.parse::<usize>().ok()).map(|number| coms.turrets[number - 1].chain_live);
    json!({"label": coms.labels.get(slot), "error": coms.endpoint_errors.get(slot), "ab": coms.ab.get(slot), "chain_live": turret})
}

fn receive(slot: &str, source: &str) {
    lock(state()).receivers.insert(slot.into(), source.into());
}

/// One run of `slot`: no receiver, one, another one, the backup leg and the chain with their stops, and no receiver again.
fn record(kind: &str, number: u32) -> Value {
    let slot = format!("{kind}{number}");
    let mut studio = Studio::new(&slot);
    let mut results = Map::new();
    drive(kind, number, &mut |pass, _| {
        let Some(step) = studio.step(pass) else { return true };
        match step {
            100 => receive(&slot, "test-coms-first"),
            700 => studio.sources[0].1 = false,  // the primary stops: the backup leg
            800 => studio.sources[2].1 = false,  // both stopped
            900 => studio.sources[0].1 = true,   // the primary is back
            1000 => studio.sources[3].1 = false, // the chain stops
            1200 => receive(&slot, "test-coms-second"),
            1500 => receive(&slot, "test-coms-not-there"),
            1800 => receive(&slot, ""),
            _ => {}
        }
        if step % 100 == 99 {
            results.insert(format!("{slot} {step:04}"), json!({"flows": studio.recording.digests(), "told": told(&slot)}));
        }
        step < 2000
    });
    write_recording(&studio.recording, &slot);
    Value::Object(results)
}

#[test]
fn the_recorded_blocks_of_an_endpoint_are_the_same() {
    in_its_own_process("endpoint::endpoint_tests::the_recorded_blocks_of_an_endpoint_are_the_same", || {
        let results = json!({"line": record("line", 3), "turret": record("stn", 2)});
        let golden = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/recorded-endpoints.json");
        Recording::check(&golden, &results);
    });
}

/// With no receiver, with a receiver and its backup leg, through the chain, and with a receiver that is not there: also in the
/// passes that look at the wanted receiver, each second.
#[test]
fn a_warm_pass_of_an_endpoint_allocates_nothing_and_opens_no_file() {
    in_its_own_process("endpoint::endpoint_tests::a_warm_pass_of_an_endpoint_allocates_nothing_and_opens_no_file", || {
        for (kind, number) in [("line", 4), ("stn", 5)] {
            let slot = format!("{kind}{number}");
            let mut studio = Studio::new(&slot);
            drive(kind, number, &mut |pass, found| {
                if studio.steps > 20 {
                    assert_eq!(found, Found::NOTHING, "{slot}, step {}, pass {pass}", studio.steps);
                }
                match studio.step(pass) {
                    Some(100) => receive(&slot, "test-coms-first"),
                    Some(500) => receive(&slot, "test-coms-not-there"),
                    Some(800) => receive(&slot, "test-coms-second"),
                    _ => {}
                }
                studio.steps < 1200
            });
        }
    });
}

/// A receiver whose writer makes its flow again comes back, and the endpoint writes on meanwhile.
#[test]
fn a_receiver_that_is_made_again_comes_back() {
    in_its_own_process("endpoint::endpoint_tests::a_receiver_that_is_made_again_comes_back", || {
        receive("pnl3", "test-coms-first");
        let mut studio = Studio::new("pnl3");
        let out = || wbs_mxl::engine().flow(&receive_flow("pnl3")).expect("an output");
        let is_silent = || {
            let flow = out();
            flow.read_planar((flow.write_head() + flow.buffer_length - 100) % flow.buffer_length, 100)[0].iter().all(|sample| *sample == 0.0)
        };
        drive("pnl3".trim_end_matches('3'), 3, &mut |pass, _| {
            match studio.step(pass) {
                Some(1) => {
                    let backup = &mut studio.sources[2];
                    backup.1 = false; // no backup leg takes over
                    wbs_mxl::unregister_flow(&backup.0.flow.flow_id);
                    backup.0.flow.close();
                }
                Some(50) => {
                    assert!(!is_silent());
                    let before = std::mem::replace(&mut studio.sources[0].0, Noise::new("test-coms-first", 2, 0.2));
                    before.flow.close();
                }
                Some(70) => assert!(!is_silent(), "the receiver is back"),
                _ => {}
            }
            studio.steps < 70
        });
        assert!(told("pnl3")["error"].is_null());
    });
}
