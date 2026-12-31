// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The blocks of the matrix in a run that is the same each time: each sample of the destinations, the turrets, the IFBs
//! (Interruptible Foldback) and the microphones, compared with `tests/golden/recorded-matrix.json`, and the proof that a warm
//! pass allocates nothing, frees nothing and opens no file (WardBeckSystems/WBSps.ca-Site-building-tools#64).
//!
//! See endpoint_tests.rs for the clock, the golden files and the whole recording.

use super::*;
use serde_json::{json, Map, Value};
use wbs_pass_proof::{watch, Counting, Found, Noise, Recording, TestClock};

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// The time between two passes, and its frames at 48 kHz.
pub(crate) const STEP: Duration = Duration::from_millis(5);
pub(crate) const STEP_FRAMES: usize = 240;

/// Set in the process that `in_its_own_process` starts.
const CHILD: &str = "WBS_COMS_RECORDING_TEST_CHILD";

/// Runs `body` in a new process of this test program that runs the test `name` (its whole path) only, with a folder of its own
/// for its rings and its settings.
pub(crate) fn in_its_own_process(name: &str, body: fn()) {
    if std::env::var_os(CHILD).is_some() {
        return body();
    }
    let folder = std::env::temp_dir().join(format!("wbs-coms-recording-{}-{}", std::process::id(), name.rsplit(':').next().unwrap_or("")));
    std::fs::create_dir_all(&folder).expect("a folder");
    let output = std::process::Command::new(std::env::current_exe().expect("this test program"))
        .args(["--exact", name, "--nocapture"])
        .env(CHILD, "1")
        .env("WBS_SHM_BASE", &folder)
        .env("HOME", &folder)
        .env("XDG_STATE_HOME", &folder)
        .env("XDG_CONFIG_HOME", &folder)
        .output()
        .expect("the child process runs");
    let _ = std::fs::remove_dir_all(&folder);
    let text = String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success() && text.contains("1 passed"), "{text}");
    text.lines().filter(|line| line.starts_with("MEASURED")).for_each(|line| println!("{line}"));
}

/// Writes the whole recording into `WBS_RECORD_FOLDER`, when it is set, as `name`.
pub(crate) fn write_recording(recording: &Recording, name: &str) {
    if let Some(folder) = std::env::var_os("WBS_RECORD_FOLDER") {
        std::env::set_var("WBS_RECORD_FILE", std::path::Path::new(&folder).join(name));
        recording.write_file();
    }
}

/// The intercom's matrix with its sources, driven by the test.
struct Studio {
    mixer: Mixer,
    clerk: MatrixClerk,
    sources: Vec<Noise>,
    recording: Recording,
    pass: usize,
}

impl Studio {
    fn new() -> Studio {
        TestClock::start_again();
        let own: [(&str, usize); 6] = [("test-coms-operator", 1), ("test-coms-producer", 2), ("test-coms-program", 2), ("test-coms-return", 1), ("test-coms-cue", 1), ("wbs-faders-a1", 2)];
        let sources = own.iter().map(|(id, width)| (id.to_string(), *width)).chain(["line1", "line2", "pnl1", "stn1", "stn2"].iter().map(|slot| (receive_flow(slot), 1)));
        let mut sources: Vec<Noise> = sources.map(|(id, width)| Noise::new(&id, width, 0.2)).collect();
        sources.iter_mut().for_each(|source| source.write(STEP_FRAMES)); // their places are the clock's
        let shares = input_shares();
        let mixer = Mixer::new(TestClock::now, Opener::new(OPENER_PLACES), &shares);
        let mut studio = Studio { mixer, clerk: MatrixClerk::new(&shares), sources, recording: Recording::new("wbs-coms-"), pass: 0 };
        // Each look at the returns takes two of them.
        for _look in 0..(ROUTER.len() + 3 * LINES) {
            studio.mixer.tries.now();
            studio.settle();
        }
        studio
    }

    /// Sends one request, and lets the engine take it while the clock stands still.
    fn post(&mut self, request: Value) {
        crate::post(request.as_object().expect("an object")).expect("the body is taken");
        self.settle();
    }

    fn settle(&mut self) {
        for _look in 0..2 {
            self.mixer.pass();
            self.look();
            self.recording.follow();
        }
        self.mixer.pass();
        self.recording.take();
    }

    /// Does one look of the opener thread. Why: the test has no thread, so that each run is the same.
    fn look(&mut self) {
        self.mixer.opener.desk().look(TestClock::now(), &mut self.clerk);
    }

    /// Moves the clock one step on, and writes each source.
    fn feed(&mut self) {
        TestClock::advance(STEP);
        self.pass += 1;
        for (source_index, source) in self.sources.iter_mut().enumerate() {
            // Each source rests one pass in seven, another one each time, and gives its frames on the next.
            match (self.pass + source_index) % 7 {
                0 => {}
                1 => source.write(2 * STEP_FRAMES),
                _ => source.write(STEP_FRAMES),
            }
        }
    }

    /// Does `passes` recorded passes.
    fn run(&mut self, passes: usize) {
        for _pass in 0..passes {
            self.feed();
            self.mixer.pass();
            self.look();
            self.recording.take();
        }
    }

    /// Patches the sources and the matrix.
    fn patch(&mut self) {
        self.post(json!({"rx": {"op": "test-coms-operator", "prod": "test-coms-producer", "program": "test-coms-program", "ifb1": "test-coms-program", "ret1": "test-coms-return", "cue1": "test-coms-cue"}}));
        for (source, destination) in [("TALK", "TB1"), ("TALK", "LINE1"), ("PROGRAM", "LINE1"), ("PROGRAM", "LINE2"), ("LINE1", "PARTY"), ("PNL1", "PARTY"), ("STN1", "PARTY"), ("STN1", "PNL1"), ("A1", "STN2")] {
            self.post(json!({"xp": {"src": source, "dst": destination, "on": true, "db": -3}}));
        }
    }
}

/// Gives the error, the labels and the meters of the state as text.
fn told() -> String {
    let coms = lock(state());
    format!("{:?} {:?} {:?} {:?} {:?} {:?}", coms.errors, coms.labels, coms.source_peak, coms.destination_peak, coms.ifb_peak, coms.return_peak)
}

#[test]
fn the_recorded_blocks_of_the_matrix_are_the_same() {
    in_its_own_process("engine::matrix_tests::the_recorded_blocks_of_the_matrix_are_the_same", || {
        let mut studio = Studio::new();
        let mut results = Map::new();
        let mut note = |studio: &Studio, when: &str| results.insert(when.into(), json!({"flows": studio.recording.digests(), "told": told()}));
        studio.run(20);
        note(&studio, "as it starts");
        studio.patch();
        studio.run(60);
        note(&studio, "patched");
        studio.post(json!({"op_talk": true, "prod_talk": true}));
        studio.run(60);
        studio.post(json!({"op_talk": false, "slate": true}));
        studio.run(60);
        note(&studio, "talk and slate");
        studio.post(json!({"prod_talk": false, "slate": false, "rx": {"op": "test-coms-not-there", "prod": "test-coms-operator", "cue1": ""}}));
        studio.run(300);
        note(&studio, "other receivers");
        write_recording(&studio.recording, "matrix");
        let golden = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/recorded-matrix.json");
        Recording::check(&golden, &Value::Object(results));
    });
}

/// Also in the passes that look at the wanted receivers and at the missing returns, each second.
#[test]
fn a_warm_pass_of_the_matrix_allocates_nothing_and_opens_no_file() {
    in_its_own_process("engine::matrix_tests::a_warm_pass_of_the_matrix_allocates_nothing_and_opens_no_file", || {
        let mut studio = Studio::new();
        studio.patch();
        studio.run(20);
        for (when, request) in [
            ("patched", json!({})),
            ("while it talks", json!({"op_talk": true, "prod_talk": true, "slate": true})),
            ("while the receivers change", json!({"rx": {"op": "test-coms-not-there", "prod": "test-coms-return"}})),
        ] {
            crate::post(request.as_object().expect("an object")).expect("the body is taken");
            let mut most = Found::NOTHING;
            for _pass in 0..450 {
                studio.feed();
                // The late passes of a busy test machine write a log line, which allocates: they are not the subject here.
                wbs_rackio::dropouts::counter("coms").rest();
                let found = watch(|| {
                    studio.mixer.pass();
                });
                if found.allocations + found.releases + found.file_opens > most.allocations + most.releases + most.file_opens {
                    most = found;
                }
                studio.look();
            }
            assert_eq!(most, Found::NOTHING, "{when}");
        }
    });
}

/// A receiver whose writer makes its flow again comes back. The error of one that is not there ends with it.
#[test]
fn a_receiver_that_is_made_again_comes_back() {
    in_its_own_process("engine::matrix_tests::a_receiver_that_is_made_again_comes_back", || {
        let mut studio = Studio::new();
        studio.post(json!({"rx": {"op": "test-coms-operator", "prod": "test-coms-not-there"}}));
        assert_eq!(crate::status()["error"], "prod: test-coms-not-there not found");
        studio.post(json!({"rx": {"prod": ""}}));
        assert_eq!(crate::status()["error"], "");
        studio.run(10);
        let before = std::mem::replace(&mut studio.sources[0], Noise::new("test-coms-operator", 2, 0.2));
        before.flow.close();
        studio.mixer.pass();
        assert!(studio.mixer.inputs.receivers[0].reader.is_none());
        studio.look();
        studio.run(2);
        assert!(studio.mixer.inputs.receivers[0].reader.is_some());
    });
}
