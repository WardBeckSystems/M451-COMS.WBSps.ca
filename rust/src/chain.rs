// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The processing chains of the turrets: each M7886 turret's microphone goes through a gate, an equaliser and a compressor of the
//! insert racks.
//!
//! The user asked for it (user, 2026-12-10: "Right beside each announcer turret I would like an `equaliser` and Compressor and
//! GATE. So turret then channel of processing for the microphone").
//!
//! Why a separate file: the chains are one job: their names, their wiring over /api/racks, and the read of their
//! output. lib.rs re-exports the names; engine.rs reads the output.

use crate::inputs::InputShare;
use crate::{flow_id, LINES};
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use wbs_rackio::HeldReader;

/// The modules of a turret's microphone chain, in the order of the signal: gate, equaliser, compressor.
///
/// Why: the user asked for this order (user, 2026-12-10: "turret then channel of processing for the microphone"; "in
/// the turret the gate comes before the `eq`").
pub const CHAIN: [&str; 3] = ["M467", "M462B", "M466"];
/// Gives the rack module at place `place` of the chain of turret `turret_number` (1-based): M467.41, M462B.41, M466.41 for `STN` 1 …
/// .48. Why: each turret has its own three modules.
pub fn chain_module(turret_number: usize, place: usize) -> String {
    format!("{}.{}", CHAIN[place], 40 + turret_number)
}
/// Gives the output flow of a rack module (the name that apps/racks gives it). Why: each place of a chain takes the
/// output of the place before.
pub fn rack_out(id: &str) -> String {
    format!("wbs-rack-{}", id.to_ascii_lowercase().replace('.', "-"))
}
/// Gives the source of place `place` of the chain of turret `turret_number`: the turret's microphone send, then the output of the module
/// before. Why: `wire_chains` sets it.
pub fn chain_source(turret_number: usize, place: usize) -> String {
    if place == 0 { flow_id(&format!("stnin{turret_number}")) } else { rack_out(&chain_module(turret_number, place - 1)) }
}

/// The end of a turret's chain: the output of the M466 (its last place), read while it moves.
///
/// Why: the engine uses the processed microphone while the chain runs, and the dry microphone when it stops.
pub(crate) struct ChainReturn {
    pub(crate) source: String,
    pub(crate) reader: Option<HeldReader>,
    pub(crate) cursor: usize,
    /// The read buffers, kept from block to block.
    read_buffers: Vec<Vec<f32>>,
    /// The head that was last seen, and when it last moved.
    head: Option<usize>,
    moved: Instant,
    /// The reader waits for a writer that went back (inputs.rs `wait`).
    holding: bool,
}

impl ChainReturn {
    /// Makes a reader of a chain output that is not open yet. Why: the opener thread opens it when the flow exists.
    pub(crate) fn new(source: String, now: Instant) -> ChainReturn {
        ChainReturn { source, reader: None, cursor: 0, read_buffers: Vec::new(), head: None, moved: now, holding: false }
    }
    /// Takes the reader that was opened, from its head, with the buffers in `share`. Gives the one before.
    pub(crate) fn take_reader(&mut self, opened: HeldReader, share: &InputShare) -> Option<HeldReader> {
        share.swap_buffers(&mut self.read_buffers);
        let before = self.reader.replace(opened);
        self.restart();
        before
    }
    /// Starts reading from the writer's head now. Why: what came before is old audio.
    pub(crate) fn restart(&mut self) {
        if let Some(head) = self.reader.as_ref().and_then(HeldReader::head) {
            self.cursor = head;
        }
    }
    /// Tells if the output is open and moved in the last 300 milliseconds. Why: the engine does not wait for a module that
    /// stopped; the microphone goes dry.
    pub(crate) fn alive(&mut self, now: Instant) -> bool {
        let Some(reader) = &self.reader else { return false };
        let head = reader.head();
        if head != self.head {
            self.head = head;
            self.moved = now;
        }
        head.is_some() && now.saturating_duration_since(self.moved) < Duration::from_millis(300)
    }
    /// Takes at most `sample_count` samples (mono: its first channel), then silence, into `block`. Gives false when it has none
    /// (`block` is then as it was). Why: the endpoint takes one block of the processed microphone.
    pub(crate) fn take_into(&mut self, sample_count: usize, block: &mut Vec<f64>) -> bool {
        let Some(reader) = &self.reader else { return false };
        let Some(head) = reader.head() else { return false }; // the endpoint gives the reader back
        let ring_length = reader.reader().ring_length().max(1);
        // The same waiting and landing rules as the receivers (inputs.rs `wait`, `land`, Ward-Beck-Audio-Tap#35, #62).
        let written_ahead = (head + ring_length - self.cursor) % ring_length;
        if crate::inputs::wait(written_ahead, sample_count, ring_length, &mut self.holding).is_some() {
            return false;
        }
        self.cursor = crate::inputs::land(self.cursor, written_ahead, sample_count, ring_length).0;
        let written_ahead = ((head + ring_length - self.cursor) % ring_length).min(sample_count);
        if written_ahead == 0 {
            return false;
        }
        crate::inputs::read_held(reader, self.cursor, written_ahead, &mut self.read_buffers);
        self.cursor = (self.cursor + written_ahead) % ring_length;
        let Some(first) = self.read_buffers.first() else { return false };
        block.clear();
        block.extend(first.iter().map(|sample| f64::from(*sample)));
        block.resize(sample_count, 0.0);
        true
    }
}

/// Tells if place `place` of turret `turret_number`'s chain must be wired again: it receives nothing, or it receives the turret's own
/// microphone send or a module of its own chain but not the one before it (a chain wired in an older order: equaliser, compressor,
/// gate). A source from outside the chain is the user's pick and stays.
///
/// Why: the user, 2026-12-13: "gate first", "then eq", "then comp". A Tap whose racks kept the old order (M462B fed
/// by the microphone send, the M467 after the M466) is put right at start.
pub fn needs_wiring(turret_number: usize, place: usize, now: &str) -> bool {
    if now.is_empty() {
        return true;
    }
    let own = now == flow_id(&format!("stnin{turret_number}")) || (0..CHAIN.len()).any(|other_place| now == rack_out(&chain_module(turret_number, other_place)));
    own && now != chain_source(turret_number, place)
}

/// Wires the turrets' chains: it sets the source of each module of each chain over the racks' own API (Application Programming Interface), unless the
/// module already receives its place in the chain or a pick of the user (a source from outside the chain stays).
///
/// Why: the user asked for it (user, 2026-12-10: "each turret needs this rack setup"). Without /api/racks, the microphones
/// stay dry.
pub(crate) fn wire_chains() {
    for turret_number in 1..=LINES {
        for place in 0..CHAIN.len() {
            let id = chain_module(turret_number, place);
            if rack_source(&id).is_some_and(|source| !needs_wiring(turret_number, place, &source)) {
                continue;
            }
            let body = json!({"id": id, "source": chain_source(turret_number, place)}).to_string();
            match wbs_plugin::route_post("/api/racks", &body) {
                Some(Ok(_)) => wbs_log::information("coms", &format!("TURRET {turret_number}: {id} receives {}", chain_source(turret_number, place))),
                Some(Err(e)) => wbs_log::warn("coms", &format!("TURRET {turret_number}: {id}: {e}")),
                None => {
                    wbs_log::warn("coms", "no /api/racks in this TAP: the turrets' mics stay dry");
                    return;
                }
            }
        }
    }
}

/// Gives the source that a rack module has now (None: no such module yet). Why: `wire_chains` keeps a source that is set.
fn rack_source(id: &str) -> Option<String> {
    let Some(Ok(wbs_plugin::reply::Reply::Json(_, body))) = wbs_plugin::route_get("/api/racks", "") else { return None };
    let reply: Value = serde_json::from_slice(&body).ok()?;
    reply.pointer(&format!("/racks/{}/source", id.replace('~', "~0").replace('/', "~1"))).and_then(Value::as_str).map(str::to_string)
}

#[cfg(test)]
mod order_tests {
    use super::*;

    /// Gate first, then equaliser, then compressor (user, 2026-12-13).
    #[test]
    fn gate_then_equaliser_then_compressor() {
        assert_eq!(CHAIN, ["M467", "M462B", "M466"]);
        assert_eq!(chain_source(1, 0), flow_id("stnin1"));
        assert_eq!(chain_source(1, 1), "wbs-rack-m467-41");
        assert_eq!(chain_source(1, 2), "wbs-rack-m462b-41");
    }

    /// A chain left in the old order (equaliser, compressor, gate) is wired again; the right one and a user's pick stay.
    #[test]
    fn old_order_is_wired_again() {
        // the old order of turret 1
        assert!(needs_wiring(1, 1, &flow_id("stnin1")), "M462B fed by the mic send");
        assert!(!needs_wiring(1, 2, "wbs-rack-m462b-41"), "M466 after the M462B is right");
        assert!(needs_wiring(1, 0, "wbs-rack-m466-41"), "M467 after the M466");
        // the right order
        assert!(!needs_wiring(1, 0, &flow_id("stnin1")));
        assert!(!needs_wiring(1, 1, "wbs-rack-m467-41"));
        // nothing, and a user's pick from outside the chain
        assert!(needs_wiring(3, 0, ""));
        assert!(!needs_wiring(1, 0, "wbs-flow-master-stereo"));
        // another turret's chain is outside this one
        assert!(!needs_wiring(1, 0, "wbs-rack-m466-42"));
    }
}
