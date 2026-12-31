// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The receivers of the COMS engine: an MXL (Media eXchange Layer) flow or a sound card input, read as mono or stereo blocks.
//!
//! Why a separate file: reading a receiver is one job. engine.rs reads each receiver through `ReceiverInput`, and lib.rs lists
//! the sound card inputs in GET (`sound_card_inputs`, re-exported).

use crate::RATE;
use serde_json::{json, Value};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use wbs_rackio::{lock, Reader, MAXIMUM_BLOCK};

/// One receiver: its reader (mono: the mean of its first two channels) and its read position.
///
/// Why: the engine keeps one for each receiver slot and opens it again when the slot changes.
#[derive(Default)]
pub(crate) struct ReceiverInput {
    /// The name of this input in the log: its receiver slot or router input. Why: which input jumped (Tap #62).
    pub(crate) name: String,
    pub(crate) source: String,
    pub(crate) reader: Option<Reader>,
    pub(crate) cursor: usize,
    /// A sound card input (`hw:<source>`): what parec captured, mono, not yet taken.
    pub(crate) sound_card: Option<SoundCard>,
    /// The sound card that a helper thread is opening (`want_sound_card`). Why: the engine never waits for it.
    pub(crate) opening: Option<Receiver<Opened>>,
    /// The description of the wanted sound card, as the face shows it; its name until the helper has read it.
    pub(crate) card_label: String,
    /// Why the last try to open the sound card failed; empty when it did not.
    pub(crate) card_refusal: String,
    /// The read buffers, kept from block to block. Why: no allocation on the audio thread (Ward-Beck-Audio-Tap#17).
    pub(crate) read_buffers: Vec<Vec<f32>>,
    /// Until when a jump is a resync, not a dropout: one `SETTLE` after the reader starts from the head.
    pub(crate) settle: Option<Instant>,
    /// The reader waits for a writer that went back (`wait`).
    pub(crate) holding: bool,
}

/// How long after a start from the head (an open, the Tap awake again) a jump is a resync, not a dropout: 1 s.
///
/// Why: while the Tap sleeps (#36) the writers stop too. Awake, this reader starts from the head, and the writer's
/// first write starts again on the clock (wbs_mxl `clock_head`), as far ahead as the Tap slept. Every ring jumped
/// once at each wake, and the jumps were counted as dropouts: about 30 at the start of a measured minute in a split
/// Tap (Ward-Beck-Audio-Tap#35). A wait that the Tap chose is no dropout (wbs-rackio `dropouts::rest`).
pub(crate) const SETTLE: Duration = Duration::from_secs(1);

/// A sound card input captured by parec: mono (the mean of two channels) at 48 kHz, into a short queue that the
/// engine takes from.
///
/// Why: the user asked for it (user, 2026-12-06: "it could be the windows sound card … or anything as a tx input").
pub(crate) struct SoundCard {
    queue: Arc<Mutex<std::collections::VecDeque<f64>>>,
    child: std::process::Child,
    /// The capture as a link of the paths (`<source>` -> `hw:<source>`), held while parec runs. Why: the SDP (Session Description Protocol) contract
    /// (user, 2026-12-19: "all pipewire and all hardware should be using SDP to signal connections").
    _link: wbs_plugin::path::Link,
}

/// Stops parec. Why: a changed or removed receiver must not leave a parec running.
impl Drop for SoundCard {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl SoundCard {
    /// Starts parec on a PipeWire / PulseAudio source for receiver `slot`, and a thread that fills the queue (at most
    /// 100 milliseconds behind). The capture is first a link of the paths, `<source>` -> `hw:<source>` (wbs_plugin::path::link):
    /// a link that would close a loop (the source is fed by what this receive feeds: feedback) is refused, logged, and
    /// parec is not started. Gives the reason when it does not start. Why: the engine opens `hw:` receivers with it.
    pub(crate) fn open(source: &str, slot: &str) -> Result<SoundCard, String> {
        use std::io::Read;
        let link = match wbs_plugin::path::link(source, &format!("flow:hw:{source}"), format!("COMS {slot} receive: parec")) {
            Ok(link) => link,
            Err(refusal) => {
                refused(&format!("{slot}: {refusal}"));
                return Err(format!("{slot}: {source}: refused, {refusal}"));
            }
        };
        let mut child = std::process::Command::new("parec")
            .args([format!("--device={source}"), "--format=s16le".into(), "--rate=48000".into(), "--channels=2".into(), "--latency-msec=20".into()])
            .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null())
            .spawn().map_err(|_| format!("{slot}: {source}: no parec"))?;
        let Some(mut output) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{slot}: {source}: no parec"));
        };
        let queue: Arc<Mutex<std::collections::VecDeque<f64>>> = Arc::default();
        let writer_queue = queue.clone();
        std::thread::Builder::new().name("coms-hw".into()).spawn(move || {
            let mut bytes = [0u8; 1024];
            while output.read_exact(&mut bytes).is_ok() {
                let mut queue = lock(&writer_queue);
                for frame in bytes.chunks_exact(4) {
                    let left = i16::from_le_bytes([frame[0], frame[1]]) as f64 / 32768.0;
                    let right = i16::from_le_bytes([frame[2], frame[3]]) as f64 / 32768.0;
                    queue.push_back((left + right) * 0.5);
                }
                // Never more than 100 milliseconds behind.
                let over = queue.len().saturating_sub(RATE as usize / 10);
                queue.drain(..over);
            }
        }).map_err(|_| format!("{slot}: {source}: no thread"))?;
        Ok(SoundCard { queue, child, _link: link })
    }
}

/// What the helper thread of one sound card gives back: the card or why it did not open, and its description.
pub(crate) type Opened = (Result<SoundCard, String>, String);

/// Runs `work` on a thread of its own and gives the channel that its result comes on.
///
/// Why: the engine and the endpoints are real-time threads with a 5 milliseconds pass. `pactl`, parec and the loop
/// check of a link (which asks each application, also COMS under its state lock) may all wait, so none of them runs
/// there (WBSps.ca-Site-building-tools#42). The thread gets normal priority (the real-time request resets on fork).
fn on_helper<Outcome: Send + 'static>(work: impl FnOnce() -> Outcome + Send + 'static) -> Receiver<Outcome> {
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    // A thread that does not start drops the sender: the caller sees `Disconnected` and tries again.
    std::thread::Builder::new()
        .name("coms-discover".into())
        .spawn(move || {
            // Nobody listens when the receiver was changed meanwhile: the result (a card) is then dropped, which stops parec.
            let _ = sender.send(work());
        })
        .ok();
    receiver
}

/// Logs a refused capture once while the reason stays the same. Why: the engine tries again each second.
fn refused(why: &str) {
    static LAST: Mutex<String> = Mutex::new(String::new());
    let mut last = lock(&LAST);
    if *last != why {
        wbs_log::warn("coms", &format!("{why}: not captured"));
        *last = why.to_string();
    }
}

/// Gives the hop of a sound card receive `hw:<source>`: the link(s) into it, from the PipeWire source. None when it
/// is not one, or not captured now. Why: the COMS outputs name `hw:<source>` as their input, and the path goes on
/// through it to `pw:<source>` (plugin.rs `hop`).
pub(crate) fn sound_card_hop(flow: &str) -> Option<wbs_plugin::path::Hop> {
    flow.strip_prefix("hw:")?;
    let into: Vec<_> = wbs_plugin::path::links().into_iter().filter(|link| link.to == flow).collect();
    if into.is_empty() {
        return None;
    }
    let mut hop = wbs_plugin::path::Hop::new();
    for link in &into {
        hop = hop.flow(link.from.clone());
    }
    for link in &into {
        hop = hop.step(format!("{} ({} -> {})", link.what, link.from, link.to));
    }
    Some(hop)
}

/// Gives the sound card inputs of this machine (the PipeWire / PulseAudio sources that are not monitors or the
/// Tap's own), as receiver values `hw:<name>` with their descriptions.
///
/// Why: the face lists them for each receiver. The list is cached for 5 s, so that GET does not run pactl each time.
pub fn sound_card_inputs() -> Vec<Value> {
    static CACHE: OnceLock<Mutex<(Instant, Vec<Value>)>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new((Instant::now() - Duration::from_secs(60), Vec::new())));
    let mut cache = lock(cache);
    if cache.0.elapsed() < Duration::from_secs(5) {
        return cache.1.clone();
    }
    let output = std::process::Command::new("pactl").args(["-f", "json", "list", "sources"]).output().ok();
    let list: Vec<Value> = output.and_then(|listing| serde_json::from_slice(&listing.stdout).ok()).unwrap_or_default();
    cache.1 = list.iter().filter_map(|source| {
        let name = source.get("name")?.as_str()?;
        if name.ends_with(".monitor") || name.starts_with("wbs_") { return None; }
        let description = source.get("description").and_then(Value::as_str).unwrap_or(name);
        Some(json!({"id": format!("hw:{name}"), "label": description}))
    }).collect();
    cache.0 = Instant::now();
    cache.1.clone()
}

/// How far behind the writer's head a reader lands after a jump: 20 milliseconds (960 frames at 48 kHz).
///
/// Why: the reader runs on its own 5 milliseconds clock and the writer (an endpoint: a thread, or another process) on its own.
/// A reader that lands right at the head reads short blocks at each jitter of the writer; one that lands `MAXIMUM_BLOCK`
/// behind (as before) sits on the jump line, and each write that comes a little early jumps again: 196 jumps in 10 s
/// of one COMS process (Ward-Beck-Audio-Tap#35).
pub(crate) const LAND: usize = 960;

/// The most a reader keeps behind the head after its block: `MAXIMUM_BLOCK` (100 milliseconds). More is old audio, and the reader
/// skips to `LAND` (one counted jump).
///
/// Why: a writer that stalls more than 50 milliseconds starts again on the clock (wbs_mxl `clock_head`), so its head moves
/// forward by the stall, while this reader, paced by its own clock, never reads more than its block: each stall adds
/// to the delay until it passes this (Ward-Beck-Audio-Tap#35). It must stay above the largest burst of a writer: the
/// capture bridge writes the master flow in 40 milliseconds bursts (parec --latency-msec=40), and a limit of 50 milliseconds jumped on it
/// every few hundred milliseconds.
pub(crate) const KEEP: usize = MAXIMUM_BLOCK;

/// Gives the read position for a block of `sample_count` from `cursor`, with `written_ahead` frames written ahead of it in a ring of `ring_length`,
/// and whether that is a jump (a gap: a dropout). Behind by more than `n + KEEP` (n is at most `MAXIMUM_BLOCK`), the reader
/// goes to `n + LAND` behind the head.
///
/// Why: one rule for the COMS receivers and the endpoints, testable without a ring (see `LAND`, `KEEP`).
pub(crate) fn land(cursor: usize, written_ahead: usize, sample_count: usize, ring_length: usize) -> (usize, bool) {
    if written_ahead > sample_count + KEEP {
        let back = (sample_count + LAND).min(written_ahead);
        let head = (cursor + written_ahead) % ring_length;
        ((head + ring_length - back) % ring_length, true)
    } else {
        (cursor, false)
    }
}

/// Tells whether a reader with `written_ahead` frames between it and its writer's head (ring of `ring_length`) must wait this block of
/// `sample_count`: Some(true) when the writer just went back behind it (by up to `MAXIMUM_BLOCK`: a new hold), Some(false) while it
/// holds and the writer is not yet `n + LAND` ahead (where a landing puts it), None to read. A writer that went back
/// further started again: `land` jumps to it.
///
/// Why: a reader ahead of its writer's head jumped back and played that audio again, counted as a dropout: 337 of 345
/// warnings in 8 h were MXL67-5, "its writer went back" 17 … 29 milliseconds (Ward-Beck-Audio-Tap#62). To wait plays each
/// sample once, in order. The writer's head should not go back at all (wbs_mxl `ClockedWriter::burst`).
pub(crate) fn wait(written_ahead: usize, sample_count: usize, ring_length: usize, holding: &mut bool) -> Option<bool> {
    let back = ring_length - written_ahead;
    if written_ahead > ring_length / 2 && back <= MAXIMUM_BLOCK {
        let new = !*holding;
        *holding = true;
        return Some(new);
    }
    if *holding && written_ahead < sample_count + LAND && written_ahead <= ring_length / 2 {
        return Some(false);
    }
    *holding = false;
    None
}

/// The level under which a skipped sample is silence (-100 dBFS), as at rest in apps/racks worker.rs.
const SILENT: f32 = 1e-5;

impl ReceiverInput {
    /// Counts the jump of `written_ahead` frames from the read position, in a ring of `ring_length`. It reads what is skipped (a late reader
    /// only): silence alone is a quiet skip, not a dropout.
    ///
    /// Why: a resting source writes its silence in 80 milliseconds blocks, so a block 25 milliseconds late passes the jump line, and
    /// nothing is lost (Ward-Beck-Audio-Tap#62). The log names the input and the distance.
    fn jumped(&mut self, written_ahead: usize, to: usize, ring_length: usize) {
        let Some(reader) = &self.reader else { return };
        let milliseconds = wbs_rackio::dropouts::distance_milliseconds(written_ahead, ring_length, reader.rate());
        let skip = (to + ring_length - self.cursor) % ring_length;
        let quiet = milliseconds >= 0.0 && skip <= RATE as usize && {
            reader.read_into(self.cursor, skip, &mut self.read_buffers);
            !self.read_buffers.is_empty() && self.read_buffers.iter().flatten().all(|sample| sample.abs() <= SILENT)
        };
        let input = self.input();
        wbs_rackio::dropouts::counter("coms").jump_on(&input, milliseconds, quiet);
    }

    /// Gives the name of this input in the log: "<name> (<flow>)". Why: which input jumped or held (Tap #62).
    fn input(&self) -> String {
        if self.name.is_empty() { self.source.clone() } else { format!("{} ({})", self.name, self.source) }
    }

    /// Starts reading from the writer's head now, and marks the next `SETTLE` as a resync. Why: see `SETTLE`; the
    /// engine and the endpoints call it when they open a reader and when the Tap is awake again.
    pub(crate) fn restart(&mut self) {
        if let Some(head) = self.reader.as_ref().and_then(Reader::head) {
            self.cursor = head;
        }
        self.settle = Some(Instant::now() + SETTLE);
        self.holding = false;
    }

    /// Gives `sample_count` samples: the samples that it has, then silence. The two channels stay apart when `stereo`.
    ///
    /// Why: the A/B select takes the backup leg's block with it (failover.rs). The engine uses `take_into`.
    pub(crate) fn take(&mut self, sample_count: usize, stereo: bool) -> [Vec<f64>; 2] {
        let mut output = [Vec::new(), Vec::new()];
        self.take_into(sample_count, stereo, &mut output);
        output
    }

    /// Asks for the sound card `device` (a PipeWire / PulseAudio source) on this input. Never waits: a helper thread
    /// opens it, and `poll_sound_card` takes it over. Call it again each second; after a refusal it tries again.
    ///
    /// Why: see `on_helper`.
    pub(crate) fn want_sound_card(&mut self, device: &str) {
        self.poll_sound_card();
        if self.sound_card.is_some() || self.opening.is_some() {
            return;
        }
        if self.card_label.is_empty() {
            self.card_label = device.to_string();
        }
        let (device, slot) = (device.to_string(), self.name.clone());
        self.opening = Some(on_helper(move || {
            let card = SoundCard::open(&device, &slot);
            let wanted = format!("hw:{device}");
            let label = sound_card_inputs().iter().find(|sound_card| sound_card["id"] == wanted.as_str()).and_then(|sound_card| sound_card["label"].as_str().map(String::from)).unwrap_or(device);
            (card, label)
        }));
    }

    /// Takes over the sound card that the helper thread opened, if it is done. Never waits.
    fn poll_sound_card(&mut self) {
        let Some(opening) = &self.opening else { return };
        match opening.try_recv() {
            Ok((card, label)) => {
                self.card_label = label;
                match card {
                    Ok(card) => {
                        self.sound_card = Some(card);
                        self.card_refusal.clear();
                    }
                    Err(refusal) => self.card_refusal = refusal,
                }
                self.opening = None;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => self.opening = None,
        }
    }

    /// Takes `sample_count` samples into `output` (kept by the engine): the samples that it has, then silence. The two channels stay
    /// apart when `stereo`; else `out[0]` is mono and `out[1]` silent. A reader too far behind jumps forward (`land`),
    /// and the jump is counted as a dropout (wbs-rackio `dropouts`, thread "coms").
    ///
    /// Why: the engine takes one block from each receiver every 5 milliseconds, with no allocation (docs/ELASTIC-DSP.md R4, R6;
    /// Ward-Beck-Audio-Tap#17).
    pub(crate) fn take_into(&mut self, sample_count: usize, stereo: bool, out: &mut [Vec<f64>; 2]) {
        for channel in out.iter_mut() {
            channel.clear();
            channel.resize(sample_count, 0.0);
        }
        self.poll_sound_card();
        if let Some(card) = &self.sound_card {
            let mut queue = lock(&card.queue);
            let written_ahead = queue.len().min(sample_count);
            for (sample_index, sample) in queue.drain(..written_ahead).enumerate() {
                out[0][sample_index] = sample;
                out[1][sample_index] = sample;
            }
            return;
        }
        let Some(reader) = &self.reader else { return };
        let Some(head) = reader.head() else {
            self.reader = None;
            return;
        };
        let ring_length = reader.ring_length().max(1);
        let written_ahead = (head + ring_length - self.cursor) % ring_length;
        if let Some(new) = wait(written_ahead, sample_count, ring_length, &mut self.holding) {
            if new && self.settle.is_none_or(|until| Instant::now() >= until) {
                let milliseconds = wbs_rackio::dropouts::distance_milliseconds(written_ahead, ring_length, reader.rate());
                wbs_rackio::dropouts::counter("coms").held_on(&self.input(), milliseconds);
            }
            return;
        }
        let (cursor, jumped) = land(self.cursor, written_ahead, sample_count, ring_length);
        if jumped && self.settle.is_none_or(|until| Instant::now() >= until) {
            self.settle = None;
            self.jumped(written_ahead, cursor, ring_length);
        }
        let Some(reader) = &self.reader else { return };
        self.cursor = cursor;
        let written_ahead = ((head + ring_length - cursor) % ring_length).min(sample_count);
        if written_ahead == 0 {
            return;
        }
        reader.read_into(self.cursor, written_ahead, &mut self.read_buffers);
        self.cursor = (self.cursor + written_ahead) % ring_length;
        let channels = &self.read_buffers;
        let channel_count = channels.len();
        for sample_index in 0..written_ahead {
            let left = channels.first().and_then(|sample| sample.get(sample_index)).copied().unwrap_or(0.0) as f64;
            let right = if channel_count > 1 { channels[1].get(sample_index).copied().unwrap_or(0.0) as f64 } else { left };
            if stereo {
                out[0][sample_index] = left;
                out[1][sample_index] = right;
            } else {
                out[0][sample_index] = (left + right) * 0.5;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A capture that would close a loop (the sound card source is fed by its own receive) is refused before parec
    /// starts; the receive is then not a link of the paths.
    #[test]
    fn a_looped_capture_is_refused_without_parec() {
        let source = "wbs_test_coms_loop_src";
        let back = wbs_plugin::path::link(&format!("flow:hw:{source}"), source, "test: the receive played back into its source").expect("a link");
        let refusal = SoundCard::open(source, "stn9").err().expect("refused");
        assert!(refusal.contains("refused"), "{refusal}");
        assert!(sound_card_hop(&format!("hw:{source}")).is_none(), "no capture link");
        drop(back);
    }

    /// The audio thread does not wait for a sound card: it reads silence while the helper thread is busy, and takes
    /// the result at the next block after the helper is done.
    #[test]
    fn a_slow_sound_card_does_not_hold_the_audio_thread() {
        let (let_it_go, held) = std::sync::mpsc::channel::<()>();
        let mut input = ReceiverInput { name: "op".into(), ..ReceiverInput::default() };
        input.opening = Some(on_helper(move || {
            let _ = held.recv();
            (Err("op: refused".to_string()), "A Microphone".to_string())
        }));
        let mut block = [Vec::new(), Vec::new()];
        // Returns at once, although the helper is held.
        input.take_into(240, false, &mut block);
        assert!(input.opening.is_some() && input.card_refusal.is_empty());
        assert!(block[0].len() == 240 && block[0].iter().all(|sample| *sample == 0.0));
        let_it_go.send(()).unwrap();
        for _ in 0..200 {
            input.take_into(240, false, &mut block);
            if input.opening.is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!((input.card_refusal.as_str(), input.card_label.as_str()), ("op: refused", "A Microphone"));
        assert!(input.sound_card.is_none());
    }

    /// A reader near the head keeps its place; one behind by more than a block + `KEEP` lands `LAND` behind the
    /// block, once: the next block of a writer that comes a little early is no jump (Ward-Beck-Audio-Tap#35).
    #[test]
    fn a_late_reader_lands_once_with_room() {
        let (ring_length, sample_count) = (480_000, 240);
        assert_eq!(land(1000, sample_count + 300, sample_count, ring_length), (1000, false));
        assert_eq!(land(1000, sample_count + KEEP, sample_count, ring_length), (1000, false));
        let (cursor, jumped) = land(1000, 7 * 48_000, sample_count, ring_length);
        assert!(jumped);
        let head = 1000 + 7 * 48_000;
        assert_eq!(head - cursor, sample_count + LAND);
        // Read the block, then the writer writes one block and 3 milliseconds early: still no jump.
        let written_ahead = head - (cursor + sample_count) + sample_count + 144;
        assert!(!land(cursor + sample_count, written_ahead, sample_count, ring_length).1);
        // Wrap round the ring.
        let (cursor, jumped) = land(ring_length - 10, sample_count + KEEP + 1, sample_count, ring_length);
        assert!(jumped);
        assert_eq!((cursor + sample_count + LAND) % ring_length, (ring_length - 10 + sample_count + KEEP + 1) % ring_length);
        // A reader that slept 100 milliseconds takes its whole block: no jump.
        assert_eq!(land(1000, MAXIMUM_BLOCK + LAND, MAXIMUM_BLOCK, ring_length), (1000, false));
        // A writer that writes 40 milliseconds at once (the capture bridge), right after a landing: no jump.
        assert!(!land(cursor, sample_count + LAND + 1920, sample_count, ring_length).1);
    }

    /// The tests that read the process's "coms" counter run one at a time. Why: the counter is one for the process.
    static COUNTER: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// A jump over silence loses nothing and is no dropout; one over sound is; a writer that went back is waited for
    /// (Ward-Beck-Audio-Tap#62).
    #[test]
    fn a_jump_over_silence_is_no_dropout() {
        let _one = COUNTER.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let directory = std::env::temp_dir().join(format!("wbs-coms-quiet-{}", std::process::id()));
        let flow = Arc::new(wbs_mxl::MxlFlow::new(&directory.to_string_lossy(), "dom", "wbs-coms-test-quiet", "TEST", RATE, 1, 480_000, 256, "rack"));
        flow.set_clock_locked(false);
        flow.birth();
        let counter = wbs_rackio::dropouts::counter("coms");
        let count = || (counter.jumps.load(std::sync::atomic::Ordering::Relaxed), counter.quiet.load(std::sync::atomic::Ordering::Relaxed));
        let mut input = ReceiverInput { name: "stn2".into(), source: flow.flow_id.clone(), reader: Some(Reader::Own(flow.clone())), cursor: flow.write_head(), ..ReceiverInput::default() };
        let (jumps, quiet) = count();
        // A resting source writes 80 milliseconds at a time, and one block comes 30 milliseconds late.
        wbs_mxl::write_planar(&flow, &[vec![0.0; 3840 + 1440]]);
        input.take(240, false);
        assert_eq!(count(), (jumps, quiet + 1), "silence");
        input.cursor = flow.write_head();
        wbs_mxl::write_planar(&flow, &[vec![0.25; 5280]]);
        input.take(240, false);
        assert_eq!(count(), (jumps + 1, quiet + 1), "sound was lost");
        // The writer's head is set back behind the read position: the reader holds, no jump.
        input.cursor = (flow.write_head() + 480) % flow.buffer_length;
        let held = counter.held.load(std::sync::atomic::Ordering::Relaxed);
        input.take(240, false);
        assert_eq!(count(), (jumps + 1, quiet + 1), "the writer went back: no jump");
        assert_eq!(counter.held.load(std::sync::atomic::Ordering::Relaxed), held + 1, "one hold");
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// A reader whose writer goes back waits for it: no jump, no sample played twice, and it reads again once the
    /// writer is a block and `LAND` ahead; every sample comes once and in order (Ward-Beck-Audio-Tap#62).
    #[test]
    fn a_writer_that_goes_back_is_waited_for() {
        let _one = COUNTER.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let directory = std::env::temp_dir().join(format!("wbs-coms-hold-{}", std::process::id()));
        let flow = Arc::new(wbs_mxl::MxlFlow::new(&directory.to_string_lossy(), "dom", "wbs-coms-test-hold", "TEST", RATE, 1, 480_000, 256, "rack"));
        flow.set_clock_locked(false);
        flow.birth();
        let counter = wbs_rackio::dropouts::counter("coms");
        let jumps = || counter.jumps.load(std::sync::atomic::Ordering::Relaxed) + counter.quiet.load(std::sync::atomic::Ordering::Relaxed);
        let mut input = ReceiverInput { name: "MXL67-5".into(), source: flow.flow_id.clone(), reader: Some(Reader::Own(flow.clone())), cursor: flow.write_head(), ..ReceiverInput::default() };
        let jumps_before = jumps();
        // A ramp: sample k has the value k, so that a repeat or a skip shows.
        let mut next_value = 0usize;
        let write = |count: usize, next_value: &mut usize| {
            let block: Vec<f64> = (0..count).map(|offset| (*next_value + offset) as f64).collect();
            wbs_mxl::write_planar(&flow, &[block]);
            *next_value += count;
        };
        let mut got = Vec::new();
        write(240 + LAND, &mut next_value);
        for _ in 0..20 {
            write(240, &mut next_value);
            got.extend(input.take(240, false)[0].iter().copied());
        }
        // The writer goes back 25 milliseconds (1200 frames) behind the reader and writes on from there.
        let back = (flow.write_head() + 480_000 - 240 - LAND - 1200) % 480_000;
        flow.write_head.store(back, std::sync::atomic::Ordering::Release);
        next_value -= 240 + LAND + 1200;
        let mut silent = 0;
        for _ in 0..40 {
            write(240, &mut next_value);
            let block = input.take(240, false)[0].clone();
            silent += block.iter().filter(|block| **block == 0.0).count();
            got.extend(block.into_iter().filter(|block| *block != 0.0));
        }
        assert_eq!(jumps(), jumps_before, "no jump");
        assert!(input.holding || silent > 0);
        assert!(silent >= 1200, "it waited: {silent}");
        // The samples that came are in order, none twice.
        let got: Vec<f64> = got.into_iter().filter(|block| *block != 0.0).collect();
        assert!(got.windows(2).all(|pair| pair[1] > pair[0]), "in order, none twice");
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// `wait`: a writer behind by up to `MAXIMUM_BLOCK` holds; further back is a restart (land jumps); a holding reader
    /// waits until the writer is `n + LAND` ahead.
    #[test]
    fn wait_holds_only_for_a_writer_a_little_behind() {
        let (ring_length, sample_count) = (480_000, 240);
        let mut holding = false;
        assert_eq!(wait(sample_count, sample_count, ring_length, &mut holding), None);
        assert_eq!(wait(ring_length - 1200, sample_count, ring_length, &mut holding), Some(true));
        assert_eq!(wait(ring_length - 600, sample_count, ring_length, &mut holding), Some(false));
        assert_eq!(wait(sample_count, sample_count, ring_length, &mut holding), Some(false), "not yet a block and LAND ahead");
        assert_eq!(wait(sample_count + LAND, sample_count, ring_length, &mut holding), None);
        assert!(!holding);
        assert_eq!(wait(ring_length - MAXIMUM_BLOCK - 1, sample_count, ring_length, &mut holding), None, "far back: a restart, land jumps");
    }

    /// A restart marks one `SETTLE` as a resync (the wake of the Tap is no dropout), and keeps the place of a reader
    /// that has no ring yet.
    #[test]
    fn a_restart_settles_for_one_second() {
        let mut input = ReceiverInput { cursor: 7, ..ReceiverInput::default() };
        assert!(input.settle.is_none());
        input.restart();
        assert_eq!(input.cursor, 7);
        let settle_time = input.settle.expect("a settle time");
        assert!(settle_time > Instant::now() + SETTLE - Duration::from_millis(100) && settle_time <= Instant::now() + SETTLE);
    }
}
