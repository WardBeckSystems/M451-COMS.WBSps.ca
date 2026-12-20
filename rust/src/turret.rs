// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The output of one M7886 turret: its STN n mix at the speaker and headset levels, with the speaker dim (COMS#3).
//!
//! While the turret's mic is open (MIC ON or TALKBACK) and a mic is patched to it, the speaker goes down by `dim_db`
//! (as a console's mic-on dim), to stop an acoustic loop. The headset sides do not change. The dim ramps in 10 ms, as
//! the IFB ramps.
//!
//! Why a separate file: the turret's output is one job, apart from the audio loop (engine.rs), and the tests need it
//! without the MXL flows.

use crate::{linear_gain, Turret, RATE};

/// The time of the dim ramp, in seconds. Why: 10 ms is fast enough to stop a loop and slow enough not to click.
const DIM_RAMP_S: f64 = 0.01;

/// Makes the three channels of a turret (speaker, headset L, headset R) from its STN n mix, and moves the speaker's
/// dim ramp one block. `patched` is true when a mic receiver is patched to the turret.
///
/// Why: the speaker must go down while the turret's own mic is open, so that the speaker does not feed the mic. A
/// turret with no mic patched has no mic to feed, so its speaker stays at its level (its MIC is ON by default).
#[cfg(test)]
pub(crate) fn turret_block(t: &mut Turret, line: &[f64], patched: bool) -> [Vec<f64>; 3] {
    let mut out = [Vec::new(), Vec::new(), Vec::new()];
    turret_into(t, line, patched, &mut out);
    out
}

/// Makes the three channels like `turret_block`, into `out` (kept by the engine from block to block).
///
/// Why: the engine runs every 5 ms; a new buffer each block is allocator jitter on the audio thread
/// (docs/ELASTIC-DSP.md R4, Ward-Beck-Audio-Tap#17).
pub(crate) fn turret_into(t: &mut Turret, line: &[f64], patched: bool, out: &mut [Vec<f64>; 3]) {
    let target = if patched && t.open() { linear_gain(t.dim_decibels) } else { 1.0 };
    let step = 1.0 / (DIM_RAMP_S * RATE as f64);
    let (ks, kl, kr) = (linear_gain(t.speaker_decibels), linear_gain(t.headset_left_decibels), linear_gain(t.headset_right_decibels));
    for o in out.iter_mut() {
        o.clear();
    }
    for v in line {
        t.dim_gain = if t.dim_gain > target { (t.dim_gain - step).max(target) } else { (t.dim_gain + step).min(target) };
        out[0].push(v * ks * t.dim_gain);
        out[1].push(v * kl);
        out[2].push(v * kr);
    }
}

/// Tests the speaker dim. Why: the dim must reach its depth in 10 ms, leave the headset alone and come back.
#[cfg(test)]
mod tests {
    use super::*;

    /// Gives the loudest sample of a slice. Why: the tests read the level of each channel.
    fn peak(v: &[f64]) -> f64 {
        v.iter().fold(0.0f64, |m, x| m.max(x.abs()))
    }

    #[test]
    fn mic_on_dims_the_speaker_only() {
        let mut t = Turret { microphone_on: false, ..Turret::default() };
        let line = vec![1.0; 480];
        // MIC OFF: the speaker is at its level.
        let [s, l, r] = turret_block(&mut t, &line, true);
        assert!((peak(&s) - 1.0).abs() < 1e-9 && peak(&l) == 1.0 && peak(&r) == 1.0);
        // MIC ON: within 480 samples (10 ms) the speaker is 20 dB down; the headset is the same.
        t.microphone_on = true;
        let [s, l, r] = turret_block(&mut t, &line, true);
        assert!((s[479] - linear_gain(-20.0)).abs() < 1e-9, "the speaker is 20 dB down at the end of 10 ms: {}", s[479]);
        assert!(peak(&l) == 1.0 && peak(&r) == 1.0, "the headset does not change");
        // TALKBACK alone also dims.
        t.microphone_on = false;
        t.talkback = true;
        let [s, _, _] = turret_block(&mut t, &line, true);
        assert!((peak(&s) - linear_gain(-20.0)).abs() < 1e-9);
        // MIC OFF: back to 0 dB in 10 ms.
        t.talkback = false;
        let [s, _, _] = turret_block(&mut t, &line, true);
        assert!((s[479] - 1.0).abs() < 1e-9, "the speaker comes back to 0 dB: {}", s[479]);
    }

    #[test]
    fn a_turret_with_no_mic_patched_is_not_dimmed() {
        // The default turret has MIC ON (a line with no turret talks as it always did): no mic, no loop, no dim.
        let mut t = Turret::default();
        assert!(t.open());
        let [s, _, _] = turret_block(&mut t, &[1.0; 480], false);
        assert!((peak(&s) - 1.0).abs() < 1e-9 && (s[479] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn the_dim_depth_and_the_speaker_level_add() {
        let mut t = Turret { speaker_decibels: -6.0, dim_decibels: -10.0, ..Turret::default() };
        let [s, _, _] = turret_block(&mut t, &[1.0; 960], true);
        assert!((s[959] - linear_gain(-16.0)).abs() < 1e-9);
    }
}
