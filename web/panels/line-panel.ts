/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the M7887 line module (M494.<n>).
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 * Acronyms: NDI (Network Device Interface).
 */

import type { Panel, PanelItem } from '../../../src/modules/insert-rack';
import { cellKeys, PAGE_COLUMNS, PAGE_HEIGHTS, PAGE_KEY_DIAMETER, RING_COLUMNS, RING_DIAMETER, KNOB_HEIGHT, CUE_HEIGHT, LAMP_HEIGHT, NDI_LINES, CELLS, PAGE_CENTRE, PAGE_HALF_WIDTH, cellLabel, talkInks, assignHits } from './line-cells';
import { keyPage, PER_PAGE, hiddenLive } from '../keys';
import { lineKnob, screen, numbers } from './panel-parts';
import { coms, type ReceiverSlot } from '../coms';
import { names } from '../names';
import { M451_HEIGHT } from './talkback-panel';
import { cueScreen, receiverHit } from './receivers';

/**
 * Gives the panel of a coms line (the M494), a key panel.
 *
 * Its input is on a small screen at the top. Under it are TALK and CUE LEVEL, CUE (PROGRAM down the line), and the
 * `RX` and `TX` lamps over the left edges of the knobs with their names to the right (user, 2026-12-04: "cue and levels
 * and indicators above"; 2026-12-10: "the bul should be to the left edge of the pot"). Then one page of three cells
 * of the nine (user, 2026-12-13: "this is too high density.... make it only 6 buttons per module"; before, 2026-12-04:
 * "3 rows of 3"): one cell for each coms line, the ninth ALL (each other line at once). BACK and NEXT over the page
 * step round the three pages (web/keys.ts). Each cell is a split pair: the upper key (its lamp in it) TALKs to that
 * line (this line → it); the lower key LISTENs (it → this line). Its own column has the white pair: PARTY (this line
 * on the party bus) over TALK (the M451 down this line).
 *
 * Why: each M494 is the face of one line.
 */
export const lineModulePanel = (lineNumber: number): Panel => ({
  width: 40.64, top: 128, bottom: 4,
  items: [
    ...[0, 1, 2].flatMap((place): PanelItem[] => cellKeys('LINE', lineNumber, keyPage(`LINE${lineNumber}`) * PER_PAGE + place, PAGE_COLUMNS[place]!, PAGE_HEIGHTS.up, PAGE_HEIGHTS.lower, PAGE_KEY_DIAMETER)),
    // BACK and NEXT: the setting ring (src/views/xtm/lib/dot-step.ts) on the keys of the intercom. A lamp lit in one
    // of them: a key is in on the page that it goes to (lineFace, hiddenLive).
    { kind: 'push', key: 'page_back', label: 'BACK: the 3 keys before', at: [RING_COLUMNS[0]!, PAGE_HEIGHTS.ring], diameter: RING_DIAMETER, colour: 'black' },
    { kind: 'text', at: [RING_COLUMNS[0]! + 8.4, PAGE_HEIGHTS.ring - 0.7], text: 'BACK', size: 2.1 },
    { kind: 'push', key: 'page_next', label: 'NEXT: the next 3 keys', at: [RING_COLUMNS[1]!, PAGE_HEIGHTS.ring], diameter: RING_DIAMETER, colour: 'black' },
    { kind: 'text', at: [RING_COLUMNS[1]! - 8.4, PAGE_HEIGHTS.ring - 0.7], text: 'NEXT', size: 2.1 },
    { ...lineKnob('talk_db', 'TALK LEVEL', KNOB_HEIGHT), at: [10.6, KNOB_HEIGHT], diameter: 8 }, { kind: 'text', at: [10.6, KNOB_HEIGHT - 9.5], text: 'TALK', size: 2.1 },
    { ...lineKnob('cue_db', 'CUE LEVEL', KNOB_HEIGHT), at: [30, KNOB_HEIGHT], diameter: 8 }, { kind: 'text', at: [30, KNOB_HEIGHT - 9.5], text: 'CUE', size: 2.1 },
    { kind: 'push', key: 'cue', label: 'CUE: PROGRAM down this line', at: [8, CUE_HEIGHT], diameter: 7.5, colour: 'black' },
    // Each lamp is at the left edge of its pot, and its name is to the right (user, 2026-12-10: "the `rx` light should be
    // on the left and the `tx` and `rx` to the right of the bul", "the bul should be to the left edge of the pot").
    { kind: 'led', label: 'receiving', at: [8.9, LAMP_HEIGHT], colour: 'green', meter: 'rx' }, { kind: 'text', at: [13.4, LAMP_HEIGHT - 0.6], text: 'RX', size: 1.8 },
    { kind: 'led', label: 'transmitting', at: [28.3, LAMP_HEIGHT], colour: 'red', meter: 'tx' }, { kind: 'text', at: [32.8, LAMP_HEIGHT - 0.6], text: 'TX', size: 1.8 },
    // NDI: this line out on `NDI TX` n and back on `NDI RX` n, one push (NDI.WBSps.ca#6); lines 1 … 4 only
    ...(lineNumber <= NDI_LINES ? [{ kind: 'push', key: 'ndi', label: `NDI: this line out on NDI TX ${lineNumber} and back on NDI RX ${lineNumber}`, at: [20.32, KNOB_HEIGHT - 8.6], diameter: 4.8, colour: 'black' } as PanelItem,
      { kind: 'text', at: [20.32, KNOB_HEIGHT - 4.6], text: 'NDI', size: 1.8 } as PanelItem] : []),
  ],
});
/**
 * Gives the lamps of BACK and NEXT on line n: lit when the page that the key goes to has a key that is in (`keyStates`:
 * the face's own key states).
 *
 * Why: a key that is in on a page not shown must not be lost (user, 2026-12-13: "make it only 6 buttons per
 * module"; if it glows it goes). Of the ways to show it (the screen glowing, a lamp per page, the ring keys), the
 * lamp in BACK / NEXT is the clearest: with three pages the two not shown are exactly the one BACK goes to and the
 * one NEXT goes to, so the lit key says which way the live key is, and one push shows it. It is the lamp of the
 * intercom key, the same as on a key that is in.
 */
export const pageLamps = (lineNumber: number, keyStates: Record<string, number | boolean>) => {
  const live = CELLS.map((_, cellIndex) => cellKeys('LINE', lineNumber, cellIndex, 0, 0, 0, 0).some((item) => item.kind === 'push' && keyStates[item.key] === true));
  const hidden = hiddenLive(keyPage(`LINE${lineNumber}`), live);
  return { page_back: hidden.back, page_next: hidden.next };
};
/** Gives the top of a line's face: its yellow name screen, the CUE screen and the `RX` pick. Why: the M451 (its user's line). */
export const topExtra = (lineNumber: number) => {
  const received = coms.state.rx[`line${lineNumber}` as ReceiverSlot];
  const input = coms.online ? (received?.label || received?.flow || '-') : 'NO TAP';
  const name = names[`LINE${lineNumber}`];
  // LINE n when nothing is received, not a lone dash (user, 2026-12-13: "ditto here big letters")
  return screen(2.5, M451_HEIGHT.name, 38.1, M451_HEIGHT.name - 5.4, [(name ?? (input === '-' ? `LINE ${lineNumber}` : input)).slice(0, 10)], `LINE ${lineNumber}${name ? ` ${name}` : ''} receives: ${input} (click: name it)`, 10, 'yellow')
    .replace('class="coms-screen coms-yellow"', `class="coms-screen coms-yellow coms-name" data-coms-name="LINE${lineNumber}" role="button" tabindex="0"`)
    + cueScreen('LINE', lineNumber, 14, M451_HEIGHT.cue + 2.6, 37.6, M451_HEIGHT.cue - 2.6)
    + receiverHit('LINE', lineNumber, 6.4, M451_HEIGHT.lamp + 3, 15.4, M451_HEIGHT.lamp - 3);
};
/** Gives the screens and strips of the M494. Why: onPanel adds them. */
export const lineModuleExtra = (lineNumber: number) => {
  const received = coms.state.rx[`line${lineNumber}` as ReceiverSlot];
  const input = coms.online ? (received?.label || received?.flow || '-') : 'NO TAP';
  const name = names[`LINE${lineNumber}`];
  // LINE n when nothing is received, not a lone dash (user, 2026-12-13: "ditto here big letters")
  return screen(2.5, 125.5, 38.1, 120.5, [(name ?? (input === '-' ? `LINE ${lineNumber}` : input)).slice(0, 10)], `LINE ${lineNumber}${name ? ` ${name}` : ''} receives: ${input} (click: name it)`, 10, 'yellow')
    .replace('class="coms-screen coms-yellow"', `class="coms-screen coms-yellow coms-name" data-coms-name="LINE${lineNumber}" role="button" tabindex="0"`)
    // the page shown: its names screen (a tap steps to the next page), and its tape (the labels follow the page: the
    // tape of cell i is kept as LINE<n>.<page>.<j>, as when the pages were rows)
    + ((page) => screen(PAGE_CENTRE - PAGE_HALF_WIDTH, PAGE_HEIGHTS.namesTop, PAGE_CENTRE + PAGE_HALF_WIDTH, PAGE_HEIGHTS.namesBottom, [0, 1, 2].map((place) => cellLabel('LINE', lineNumber, page * 3 + place)), '', 4, talkInks('LINE', lineNumber, [0, 1, 2].map((place) => page * 3 + place)), 2)
      + assignHits('LINE', lineNumber, page, PAGE_CENTRE - PAGE_HALF_WIDTH, PAGE_HEIGHTS.namesTop, PAGE_CENTRE + PAGE_HALF_WIDTH, PAGE_HEIGHTS.namesBottom, true)
      + numbers(PAGE_CENTRE - PAGE_HALF_WIDTH, PAGE_HEIGHTS.tapeTop, PAGE_CENTRE + PAGE_HALF_WIDTH, PAGE_HEIGHTS.tapeBottom, CELLS.slice(page * 3, page * 3 + 3).map((cell) => (cell === 'ALL' ? '' : String(cell))), `LINE${lineNumber}.${page}`)
        .replace('class="coms-nums"', 'class="coms-nums coms-nums3"'))(keyPage(`LINE${lineNumber}`))
    + cueScreen('LINE', lineNumber, 14, CUE_HEIGHT + 2.6, 37.6, CUE_HEIGHT - 2.6)
    + receiverHit('LINE', lineNumber, 6.4, 120, 15.4, 109);
};
