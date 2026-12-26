/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the receivers and CUE inputs of a panel and the names beside them.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 */

import { type Kind, type ReceiverSlot, coms, LINES } from '../coms';
import { screen, box, dotMatrixText } from './panel-parts';
import { escapeMarkup } from '../../../src/core/escape-markup';
import { names } from '../names';

/** Gives the receiver of a panel (LINE n: `line<n>`; `PNL n`: `pnl<n>`; `STN n`: `stn<n>`). Why: the `RX` picks. */
const receiverSlot = (kind: Kind, panelNumber: number) => `${kind.toLowerCase()}${panelNumber}` as ReceiverSlot;
/** Gives the CUE input of a panel (LINE n: cue<n>; `PNL n`: pnlcue<n>; the turrets have no CUE). Why: the CUE picks. */
const cueSlot = (kind: Kind, panelNumber: number) => (kind === 'PNL' ? `pnlcue${panelNumber}` : `cue${panelNumber}`) as ReceiverSlot;
/** The word for each kind on the title of a list. Why: the `RX` lists. */
export const KIND_WORD: Record<Kind, string> = { LINE: 'LINE', PNL: 'PANEL', STN: 'TURRET' };
/**
 * Gives what the CUE of a line or panel sends: its own input, else PROGRAM (user, 2026-12-06: "the CUE is the input
 * for this user's panel"). Why: the CUE screen.
 */
const cueName = (kind: Kind, panelNumber: number) => {
  const cue = coms.state.rx[cueSlot(kind, panelNumber)];
  return cue?.flow ? (cue.label || cue.flow) : 'PROGRAM';
};
/**
 * Gives the CUE screen: what CUE sends. A click opens the list of inputs (a drop-down at the CUE, in place of the
 * RECEIVERS drawer). Why: each line and panel picks its CUE.
 */
export const cueScreen = (kind: Kind, panelNumber: number, left: number, top: number, right: number, bottom: number, width = 8) =>
  screen(left, top, right, bottom, [cueName(kind, panelNumber).slice(0, width)], `CUE sends ${cueName(kind, panelNumber)} (click: choose its input)`, width)
    .replace('class="coms-screen"', `class="coms-screen coms-pick" data-coms-pick="${cueSlot(kind, panelNumber)}" role="button" tabindex="0"`);
/**
 * Gives the click area over the `RX` lamp and its name: a click opens the list of what this panel receives (user,
 * 2026-12-06: "this needs an input … it could be the sound card … or anything as a `tx` input"). Each panel has its
 * own (LINE n, `PNL n`, `STN n`). Why: the `RX` pick.
 */
export const receiverHit = (kind: Kind, panelNumber: number, left: number, top: number, right: number, bottom: number) => {
  const received = coms.state.rx[receiverSlot(kind, panelNumber)];
  return `<div class="coms-pick coms-rx-hit" data-coms-pick="${receiverSlot(kind, panelNumber)}" role="button" tabindex="0" style="${box(left, top, right, bottom)}" title="${escapeMarkup(`RX: ${KIND_WORD[kind]} ${panelNumber} receives ${received?.flow ? (received.label || received.flow) : 'nothing'} (click: choose its input)`)}"></div>`;
};
/**
 * Gives each panel of its kind but this one, as crosspoint names. Why: the keys of a panel reach the others of its
 * kind.
 */
export const others = (kind: Kind, panelNumber: number) => LINES.filter((otherNumber) => otherNumber !== panelNumber).map((otherNumber) => `${kind}${otherNumber}`);
/**
 * Gives the name of a panel on a key: its name, else what it receives (short), else its number. Why: the name
 * screens of the banks.
 */
export const shortName = (kind: Kind, panelNumber: number) => {
  const label = names[`${kind}${panelNumber}`] ?? coms.state.rx[receiverSlot(kind, panelNumber)]?.label ?? '';
  // At most 8 letters: two rows of 4 on the key (screen rows 2).
  const text = dotMatrixText(label).trim().replace(/\s+/g, ' ');
  return text ? text.slice(0, 9) : `${kind[0]}${panelNumber}`;
};
