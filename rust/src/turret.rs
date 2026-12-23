// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The output of one M7886 turret: its `STN n` mix at the speaker and headset levels, with the speaker dim (COMS#3).
//!
//! While the turret's microphone is open (`MIC ON` or TALKBACK) and a microphone is patched to it, the speaker goes down by `dim_db`
//! (as a console's microphone-on dim), to stop an acoustic loop. The headset sides do not change. The dim ramps in 10 milliseconds, as
//! the IFB (Interruptible Foldback) ramps.
//!
//! Why a separate file: the turret's output is one job, apart from the audio loop (engine.rs), and the tests need it
//! without the MXL (Media eXchange Layer) flows.

use crate::{linear_gain, Turret, RATE};

/// The time of the dim ramp, in seconds. Why: 10 milliseconds is fast enough to stop a loop and slow enough not to click.
const DIM_RAMP_SECONDS: f64 = 0.01;

/// Makes the three channels of a turret (speaker, headset L, headset R) from its `STN n` mix, and moves the speaker's
/// dim ramp one block. `patched` is true when a microphone receiver is patched to the turret.
///
/// Why: the speaker must go down while the turret's own microphone is open, so that the speaker does not feed the microphone. A
/// turret with no microphone patched has no microphone to feed, so its speaker stays at its level (its `MIC` is ON by default).
#[cfg(test)]
pub(crate) fn turret_block(turret: &mut Turret, line: &[f64], patched: bool) -> [Vec<f64>; 3] {
    let mut output = [Vec::new(), Vec::new(), Vec::new()];
    turret_into(turret, line, patched, &mut output);
    output
}

/// Makes the three channels like `turret_block`, into `out` (kept by the engine from block to block).
///
/// Why: the engine runs every 5 milliseconds; a new buffer each block is allocator jitter on the audio thread
/// (docs/ELASTIC-DSP.md R4, Ward-Beck-Audio-Tap#17).
pub(crate) fn turret_into(turret: &mut Turret, line: &[f64], patched: bool, output: &mut [Vec<f64>; 3]) {
    let target = if patched && turret.open() { linear_gain(turret.dim_decibels) } else { 1.0 };
    let step = 1.0 / (DIM_RAMP_SECONDS * RATE as f64);
    let (speaker_gain, left_gain, right_gain) = (linear_gain(turret.speaker_decibels), linear_gain(turret.headset_left_decibels), linear_gain(turret.headset_right_decibels));
    for channel in output.iter_mut() {
        channel.clear();
    }
    for sample in line {
        turret.dim_gain = if turret.dim_gain > target { (turret.dim_gain - step).max(target) } else { (turret.dim_gain + step).min(target) };
        output[0].push(sample * speaker_gain * turret.dim_gain);
        output[1].push(sample * left_gain);
        output[2].push(sample * right_gain);
    }
}

/// Tests the speaker dim. Why: the dim must reach its depth in 10 milliseconds, leave the headset alone and come back.
#[cfg(test)]
mod tests {
    use super::*;

    /// Gives the loudest sample of a slice. Why: the tests read the level of each channel.
    fn peak(block: &[f64]) -> f64 {
        block.iter().fold(0.0f64, |loudest, sample| loudest.max(sample.abs()))
    }

    #[test]
    fn microphone_on_dims_the_speaker_only() {
        let mut turret = Turret { microphone_on: false, ..Turret::default() };
        let line = vec![1.0; 480];
        // `MIC OFF`: the speaker is at its level.
        let [speaker, left, right] = turret_block(&mut turret, &line, true);
        assert!((peak(&speaker) - 1.0).abs() < 1e-9 && peak(&left) == 1.0 && peak(&right) == 1.0);
        // `MIC ON`: within 480 samples (10 milliseconds) the speaker is 20 decibels down; the headset is the same.
        turret.microphone_on = true;
        let [speaker, left, right] = turret_block(&mut turret, &line, true);
        assert!((speaker[479] - linear_gain(-20.0)).abs() < 1e-9, "the speaker is 20 dB down at the end of 10 ms: {}", speaker[479]);
        assert!(peak(&left) == 1.0 && peak(&right) == 1.0, "the headset does not change");
        // TALKBACK alone also dims.
        turret.microphone_on = false;
        turret.talkback = true;
        let [speaker, _, _] = turret_block(&mut turret, &line, true);
        assert!((peak(&speaker) - linear_gain(-20.0)).abs() < 1e-9);
        // `MIC OFF`: back to 0 decibels in 10 milliseconds.
        turret.talkback = false;
        let [speaker, _, _] = turret_block(&mut turret, &line, true);
        assert!((speaker[479] - 1.0).abs() < 1e-9, "the speaker comes back to 0 dB: {}", speaker[479]);
    }

    #[test]
    fn a_turret_with_no_microphone_patched_is_not_dimmed() {
        // The default turret has `MIC ON` (a line with no turret talks as it always did): no microphone, no loop, no dim.
        let mut turret = Turret::default();
        assert!(turret.open());
        let [speaker, _, _] = turret_block(&mut turret, &[1.0; 480], false);
        assert!((peak(&speaker) - 1.0).abs() < 1e-9 && (speaker[479] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn the_dim_depth_and_the_speaker_level_add() {
        let mut turret = Turret { speaker_decibels: -6.0, dim_decibels: -10.0, ..Turret::default() };
        let [speaker, _, _] = turret_block(&mut turret, &[1.0; 960], true);
        assert!((speaker[959] - linear_gain(-16.0)).abs() < 1e-9);
    }
}
