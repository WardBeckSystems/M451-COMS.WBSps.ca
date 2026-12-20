// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The receivers of the COMS engine: an MXL flow or a sound card input, read as mono or stereo blocks.
//!
//! Why a separate file: reading a receiver is one job. engine.rs reads each receiver through `In`, and lib.rs lists
//! the sound card inputs in GET (`hw_inputs`, re-exported).

use crate::RATE;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use wbs_rackio::{lock, Reader, MAX_BLOCK};

/// One receiver: its reader (mono: the mean of its first two channels) and its read position.
///
/// Why: the engine keeps one for each receiver slot and opens it again when the slot changes.
#[derive(Default)]
pub(crate) struct In {
    /// The name of this input in the log: its receiver slot or router input. Why: which input jumped (Tap #62).
    pub(crate) name: String,
    pub(crate) src: String,
    pub(crate) r: Option<Reader>,
    pub(crate) cursor: usize,
    /// A sound card input (`hw:<source>`): what parec captured, mono, not yet taken.
    pub(crate) hw: Option<Hw>,
    /// The read buffers, kept from block to block. Why: no allocation on the audio thread (Ward-Beck-Audio-Tap#17).
    pub(crate) buf: Vec<Vec<f32>>,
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
pub(crate) struct Hw {
    q: Arc<Mutex<std::collections::VecDeque<f64>>>,
    child: std::process::Child,
    /// The capture as a link of the paths (`<source>` -> `hw:<source>`), held while parec runs. Why: the SDP contract
    /// (user, 2026-12-19: "all pipewire and all hardware should be using SDP to signal connections").
    _link: wbs_plugin::path::Link,
}

/// Stops parec. Why: a changed or removed receiver must not leave a parec running.
impl Drop for Hw {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Hw {
    /// Starts parec on a PipeWire / PulseAudio source for receiver `slot`, and a thread that fills the queue (max.
    /// 100 ms behind). The capture is first a link of the paths, `<source>` -> `hw:<source>` (wbs_plugin::path::link):
    /// a link that would close a loop (the source is fed by what this receive feeds: feedback) is refused, logged, and
    /// parec is not started. Gives the reason when it does not start. Why: the engine opens `hw:` receivers with it.
    pub(crate) fn open(source: &str, slot: &str) -> Result<Hw, String> {
        use std::io::Read;
        let link = match wbs_plugin::path::link(source, &format!("flow:hw:{source}"), format!("COMS {slot} receive: parec")) {
            Ok(l) => l,
            Err(e) => {
                refused(&format!("{slot}: {e}"));
                return Err(format!("{slot}: {source}: refused, {e}"));
            }
        };
        let mut child = std::process::Command::new("parec")
            .args([format!("--device={source}"), "--format=s16le".into(), "--rate=48000".into(), "--channels=2".into(), "--latency-msec=20".into()])
            .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null())
            .spawn().map_err(|_| format!("{slot}: {source}: no parec"))?;
        let Some(mut out) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{slot}: {source}: no parec"));
        };
        let q: Arc<Mutex<std::collections::VecDeque<f64>>> = Arc::default();
        let w = q.clone();
        std::thread::Builder::new().name("coms-hw".into()).spawn(move || {
            let mut buf = [0u8; 1024];
            while out.read_exact(&mut buf).is_ok() {
                let mut q = lock(&w);
                for f in buf.chunks_exact(4) {
                    let l = i16::from_le_bytes([f[0], f[1]]) as f64 / 32768.0;
                    let r = i16::from_le_bytes([f[2], f[3]]) as f64 / 32768.0;
                    q.push_back((l + r) * 0.5);
                }
                // Never more than 100 ms behind.
                let over = q.len().saturating_sub(RATE as usize / 10);
                q.drain(..over);
            }
        }).map_err(|_| format!("{slot}: {source}: no thread"))?;
        Ok(Hw { q, child, _link: link })
    }
}

/// Logs a refused capture once while the reason stays the same. Why: the engine tries again each second.
fn refused(why: &str) {
    static LAST: Mutex<String> = Mutex::new(String::new());
    let mut l = lock(&LAST);
    if *l != why {
        wbs_log::warn("coms", &format!("{why}: not captured"));
        *l = why.to_string();
    }
}

/// Gives the hop of a sound card receive `hw:<source>`: the link(s) into it, from the PipeWire source. None when it
/// is not one, or not captured now. Why: the COMS outputs name `hw:<source>` as their input, and the path goes on
/// through it to `pw:<source>` (plugin.rs `hop`).
pub(crate) fn hw_hop(flow: &str) -> Option<wbs_plugin::path::Hop> {
    flow.strip_prefix("hw:")?;
    let into: Vec<_> = wbs_plugin::path::links().into_iter().filter(|l| l.to == flow).collect();
    if into.is_empty() {
        return None;
    }
    let mut h = wbs_plugin::path::Hop::new();
    for l in &into {
        h = h.flow(l.from.clone());
    }
    for l in &into {
        h = h.step(format!("{} ({} -> {})", l.what, l.from, l.to));
    }
    Some(h)
}

/// Gives the sound card inputs of this machine (the PipeWire / PulseAudio sources that are not monitors or the
/// Tap's own), as receiver values `hw:<name>` with their descriptions.
///
/// Why: the face lists them for each receiver. The list is cached for 5 s, so that GET does not run pactl each time.
pub fn hw_inputs() -> Vec<Value> {
    static CACHE: OnceLock<Mutex<(Instant, Vec<Value>)>> = OnceLock::new();
    let c = CACHE.get_or_init(|| Mutex::new((Instant::now() - Duration::from_secs(60), Vec::new())));
    let mut c = lock(c);
    if c.0.elapsed() < Duration::from_secs(5) {
        return c.1.clone();
    }
    let out = std::process::Command::new("pactl").args(["-f", "json", "list", "sources"]).output().ok();
    let list: Vec<Value> = out.and_then(|o| serde_json::from_slice(&o.stdout).ok()).unwrap_or_default();
    c.1 = list.iter().filter_map(|s| {
        let n = s.get("name")?.as_str()?;
        if n.ends_with(".monitor") || n.starts_with("wbs_") { return None; }
        let d = s.get("description").and_then(Value::as_str).unwrap_or(n);
        Some(json!({"id": format!("hw:{n}"), "label": d}))
    }).collect();
    c.0 = Instant::now();
    c.1.clone()
}

/// How far behind the writer's head a reader lands after a jump: 20 ms (960 frames at 48 kHz).
///
/// Why: the reader runs on its own 5 ms clock and the writer (an endpoint: a thread, or another process) on its own.
/// A reader that lands right at the head reads short blocks at each jitter of the writer; one that lands `MAX_BLOCK`
/// behind (as before) sits on the jump line, and each write that comes a little early jumps again: 196 jumps in 10 s
/// of one COMS process (Ward-Beck-Audio-Tap#35).
pub(crate) const LAND: usize = 960;

/// The most a reader keeps behind the head after its block: `MAX_BLOCK` (100 ms). More is old audio, and the reader
/// skips to `LAND` (one counted jump).
///
/// Why: a writer that stalls more than 50 ms starts again on the clock (wbs_mxl `clock_head`), so its head moves
/// forward by the stall, while this reader, paced by its own clock, never reads more than its block: each stall adds
/// to the delay until it passes this (Ward-Beck-Audio-Tap#35). It must stay above the largest burst of a writer: the
/// capture bridge writes the master flow in 40 ms bursts (parec --latency-msec=40), and a limit of 50 ms jumped on it
/// every few hundred ms.
pub(crate) const KEEP: usize = MAX_BLOCK;

/// Gives the read position for a block of `n` from `cursor`, with `a` frames written ahead of it in a ring of `len`,
/// and whether that is a jump (a gap: a dropout). Behind by more than `n + KEEP` (n is at most `MAX_BLOCK`), the reader
/// goes to `n + LAND` behind the head.
///
/// Why: one rule for the COMS receivers and the endpoints, testable without a ring (see `LAND`, `KEEP`).
pub(crate) fn land(cursor: usize, a: usize, n: usize, len: usize) -> (usize, bool) {
    if a > n + KEEP {
        let back = (n + LAND).min(a);
        let head = (cursor + a) % len;
        ((head + len - back) % len, true)
    } else {
        (cursor, false)
    }
}

/// Tells whether a reader with `a` frames between it and its writer's head (ring of `len`) must wait this block of
/// `n`: Some(true) when the writer just went back behind it (by up to `MAX_BLOCK`: a new hold), Some(false) while it
/// holds and the writer is not yet `n + LAND` ahead (where a landing puts it), None to read. A writer that went back
/// further started again: `land` jumps to it.
///
/// Why: a reader ahead of its writer's head jumped back and played that audio again, counted as a dropout: 337 of 345
/// warnings in 8 h were MXL67-5, "its writer went back" 17 … 29 ms (Ward-Beck-Audio-Tap#62). To wait plays each
/// sample once, in order. The writer's head should not go back at all (wbs_mxl `ClockedWriter::burst`).
pub(crate) fn wait(a: usize, n: usize, len: usize, holding: &mut bool) -> Option<bool> {
    let back = len - a;
    if a > len / 2 && back <= MAX_BLOCK {
        let new = !*holding;
        *holding = true;
        return Some(new);
    }
    if *holding && a < n + LAND && a <= len / 2 {
        return Some(false);
    }
    *holding = false;
    None
}

/// The level under which a skipped sample is silence (-100 dBFS), as at rest in apps/racks worker.rs.
const SILENT: f32 = 1e-5;

impl In {
    /// Counts the jump of `a` frames from the read position, in a ring of `len`. It reads what is skipped (a late reader
    /// only): silence alone is a quiet skip, not a dropout.
    ///
    /// Why: a resting source writes its silence in 80 ms blocks, so a block 25 ms late passes the jump line, and
    /// nothing is lost (Ward-Beck-Audio-Tap#62). The log names the input and the distance.
    fn jumped(&mut self, a: usize, to: usize, len: usize) {
        let Some(r) = &self.r else { return };
        let ms = wbs_rackio::dropouts::distance_ms(a, len, r.rate());
        let skip = (to + len - self.cursor) % len;
        let quiet = ms >= 0.0 && skip <= RATE as usize && {
            r.read_into(self.cursor, skip, &mut self.buf);
            !self.buf.is_empty() && self.buf.iter().flatten().all(|v| v.abs() <= SILENT)
        };
        let input = self.input();
        wbs_rackio::dropouts::counter("coms").jump_on(&input, ms, quiet);
    }

    /// Gives the name of this input in the log: "<name> (<flow>)". Why: which input jumped or held (Tap #62).
    fn input(&self) -> String {
        if self.name.is_empty() { self.src.clone() } else { format!("{} ({})", self.name, self.src) }
    }

    /// Starts reading from the writer's head now, and marks the next `SETTLE` as a resync. Why: see `SETTLE`; the
    /// engine and the endpoints call it when they open a reader and when the Tap is awake again.
    pub(crate) fn restart(&mut self) {
        if let Some(h) = self.r.as_ref().and_then(Reader::head) {
            self.cursor = h;
        }
        self.settle = Some(Instant::now() + SETTLE);
        self.holding = false;
    }

    /// Gives `n` samples: the samples that it has, then silence. The two channels stay apart when `stereo`.
    ///
    /// Why: the A/B select takes the backup leg's block with it (failover.rs). The engine uses `take_into`.
    pub(crate) fn take(&mut self, n: usize, stereo: bool) -> [Vec<f64>; 2] {
        let mut out = [Vec::new(), Vec::new()];
        self.take_into(n, stereo, &mut out);
        out
    }

    /// Takes `n` samples into `out` (kept by the engine): the samples that it has, then silence. The two channels stay
    /// apart when `stereo`; else `out[0]` is mono and `out[1]` silent. A reader too far behind jumps forward (`land`),
    /// and the jump is counted as a dropout (wbs-rackio `dropouts`, thread "coms").
    ///
    /// Why: the engine takes one block from each receiver every 5 ms, with no allocation (docs/ELASTIC-DSP.md R4, R6;
    /// Ward-Beck-Audio-Tap#17).
    pub(crate) fn take_into(&mut self, n: usize, stereo: bool, out: &mut [Vec<f64>; 2]) {
        for o in out.iter_mut() {
            o.clear();
            o.resize(n, 0.0);
        }
        if let Some(h) = &self.hw {
            let mut q = lock(&h.q);
            let a = q.len().min(n);
            for (i, v) in q.drain(..a).enumerate() {
                out[0][i] = v;
                out[1][i] = v;
            }
            return;
        }
        let Some(r) = &self.r else { return };
        let Some(head) = r.head() else {
            self.r = None;
            return;
        };
        let len = r.len().max(1);
        let a = (head + len - self.cursor) % len;
        if let Some(new) = wait(a, n, len, &mut self.holding) {
            if new && self.settle.is_none_or(|t| Instant::now() >= t) {
                let ms = wbs_rackio::dropouts::distance_ms(a, len, r.rate());
                wbs_rackio::dropouts::counter("coms").held_on(&self.input(), ms);
            }
            return;
        }
        let (cursor, jumped) = land(self.cursor, a, n, len);
        if jumped && self.settle.is_none_or(|t| Instant::now() >= t) {
            self.settle = None;
            self.jumped(a, cursor, len);
        }
        let Some(r) = &self.r else { return };
        self.cursor = cursor;
        let a = ((head + len - cursor) % len).min(n);
        if a == 0 {
            return;
        }
        r.read_into(self.cursor, a, &mut self.buf);
        self.cursor = (self.cursor + a) % len;
        let c = &self.buf;
        let ch = c.len();
        for i in 0..a {
            let l = c.first().and_then(|v| v.get(i)).copied().unwrap_or(0.0) as f64;
            let rr = if ch > 1 { c[1].get(i).copied().unwrap_or(0.0) as f64 } else { l };
            if stereo {
                out[0][i] = l;
                out[1][i] = rr;
            } else {
                out[0][i] = (l + rr) * 0.5;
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
        let src = "wbs_test_coms_loop_src";
        let back = wbs_plugin::path::link(&format!("flow:hw:{src}"), src, "test: the receive played back into its source").expect("a link");
        let e = Hw::open(src, "stn9").err().expect("refused");
        assert!(e.contains("refused"), "{e}");
        assert!(hw_hop(&format!("hw:{src}")).is_none(), "no capture link");
        drop(back);
    }

    /// A reader near the head keeps its place; one behind by more than a block + `KEEP` lands `LAND` behind the
    /// block, once: the next block of a writer that comes a little early is no jump (Ward-Beck-Audio-Tap#35).
    #[test]
    fn a_late_reader_lands_once_with_room() {
        let (len, n) = (480_000, 240);
        assert_eq!(land(1000, n + 300, n, len), (1000, false));
        assert_eq!(land(1000, n + KEEP, n, len), (1000, false));
        let (c, j) = land(1000, 7 * 48_000, n, len);
        assert!(j);
        let head = 1000 + 7 * 48_000;
        assert_eq!(head - c, n + LAND);
        // Read the block, then the writer writes one block and 3 ms early: still no jump.
        let a = head - (c + n) + n + 144;
        assert!(!land(c + n, a, n, len).1);
        // Wrap round the ring.
        let (c, j) = land(len - 10, n + KEEP + 1, n, len);
        assert!(j);
        assert_eq!((c + n + LAND) % len, (len - 10 + n + KEEP + 1) % len);
        // A reader that slept 100 ms takes its whole block: no jump.
        assert_eq!(land(1000, MAX_BLOCK + LAND, MAX_BLOCK, len), (1000, false));
        // A writer that writes 40 ms at once (the capture bridge), right after a landing: no jump.
        assert!(!land(c, n + LAND + 1920, n, len).1);
    }

    /// The tests that read the process's "coms" counter run one at a time. Why: the counter is one for the process.
    static COUNTER: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// A jump over silence loses nothing and is no dropout; one over sound is; a writer that went back is waited for
    /// (Ward-Beck-Audio-Tap#62).
    #[test]
    fn a_jump_over_silence_is_no_dropout() {
        let _one = COUNTER.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("wbs-coms-quiet-{}", std::process::id()));
        let f = Arc::new(wbs_mxl::MxlFlow::new(&dir.to_string_lossy(), "dom", "wbs-coms-test-quiet", "TEST", RATE, 1, 480_000, 256, "rack"));
        f.set_clock_locked(false);
        f.birth();
        let c = wbs_rackio::dropouts::counter("coms");
        let count = || (c.jumps.load(std::sync::atomic::Ordering::Relaxed), c.quiet.load(std::sync::atomic::Ordering::Relaxed));
        let mut i = In { name: "stn2".into(), src: f.flow_id.clone(), r: Some(Reader::Own(f.clone())), cursor: f.write_head(), ..In::default() };
        let (j, q) = count();
        // A resting source writes 80 ms at a time, and one block comes 30 ms late.
        wbs_mxl::write_planar(&f, &[vec![0.0; 3840 + 1440]]);
        i.take(240, false);
        assert_eq!(count(), (j, q + 1), "silence");
        i.cursor = f.write_head();
        wbs_mxl::write_planar(&f, &[vec![0.25; 5280]]);
        i.take(240, false);
        assert_eq!(count(), (j + 1, q + 1), "sound was lost");
        // The writer's head is set back behind the read position: the reader holds, no jump.
        i.cursor = (f.write_head() + 480) % f.buffer_length;
        let held = c.held.load(std::sync::atomic::Ordering::Relaxed);
        i.take(240, false);
        assert_eq!(count(), (j + 1, q + 1), "the writer went back: no jump");
        assert_eq!(c.held.load(std::sync::atomic::Ordering::Relaxed), held + 1, "one hold");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A reader whose writer goes back waits for it: no jump, no sample played twice, and it reads again once the
    /// writer is a block and `LAND` ahead; every sample comes once and in order (Ward-Beck-Audio-Tap#62).
    #[test]
    fn a_writer_that_goes_back_is_waited_for() {
        let _one = COUNTER.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("wbs-coms-hold-{}", std::process::id()));
        let f = Arc::new(wbs_mxl::MxlFlow::new(&dir.to_string_lossy(), "dom", "wbs-coms-test-hold", "TEST", RATE, 1, 480_000, 256, "rack"));
        f.set_clock_locked(false);
        f.birth();
        let c = wbs_rackio::dropouts::counter("coms");
        let jumps = || c.jumps.load(std::sync::atomic::Ordering::Relaxed) + c.quiet.load(std::sync::atomic::Ordering::Relaxed);
        let mut i = In { name: "MXL67-5".into(), src: f.flow_id.clone(), r: Some(Reader::Own(f.clone())), cursor: f.write_head(), ..In::default() };
        let j0 = jumps();
        // A ramp: sample k has the value k, so that a repeat or a skip shows.
        let mut k = 0usize;
        let write = |n: usize, k: &mut usize| {
            let v: Vec<f64> = (0..n).map(|x| (*k + x) as f64).collect();
            wbs_mxl::write_planar(&f, &[v]);
            *k += n;
        };
        let mut got = Vec::new();
        write(240 + LAND, &mut k);
        for _ in 0..20 {
            write(240, &mut k);
            got.extend(i.take(240, false)[0].iter().copied());
        }
        // The writer goes back 25 ms (1200 frames) behind the reader and writes on from there.
        let back = (f.write_head() + 480_000 - 240 - LAND - 1200) % 480_000;
        f.write_head.store(back, std::sync::atomic::Ordering::Release);
        k -= 240 + LAND + 1200;
        let mut silent = 0;
        for _ in 0..40 {
            write(240, &mut k);
            let b = i.take(240, false)[0].clone();
            silent += b.iter().filter(|v| **v == 0.0).count();
            got.extend(b.into_iter().filter(|v| *v != 0.0));
        }
        assert_eq!(jumps(), j0, "no jump");
        assert!(i.holding || silent > 0);
        assert!(silent >= 1200, "it waited: {silent}");
        // The samples that came are in order, none twice.
        let got: Vec<f64> = got.into_iter().filter(|v| *v != 0.0).collect();
        assert!(got.windows(2).all(|p| p[1] > p[0]), "in order, none twice");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `wait`: a writer behind by up to `MAX_BLOCK` holds; further back is a restart (land jumps); a holding reader
    /// waits until the writer is `n + LAND` ahead.
    #[test]
    fn wait_holds_only_for_a_writer_a_little_behind() {
        let (len, n) = (480_000, 240);
        let mut h = false;
        assert_eq!(wait(n, n, len, &mut h), None);
        assert_eq!(wait(len - 1200, n, len, &mut h), Some(true));
        assert_eq!(wait(len - 600, n, len, &mut h), Some(false));
        assert_eq!(wait(n, n, len, &mut h), Some(false), "not yet a block and LAND ahead");
        assert_eq!(wait(n + LAND, n, len, &mut h), None);
        assert!(!h);
        assert_eq!(wait(len - MAX_BLOCK - 1, n, len, &mut h), None, "far back: a restart, land jumps");
    }

    /// A restart marks one `SETTLE` as a resync (the wake of the Tap is no dropout), and keeps the place of a reader
    /// that has no ring yet.
    #[test]
    fn a_restart_settles_for_one_second() {
        let mut i = In { cursor: 7, ..In::default() };
        assert!(i.settle.is_none());
        i.restart();
        assert_eq!(i.cursor, 7);
        let t = i.settle.expect("a settle time");
        assert!(t > Instant::now() + SETTLE - Duration::from_millis(100) && t <= Instant::now() + SETTLE);
    }
}
