/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the key cells of a line or panel: what each is, says and lights.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 * Acronyms: NDI (Network Device Interface), IFB (Interruptible Foldback).
 */

import { LINES, coms, type ReceiverSlot, type Kind, SOURCES } from '../coms';
import type { PanelItem } from '../../../src/modules/insert-rack';
import { keyTarget } from '../keys';
import { nice, kindOf } from '../names';
import { shortName, others } from './receivers';
import { dotMatrixText, box } from './panel-parts';
import { escapeMarkup } from '../../../src/core/escape-markup';

/**
 * One page of the M7887: three cells of the nine, a red names screen over their keys, BACK and NEXT above it.
 *
 * Why: the user asked for it (user, 2026-12-13: "this is too high density.... make it only 6 buttons per module"):
 * the three rows of three became one row of three that steps through the nine (web/keys.ts keyPage). The height that
 * the two other rows had goes to bigger keys, a taller screen and a taller tape (modules fit the height: no empty
 * band). Before, the rows were 10 % larger than the M494's (user, 2026-12-08: "all 10 % larger").
 * - PAGE_COLUMNS: the three columns, as wide apart as the module lets keys of PAGE_KEY_DIAMETER.
 * - PAGE_HEIGHTS: the height of the BACK / NEXT row, the names screen (top, bottom), the upper and lower keys, the tape (top,
 *   bottom). The tape goes down to the bottom screw (user, 2026-12-09: "the bottom row can kiss the screw").
 */
export const PAGE_COLUMNS = [7.3, 20.32, 33.34], PAGE_KEY_DIAMETER = 11.4;
export const PAGE_HEIGHTS = { ring: 79.6, namesTop: 74.2, namesBottom: 62.4, up: 54, lower: 39.8, tapeTop: 32, tapeBottom: 10.5 };
/** The half width of the names screen and the tape, from the middle of the panel. Why: the edges of the keys. */
export const PAGE_HALF_WIDTH = 18.6, PAGE_CENTRE = 20.32;
/** The x of BACK and NEXT, and their size. Why: the ring keys sit over the outer columns. */
export const RING_COLUMNS = [5.4, 35.24], RING_DIAMETER = 6.6;
/** The cells, in line order, three to a page; the ninth is ALL. Why: the M494's pages. */
export const CELLS = [...LINES, 'ALL'] as const;
/**
 * The y of the levels and CUE above the rows, and of the lamps over the left edges of the knobs. Why: the M494's
 * top.
 */
export const KNOB_HEIGHT = 106, CUE_HEIGHT = 89, LAMP_HEIGHT = 115.5;
/**
 * The lines that have an NDI key: 1 … 4, one for each NDI transmitter / receiver pair (NDI.WBSps.ca has four).
 *
 * Why: the NDI LINE preset (NDI.WBSps.ca#6) patches LINE n to `NDI RX` n and out on `NDI TX` n. The face does not ask
 * the NDI rack (no imports between module repositories); the Tap refuses a line that NDI has no slot for.
 */
export const NDI_LINES = 4;
/** Tells if LINE n is on NDI now: its receiver takes `NDI RX` n. Why: the NDI key's lamp (if it glows it goes). */
export const onNdi = (lineNumber: number) => coms.state.rx[`line${lineNumber}` as ReceiverSlot]?.flow === `wbs-ndi-rx${lineNumber}`;
/**
 * Gives the two keys of cell i of a line or panel (kind k, number n): what the cell is assigned to (web/keys.ts),
 * else its default (its line; PARTY over TALK in its own cell; ALL in the ninth).
 *
 * Why: any cell can be assigned a new key or a talk-back bus (user, 2026-12-12). The upper key TALKs to the
 * assignment, the lower key LISTENs to it; a destination that is not a source (a talk bus, PARTY, an IFB, an auxiliary bus, a
 * zone) has nothing to LISTEN to, so its lower key does nothing.
 */
export const cellKeys = (kind: Kind, panelNumber: number, cellIndex: number, left: number, upper: number, lower: number, diameter: number): PanelItem[] => {
  const defaultCell = CELLS[cellIndex]!, assigned = keyTarget(`${kind}${panelNumber}`, cellIndex), word = kind === 'PNL' ? 'panel' : 'line';
  if (assigned === 'ALL' || (!assigned && defaultCell === 'ALL')) {
    return [{ kind: 'push', key: 'talk_all', label: `TALK to every ${word}`, at: [left, upper], diameter: diameter, colour: 'black' },
      { kind: 'push', key: 'listen_all', label: `LISTEN to every ${word}`, at: [left, lower], diameter: diameter, colour: 'black' }];
  }
  if (!assigned && defaultCell === panelNumber) {
    return [{ kind: 'push', key: 'party', label: `PARTY: this ${word} on the party bus`, at: [left, upper], diameter: diameter, colour: 'white' },
      { kind: 'push', key: 'talk', label: `TALK: the M451 down this ${word}`, at: [left, lower], diameter: diameter, colour: 'white' }];
  }
  const target = assigned ?? `${kind}${defaultCell}`, isSource = (SOURCES as readonly string[]).includes(target);
  return [{ kind: 'push', key: `to_${target}`, label: `TALK to ${nice(target)}`, at: [left, upper], diameter: diameter, colour: 'black' },
    { kind: 'push', key: isSource ? `from_${target}` : `nolisten_${cellIndex}`, label: isSource ? `LISTEN to ${nice(target)}` : `${nice(target)}: nothing to LISTEN to`, at: [left, lower], diameter: diameter, colour: 'black' }];
};
/** Gives what cell i of a line or panel says on its name screen (at most 9 letters, two rows of 4). Why: the screens. */
export const cellLabel = (kind: Kind, panelNumber: number, cellIndex: number): string => {
  const defaultCell = CELLS[cellIndex]!, assigned = keyTarget(`${kind}${panelNumber}`, cellIndex);
  if (!assigned) return defaultCell === panelNumber ? 'PRTY' : defaultCell === 'ALL' ? 'ALL' : shortName(kind, defaultCell);
  if (assigned === 'ALL') return 'ALL';
  const kindAndNumber = kindOf(assigned);
  return kindAndNumber ? shortName(kindAndNumber[0], kindAndNumber[1]) : dotMatrixText(nice(assigned)).trim().replace(/\s+/g, ' ').slice(0, 9);
};
/**
 * Tells if the TALK key of cell i of a line or panel is open: the upper key (TALK to its target, PARTY on the line's own
 * cell, TALK to every one on ALL). Why: its names screen goes green while one is (user, 2026-12-13: "when the user has a
 * talkback key open it should change the colour of the dots to green").
 */
const cellTalking = (kind: Kind, panelNumber: number, cellIndex: number): boolean => {
  const endpoint = `${kind}${panelNumber}`, defaultCell = CELLS[cellIndex], assigned = keyTarget(endpoint, cellIndex);
  if (defaultCell === undefined && !assigned) return false; // a key of the super panel with nothing assigned
  if (assigned === 'ALL' || (!assigned && defaultCell === 'ALL')) return others(kind, panelNumber).every((other) => coms.crosspoint(endpoint, other).on);
  if (!assigned && defaultCell === panelNumber) return coms.crosspoint(endpoint, 'PARTY').on;
  return coms.crosspoint(endpoint, assigned ?? `${kind}${defaultCell}`).on;
};
/** Gives the ink of the names screen over cells `cellIndexes`: green while one of their TALK keys is open, else red. */
export const talkInk = (kind: Kind, panelNumber: number, cellIndexes: number[]): 'red' | 'green' => (cellIndexes.some((cellIndex) => cellTalking(kind, panelNumber, cellIndex)) ? 'green' : 'red');
/** Gives the ink of each name over cells `cellIndexes`: green only over an open TALK key (user, 2026-12-13: only the selected one). */
export const talkInks = (kind: Kind, panelNumber: number, cellIndexes: number[]): ('red' | 'green')[] => cellIndexes.map((cellIndex) => (cellTalking(kind, panelNumber, cellIndex) ? 'green' : 'red'));
/** Gives what cell i is, in words (its default when not assigned). Why: the titles and the list of the pick. */
const cellWhat = (kind: Kind, panelNumber: number, cellIndex: number): string => {
  const defaultCell = CELLS[cellIndex]!, assigned = keyTarget(`${kind}${panelNumber}`, cellIndex);
  return assigned ? (assigned === 'ALL' ? 'ALL' : nice(assigned)) : defaultCell === panelNumber ? 'PARTY + TALK' : defaultCell === 'ALL' ? 'ALL' : nice(`${kind}${defaultCell}`);
};
/**
 * Gives a click area over each third of a bank's name screen. On the M7880 a click opens the list of what the cell
 * can be (assign()). On the M7887 (`paged`) a tap steps to the next three keys, and a hold or a right click opens
 * that list.
 *
 * Why: the assignment of the keys (user, 2026-12-12), and the pages of the M7887 (user, 2026-12-13: "make it only 6
 * buttons per module"; the user chose a tap on the screen to step, like BACK / NEXT).
 */
export const assignHits = (kind: Kind, panelNumber: number, bank: number, left: number, top: number, right: number, bottom: number, paged = false): string => {
  const cellWidth = (right - left) / 3;
  return [0, 1, 2].map((place) => {
    const cellIndex = bank * 3 + place;
    const how = paged ? 'tap: the next 3 keys · hold or right click: assign this key' : 'click: assign this key';
    return `<div class="coms-pick coms-assign" data-coms-assign="${kind}${panelNumber}:${cellIndex}"${paged ? ` data-coms-page="${kind}${panelNumber}"` : ''} role="button" tabindex="0" aria-haspopup="listbox" style="${box(left + cellWidth * place, top, left + cellWidth * (place + 1), bottom)}" title="${escapeMarkup(`KEY ${cellIndex + 1}: ${cellWhat(kind, panelNumber, cellIndex)} (${how})`)}"></div>`;
  }).join('');
};
