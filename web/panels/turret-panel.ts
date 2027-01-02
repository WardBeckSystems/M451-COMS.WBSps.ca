/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the M7886 announcer turret.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 * Acronyms: MXL (Media eXchange Layer).
 */

import { MODULE_WIDTH, lineKnob, knob, numbers, screenTall, box } from './panel-parts';
import type { PanelItem, PanelKnob, Panel } from '../../../src/modules/insert-rack';
import { names } from '../names';
import { performerOfMicrophone } from '../../../src/app/performer-feed';
import { timerCount } from '../../../src/app/timer-feed';
import { c304Html } from '../../../src/app/captioner-feed';
import { receiverHit } from './receivers';
import { ancScreen } from '../anc-screen';
import { WBS_LOGO_PATH } from '../../../src/views/xtm/lib/wbs-logo';

/**
 * The M7886 announcer turret (the panel in the photos of the 1994 TV broadcast intercom): four modules wide. Why:
 * its width in millimetres.
 */
export const TURRET_WIDTH = MODULE_WIDTH * 4;
/** Gives a level knob along the foot of the turret. Why: SPEAKER and HEADSET L / R. */
const TURRET_KNOB = (key: string, label: string, left: number): PanelItem => ({ ...lineKnob(key, label, 41), at: [left, 41], diameter: 14 });
/**
 * The turret's SPEAKER DIM knob (−∞ … 0 decibels): how far the speaker goes down while its own microphone is open. Why: the speaker
 * must not feed the microphone (COMS#3, as a console's microphone-on dim). It is small, beside `MIC ON`.
 */
export const TURRET_DIM = { ...knob('dim_db', 'SPEAKER DIM: the speaker goes down this much while the mic is open', 0, -60, 0, [[-20, '−20']]), at: [145, 97], diameter: 10 } as PanelKnob;
/**
 * The M7886 panel: the speaker grille top left, `MIC` over its ON key, OFF and TALKBACK under them, the three levels
 * under the grille, then the long ANC (ancillary data) message screen (anc-screen.ts), and the WBS (Ward-Beck Systems) badge below it, bottom right. Why: the turret face.
 */
export const TURRET_PANEL: Panel = {
  width: TURRET_WIDTH, top: 128, bottom: 4,
  items: [
    { kind: 'text', at: [118, 113], text: 'MIC', size: 3.4 },
    { kind: 'push', key: 'mic_on', label: 'MIC ON: the turret talks (its own STN row on the MATRIX)', at: [118, 100], diameter: 15, colour: 'white' },
    // The input of its own microphone: a click on the `RX` lamp (user, 2026-12-09: each panel has its own receive).
    { kind: 'led', label: 'receiving', at: [145, 113], colour: 'green', meter: 'rx' }, { kind: 'text', at: [140.2, 112.1], text: 'RX', size: 2.6 },
    { kind: 'text', at: [118, 88.5], text: 'ON', size: 3.4 },
    TURRET_DIM, { kind: 'text', at: [145, 88.5], text: 'DIM', size: 3 },
    { kind: 'push', key: 'mic_off', label: 'MIC OFF', at: [118, 72], diameter: 15, colour: 'black' },
    { kind: 'text', at: [118, 60.5], text: 'OFF', size: 3.4 },
    { kind: 'push', key: 'talkback', label: 'TALKBACK: hold to talk (momentary)', at: [145, 72], diameter: 15, colour: 'black' },
    { kind: 'text', at: [145, 60.5], text: 'TALKBACK', size: 3.4 },
    TURRET_KNOB('spk_db', 'SPEAKER LEVEL', 20), { kind: 'text', at: [20, 28], text: 'SPEAKER LEVEL', size: 3 },
    TURRET_KNOB('hs_l_db', 'HEADSET L', 46), { kind: 'text', at: [46, 28], text: 'L', size: 3 },
    TURRET_KNOB('hs_r_db', 'HEADSET R', 72), { kind: 'text', at: [72, 28], text: 'R', size: 3 },
    { kind: 'text', at: [59, 22], text: 'HEADSET', size: 3 },
  ],
};
/**
 * Gives the turret's line of content credentials, C2PA (Coalition for Content Provenance and Authenticity), for its own
 * microphone. A live signal carries no signature, so the line never says verified: with a source it says what the console
 * states, not signed; with none, not verified.
 */
function credentials(turretNumber: number, name: string, source: { flow?: string; label?: string } | undefined): string {
  const heard = source?.flow ? source.label || source.flow : '';
  // the performer assigned to this microphone (PERFORMERS) is who is heard; else the turret's own name
  const person = performerOfMicrophone(source?.flow ?? '')?.name || name;
  const text = heard ? `C2PA NOT SIGNED: ${person || `TURRET ${turretNumber}`} - ${heard}` : 'C2PA NOT VERIFIED';
  const title = heard ? `Content credentials: none. The console states: ${person || 'no name'}, microphone source ${heard}. Nothing is signed.` : 'Content credentials: none, and no microphone source is picked.';
  return screenTall(4, 4.6, 136, -1.2, text, title, 34, 'red');
}
/**
 * Gives the extras of the turret: the grille, its name (yellow: a label of the user), its `RX` pick and the badge.
 * Why: onPanel adds them.
 */
export const turretExtra = (turretNumber: number, source?: { flow?: string; label?: string }) => {
  const name = names[`STN${turretNumber}`] ?? ''; // the turret's own name (not the line's, nor the M7880's)
  // TIMER A and TIMER B above the speaker, which is shorter for them; a piece of masking tape to the left of each
  // (user, 2026-12-21: "the speaker needs to be shorter and the timer A and Timer B need to be above it … to the left
  // of them is two masking tape pieces")
  const timers = ['A', 'B'].map((letter, row) => numbers(9, 127 - row * 13, 40, 116 - row * 13, [`TIMER ${letter}`], `STN${turretNumber}.timer${letter}`)
    + screenTall(42, 127 - row * 13, 93, 116 - row * 13, timerCount(row), `TIMER ${letter}: its count, sent as LTC (wbs-ltc-timer-${letter.toLowerCase()})`, 9, 'red')
      .replace('class="coms-screen coms-full"', `class="coms-screen coms-full" data-coms-timer="${row}"`)).join('');
  return `<div class="coms-grille" style="${box(9, 101, 93, 70)}" aria-hidden="true"></div>${timers}`
    // the C304 under the grille: the remote of its captioner, on the terminal (user, 2026-12-16)
    + c304Html(`stn${turretNumber}`, box(9, 67.5, 93, 56.5))
    // Yellow = the label of the user: click it to name the turret (user, 2026-12-09: "if its yellow you can change the
    // name"). It is its own name (`STN n`), not the name of its line.
    + screenTall(100, 127, 160, 118, name || `TURRET ${turretNumber}`, `M7886 turret ${turretNumber}${name ? `: ${name}` : ''} (click: name it)`, 16)
      .replace('class="coms-screen coms-yellow"', `class="coms-screen coms-yellow coms-name" data-coms-name="STN${turretNumber}" data-coms-max="16" role="button" tabindex="0"`)
    + receiverHit('STN', turretNumber, 138, 117.5, 152, 105)
    // The messages of the production, below HEADSET (user, 2026-12-16: "big long dot matrix").
    + ancScreen(`stn${turretNumber}`, box(4, 18.5, TURRET_WIDTH - 4, 6), 20)
    + credentials(turretNumber, name, source)
    // A piece of masking tape four rows tall over the badge (user, 2026-12-10: "the turret needs a 4 row piece of tape
    // as well").
    + numbers(92, 54, 157, 23, [''], `STN${turretNumber}.tape`).replace('class="coms-nums"', 'class="coms-nums coms-nums4"')
    + `<div class="coms-badge" style="${box(141, 4.6, 160, -1.2)}" aria-label="Ward-Beck Systems"><svg class="coms-badge-wbs" viewBox="0 0 74 22" aria-hidden="true"><path d="${WBS_LOGO_PATH}" fill="currentColor" fill-rule="evenodd"/></svg>`
    // The MXL theme shows the MXL logo (user, 2026-12-10: "in the turrets all MXL logos").
    + `<svg class="coms-badge-mxl" viewBox="0 0 74 22" aria-hidden="true"><rect x="1.5" y="1.5" width="71" height="19" rx="2" fill="none" stroke="currentColor" stroke-width="2.4"/><text x="37" y="16.6" text-anchor="middle" font-family="Arial, sans-serif" font-size="15" font-weight="900" letter-spacing="1" fill="currentColor">MXL</text></svg></div>`; // the logo, not lettering (user, 2026-12-09: "these need logos")
};
