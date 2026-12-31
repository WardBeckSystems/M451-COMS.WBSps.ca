/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the M7880 panel, five modules wide.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 * Acronyms: ANC (Ancillary data).
 */

import { MODULE_WIDTH, lineKnob, screen, numbers, box } from './panel-parts';
import type { Panel, PanelItem } from '../../../src/modules/insert-rack';
import { CELLS, cellKeys, cellLabel, talkInks, assignHits } from './line-cells';
import { coms, type ReceiverSlot } from '../coms';
import { names } from '../names';
import { cueScreen, receiverHit } from './receivers';
import { c304Html } from '../../../src/app/captioner-feed';
import { ancScreen } from '../anc-screen';

/**
 * The M7880: a line alone at its own address (PANEL), five modules wide, each part twice the size (user, 2026-12-06:
 * "when the intercom is in full screen mode... the buttons should be 2X in size spread across M494-1 2 3 4 5
 * modules"). Why: its width in modules and in millimetres.
 */
export const WIDE = 5, WIDE_WIDTH = MODULE_WIDTH * WIDE;
/** The width of one of the nine cells in one row, and the centre of cell i. Why: the M7880's keys. */
const WIDE_CELL_WIDTH = WIDE_WIDTH / 9, wideCellCentre = (cellIndex: number) => WIDE_CELL_WIDTH * (cellIndex + 0.5);
/** The y of the M7880's row: names, upper key, lower key, numbers. Why: the M7880's keys. */
const WIDE_HEIGHTS = { names: 73, up: 57, lower: 41, tape: 28 };
/**
 * Gives the M7880 panel of line n: the name across the top, the levels, lamps and CUE under it, then the nine cells
 * in one row. Why: a panel alone in its window.
 */
export const widePanel = (panelNumber: number): Panel => ({
  width: WIDE_WIDTH, top: 128, bottom: 4,
  items: [
    ...CELLS.flatMap((_, cellIndex): PanelItem[] => cellKeys('PNL', panelNumber, cellIndex, wideCellCentre(cellIndex), WIDE_HEIGHTS.up, WIDE_HEIGHTS.lower, 14.4)),
    { ...lineKnob('talk_db', 'TALK LEVEL', 104), at: [26, 104], diameter: 16 }, { kind: 'text', at: [26, 86.5], text: 'TALK', size: 3.6 },
    { ...lineKnob('cue_db', 'CUE LEVEL', 104), at: [66, 104], diameter: 16 }, { kind: 'text', at: [66, 86.5], text: 'CUE', size: 3.6 },
    { kind: 'led', label: 'receiving', at: [43, 118], colour: 'green', meter: 'rx', size: 7 }, { kind: 'text', at: [36.4, 117.4], text: 'RX', size: 3.6 },
    { kind: 'led', label: 'transmitting', at: [83, 118], colour: 'red', meter: 'tx', size: 7 }, { kind: 'text', at: [76.4, 117.4], text: 'TX', size: 3.6 },
    { kind: 'push', key: 'cue', label: 'CUE: PROGRAM (or its own CUE input) to this panel', at: [116, 100], diameter: 15, colour: 'black' },
  ],
});
/**
 * Gives the screens and strips of the M7880: a names screen and a yellow strip for each three cells, as on the
 * module. Why: onPanel adds them.
 */
export const widePanelExtra = (panelNumber: number) => {
  const received = coms.state.rx[`pnl${panelNumber}` as ReceiverSlot];
  const input = coms.online ? (received?.label || received?.flow || '-') : 'NO TAP';
  const name = names[`PNL${panelNumber}`]; // the M7880 panel's own name (user, 2026-12-09: "the announcer turrets and the panels and the intercoms are all different panels")
  // one line of eight letters the window's whole height (it was two small rows), as the turret's name; nothing
  // received shows PANEL n, not a lone dash (user, 2026-12-13: "ditto here big letters")
  return screen(100, 127, 200, 113, [name ?? (input === '-' ? `PANEL ${panelNumber}` : input)], `PANEL ${panelNumber}${name ? ` ${name}` : ''} receives: ${input} (click: name it)`, 8, 'yellow')
    .replace('class="coms-screen coms-yellow"', `class="coms-screen coms-yellow coms-name" data-coms-name="PNL${panelNumber}" data-coms-max="16" role="button" tabindex="0"`)
    + [0, 1, 2].map((bank) => {
      const bankCells = CELLS.slice(bank * 3, bank * 3 + 3), left = WIDE_CELL_WIDTH * 3 * bank + 1.2, right = WIDE_CELL_WIDTH * 3 * (bank + 1) - 1.2;
      return screen(left, WIDE_HEIGHTS.names + 6.2, right, WIDE_HEIGHTS.names - 7.4, [0, 1, 2].map((place) => cellLabel('PNL', panelNumber, bank * 3 + place)), '', 4, talkInks('PNL', panelNumber, [0, 1, 2].map((place) => bank * 3 + place)), 2)
        + assignHits('PNL', panelNumber, bank, left, WIDE_HEIGHTS.names + 6.2, right, WIDE_HEIGHTS.names - 7.4)
        // The tape is three lines tall (user, 2026-12-09: "masking tape should be 3 lines"): room to write who is on
        // the
        // key. The tapes stay where they were written: keyed LINE<n> (the M7880's since it was LINE n's).
        + numbers(left, WIDE_HEIGHTS.tape + 3, right, WIDE_HEIGHTS.tape - 15, bankCells.map((cell) => (cell === 'ALL' ? '' : String(cell))), `LINE${panelNumber}.${bank}`).replace('class="coms-nums"', 'class="coms-nums coms-nums3"');
    }).join('')
    + cueScreen('PNL', panelNumber, 127, 105, 200, 95)
    + receiverHit('PNL', panelNumber, 35, 124, 51, 108)
    // the C304: the remote of its captioner (user, 2026-12-16)
    + c304Html(`pnl${panelNumber}`, box(100, 91, 200, 81))
    // Its ANC receiver, below the tape, as wide as the module (user, 2026-12-16).
    + ancScreen(`pnl${panelNumber}`, box(1.2, 11.8, WIDE_WIDTH - 1.2, 4.2), 40);
};
