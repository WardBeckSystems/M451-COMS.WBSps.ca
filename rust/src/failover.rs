// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The A/B select of each intercom endpoint (XTM.WBSps.ca#91): leg A is the raw PCM (Pulse-Code Modulation) receive (primary), leg B is the
//! WebRTC backup flow `wbs-webrtc-<slot>` (line1 … 8, pnl1 … 8, stn1 … 8).
//!
//! - A → B: the write head of A has not moved for more than 20 milliseconds, and B is alive.
//! - B → A: A is healthy for 2 s without a break (hysteresis).
//! - Both dead: DEAD. The output is silence (neither leg has new samples).
//! - Each switch is a 5 millisecond crossfade (240 samples at 48 kHz).
//! - Alignment: step on switch (the decision of #91). The PCM leg keeps its own latency; the step of 20 … 60 milliseconds at a
//!   switch is heard once.
//!
//! An endpoint with no backup flow stays on A: nothing changes until a WebRTC peer writes its `wbs-webrtc-<slot>`.
//!
//! Why a separate file: the switch is one job. engine.rs calls `Select::pick` for each endpoint, and the tests drive
//! the state machine with made-up ages.

use crate::inputs::{InputShare, ReceiverInput};
use crate::RATE;
use std::sync::Arc;
use std::time::Instant;

/// A leg is dead when its write head has not moved for longer than this (milliseconds).
pub(crate) const STALE_MILLISECONDS: f64 = 20.0;
/// A must be healthy this long without a break before B goes back to A (milliseconds).
pub(crate) const HOLD_MILLISECONDS: f64 = 2000.0;
/// The length of the crossfade at a switch (milliseconds).
pub(crate) const CROSSFADE_MILLISECONDS: f64 = 5.0;

/// The leg that is heard. Why: the state of the switch, and its name in GET /api/coms (`ab`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leg {
    A,
    B,
    Dead,
}

impl Leg {
    /// Gives the name in GET: "A", "B" or "DEAD". Why: the face lights its lamp from it (green, amber, red).
    pub(crate) fn name(self) -> &'static str {
        match self {
            Leg::A => "A",
            Leg::B => "B",
            Leg::Dead => "DEAD",
        }
    }
}

/// The switch state machine of one endpoint, with no clock and no audio.
///
/// Why: `step` takes the ages of the two legs and the time since the last step, so that the tests can drive it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Switch {
    pub(crate) leg: Leg,
    /// How long A has been healthy without a break (milliseconds), while on B.
    healthy_milliseconds: f64,
}

impl Default for Switch {
    /// Starts on A. Why: the primary is the normal state.
    fn default() -> Self {
        Switch { leg: Leg::A, healthy_milliseconds: 0.0 }
    }
}

impl Switch {
    /// Moves the state on by one block. `primary_age` and `backup_age` are the ages of the write heads (milliseconds; infinity when the
    /// leg is not open), `block_milliseconds` is the length of the block (milliseconds). Gives the leg to hear.
    ///
    /// Why: the rules of #91 in one place (A → B at > 20 milliseconds, back after 2 s healthy, DEAD when both are stale).
    pub(crate) fn step(&mut self, primary_age: f64, backup_age: f64, block_milliseconds: f64) -> Leg {
        let (primary_fresh, backup_fresh) = (primary_age <= STALE_MILLISECONDS, backup_age <= STALE_MILLISECONDS);
        self.leg = match self.leg {
            Leg::A if primary_fresh => Leg::A,
            Leg::A | Leg::Dead if backup_fresh && !primary_fresh => Leg::B,
            Leg::A => Leg::Dead,
            // From DEAD there is nothing to keep: A at once when it is back.
            Leg::Dead if primary_fresh => Leg::A,
            Leg::Dead => Leg::Dead,
            Leg::B => {
                self.healthy_milliseconds = if primary_fresh { self.healthy_milliseconds + block_milliseconds } else { 0.0 };
                if self.healthy_milliseconds >= HOLD_MILLISECONDS {
                    Leg::A
                } else if !primary_fresh && !backup_fresh {
                    Leg::Dead
                } else {
                    Leg::B
                }
            }
        };
        if self.leg != Leg::B {
            self.healthy_milliseconds = 0.0;
        }
        self.leg
    }
}

/// Mixes the two legs into `primary`, sample by sample: `share` is the share of B (0 = A, 1 = B). It moves towards the leg
/// by 1 / (5 milliseconds) each sample. In DEAD it stays where it is (both legs are silent).
///
/// Why: a switch without a click. The tests check the length of the fade.
pub(crate) fn crossfade(share: &mut f64, leg: Leg, primary: &mut [f64], backup: &[f64]) {
    let fade_step = 1000.0 / (CROSSFADE_MILLISECONDS * RATE as f64);
    let target = match leg {
        Leg::A => 0.0,
        Leg::B => 1.0,
        Leg::Dead => *share,
    };
    for (sample_index, sample) in primary.iter_mut().enumerate() {
        *share = if *share < target { (*share + fade_step).min(target) } else { (*share - fade_step).max(target) };
        *sample = *sample * (1.0 - *share) + backup.get(sample_index).copied().unwrap_or(0.0) * *share;
    }
}

/// The age of a receiver's write head: when the head last moved.
///
/// Why: the MXL (Media eXchange Layer) ring has no time of its last write, so the engine watches the head from block to block.
#[derive(Default)]
pub(crate) struct Age {
    head: Option<usize>,
    moved: Option<Instant>,
}

impl Age {
    /// Gives the age of the write head of `receiver` now (milliseconds). A sound card input is always fresh; a closed receiver is
    /// infinitely old. Why: `Switch::step` takes it.
    pub(crate) fn of(&mut self, receiver: &ReceiverInput, now: Instant) -> f64 {
        if receiver.has_card() {
            return 0.0;
        }
        let head = receiver.reader.as_ref().and_then(|reader| reader.head());
        if head.is_none() {
            *self = Age::default();
            return f64::INFINITY;
        }
        if head != self.head {
            self.head = head;
            self.moved = Some(now);
        }
        self.moved.map_or(f64::INFINITY, |last_moved| now.duration_since(last_moved).as_secs_f64() * 1000.0)
    }
}

/// The select of one endpoint: its backup receiver, the ages of both legs, the switch and the crossfade.
///
/// Why: engine.rs keeps one for each line, panel and turret.
#[derive(Default)]
pub(crate) struct Select {
    pub(crate) backup: ReceiverInput,
    primary_age: Age,
    backup_age: Age,
    pub(crate) switch: Switch,
    share_of_backup: f64,
    /// The block of the backup leg, kept from block to block.
    block: [Vec<f64>; 2],
}

impl Select {
    /// Makes the select of a receiver slot, on A, with its backup leg wbs-webrtc-<slot> (stn1 → wbs-webrtc-stn1),
    /// not yet open. Why: the WebRTC module writes each peer under this name; the opener thread opens it when it exists.
    pub(crate) fn new(slot: &str, share: Arc<InputShare>) -> Select {
        Select { backup: ReceiverInput::new(&format!("{slot} backup"), &format!("wbs-webrtc-{slot}"), share), ..Select::default() }
    }

    /// Takes the block of the backup leg (always, so that it stays at its head) and mixes the leg that is heard into
    /// `block`. Gives the leg when a backup flow is open, None when there is none (then `block` is not touched).
    ///
    /// Why: the engine calls it for each endpoint after it took the primary block.
    pub(crate) fn pick(&mut self, primary: &ReceiverInput, block: &mut [f64], block_milliseconds: f64, now: Instant) -> Option<Leg> {
        let primary_age = self.primary_age.of(primary, now);
        if self.backup.reader.is_none() {
            self.switch = Switch::default();
            self.share_of_backup = 0.0;
            return None;
        }
        let backup_age = self.backup_age.of(&self.backup, now);
        self.backup.take_into(block.len(), false, &mut self.block);
        let leg = self.switch.step(primary_age, backup_age, block_milliseconds);
        crossfade(&mut self.share_of_backup, leg, block, &self.block[0]);
        Some(leg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Drives a switch through `milliseconds` of 5 millisecond blocks with fixed ages. Why: the tests below.
    fn run(switch: &mut Switch, primary_age: f64, backup_age: f64, milliseconds: f64) -> Leg {
        let mut elapsed = 0.0;
        let mut leg = switch.leg;
        while elapsed < milliseconds {
            leg = switch.step(primary_age, backup_age, 5.0);
            elapsed += 5.0;
        }
        leg
    }

    #[test]
    fn primary_to_backup_after_20_milliseconds() {
        let mut switch = Switch::default();
        assert_eq!(switch.step(20.0, 1.0, 5.0), Leg::A, "20 ms is still fresh");
        assert_eq!(switch.step(25.0, 1.0, 5.0), Leg::B, "older than 20 ms: the backup");
    }

    #[test]
    fn back_to_primary_after_2_seconds_healthy() {
        let mut switch = Switch::default();
        switch.step(100.0, 1.0, 5.0);
        assert_eq!(run(&mut switch, 1.0, 1.0, 1995.0), Leg::B, "1.995 s healthy: still on B");
        assert_eq!(switch.step(1.0, 1.0, 5.0), Leg::A, "2 s healthy: back to A");
    }

    #[test]
    fn a_break_restarts_the_hold() {
        let mut switch = Switch::default();
        switch.step(100.0, 1.0, 5.0);
        run(&mut switch, 1.0, 1.0, 1500.0);
        assert_eq!(switch.step(50.0, 1.0, 5.0), Leg::B, "A failed again");
        assert_eq!(run(&mut switch, 1.0, 1.0, 1500.0), Leg::B, "the 2 s start again");
        assert_eq!(run(&mut switch, 1.0, 1.0, 500.0), Leg::A);
    }

    #[test]
    fn both_dead_then_back() {
        let mut switch = Switch::default();
        assert_eq!(switch.step(f64::INFINITY, f64::INFINITY, 5.0), Leg::Dead);
        assert_eq!(switch.step(f64::INFINITY, 1.0, 5.0), Leg::B, "the backup comes back first");
        assert_eq!(switch.step(f64::INFINITY, 30.0, 5.0), Leg::Dead, "the backup dies too");
        assert_eq!(switch.step(1.0, f64::INFINITY, 5.0), Leg::A, "from DEAD, A at once");
    }

    #[test]
    fn crossfade_takes_5_milliseconds() {
        let fade_samples = (CROSSFADE_MILLISECONDS * RATE as f64 / 1000.0) as usize;
        let mut share = 0.0;
        let mut block = vec![1.0; fade_samples + 10];
        crossfade(&mut share, Leg::B, &mut block, &vec![0.0; fade_samples + 10]);
        assert!(block[0] < 1.0 && block[0] > 0.99, "the fade starts at once");
        assert!(block[fade_samples / 2] > 0.4 && block[fade_samples / 2] < 0.6, "half way at 2.5 ms");
        assert!(block[fade_samples - 1] < 1e-6 && block[fade_samples + 9] == 0.0, "all B after 5 ms");
        assert_eq!(share, 1.0);
        let mut block = vec![1.0; 4];
        crossfade(&mut share, Leg::Dead, &mut block, &[0.5; 4]);
        assert_eq!(share, 1.0, "DEAD holds the mix");
    }
}
