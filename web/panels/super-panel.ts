/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the M7888 SUPER PANEL, the talkback beside it and the message log.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 * Acronyms: NDI (Network Device Interface).
 */

import { LINES, coms, type ReceiverSlot, type Coms } from '../coms';
import { keyPage, keyTarget, keyTargets } from '../keys';
import { type PanelItem, type Panel, panelHtml } from '../../../src/modules/insert-rack';
import { CELLS, cellKeys, cellLabel, RING_DIAMETER, talkInk, LAMP_HEIGHT, CUE_HEIGHT, KNOB_HEIGHT, onNdi } from './line-cells';
import { names } from '../names';
import { screen, numbers, box, onPanel, intercomKeys, joinPanels, allLit, partlyTitles, type KeyStates } from './panel-parts';
import { escapeMarkup } from '../../../src/core/escape-markup';
import { M451_HEIGHT } from './talkback-panel';
import { lineModulePanel, topExtra } from './line-panel';
import { ancLogHtml } from '../anc-log';
import { others } from './receivers';
import type { Frame } from '../view/frame';

/**
 * The M7888 SUPER PANEL: one user's panel over a rack (user, 2026-12-13: "make this new super panel"). Eight key
 * modules, each "6 assignments. so a group name at the top. a next and back. Then 2 then 2 then 2 talk and listen and
 * masking tape", and one module with the user's TALK, CUE and PROGRAM ("a global thing for this super panel user")
 * where the MATRIX jump was ("the talk and cue and program should replace the matrix button"). The user is a line
 * (LINE 1 by default; a tap on the LINE screen of the global module steps to the next). The M7887s went to a tab of
 * their own, MODULAR PANEL ("put the M7887 as a side thing called Modular panel").
 *
 * Cell i of the user's line: key module m (0-7), group g (0-1), place j (0-5) is cell (g * 8 + m) * 6 + j: the
 * first nine are the M7887's nine (its lines and ALL, assigned the same: web/keys.ts), the others are empty until
 * assigned (a click on the cell's red screen).
 * - SUPER_COLUMNS: the centres of the two columns; SUPER_ROWS: the tops of the three rows (red screen, keys, tape).
 */
// SUPER_KEY_WIDTH × SUPER_KEY_HEIGHT: a key, always square like every key of the kit (user, 2026-12-13: "these should be square", "this
// style is always a square"); SUPER_SCREEN_HEIGHT: a key's red screen, two rows of four (user, 2026-12-13: "the dots
// need to be 2 rows of 4", "the keys need to be taller"); SUPER_TALK_DROP / SUPER_LISTEN_DROP: TALK's and LISTEN's centres below the
// screen's top; SUPER_TAPE_TOP / SUPER_TAPE_BOTTOM: the tape's top and bottom below it. SUPER_RING_HEIGHT: the group row, sticky north at the height
// of every COMS module's top screen (125.5 … 120.5; user: "the group should be sticky north").
// Larger, with less round them (user, 2026-12-16: "larger less padding", "dividers can be over top"): the two screens of
// a row are one window from edge to edge, and the line between them is drawn on it (coms.css .coms-sp).
const SUPER_KEY_HEIGHT = 7.8, SUPER_KEY_WIDTH = SUPER_KEY_HEIGHT, SUPER_SCREEN_HEIGHT = 14.2, SUPER_TALK_DROP = 18.6, SUPER_LISTEN_DROP = 26.8, SUPER_TAPE_TOP = 31, SUPER_TAPE_BOTTOM = 38;
export const SUPER_COLUMNS = [10.6, 30.04], SUPER_ROWS = [119.6, 81.3, 43], SUPER_RING_HEIGHT = 123.4, SUPER_RING_COLUMNS = [4.6, 36.04], SUPER_SCREEN_HALF_WIDTH = 9.72, SUPER_MODULES = 8, SUPER_GROUPS = 2, SUPER_PER_GROUP = 6;
/**
 * The super panels: two of them, each its own user's line (user, 2026-12-13: "I would like a second super panel created
 * so there could be two of them"). Panel 0 keeps the keys it had (xtm.coms.super, SPM…, SP.…); panel 1 its own
 * (xtm.coms.super2, SP2M…, SP2.…). The two are never on the same line.
 */
export const SUPER_PANELS = 2;
const SUPER_KEYS = ['xtm.coms.super', 'xtm.coms.super2'];
/** The prefix of super panel p's key pages and group names, and of its tapes. */
export const superPrefix = (superPanel: number) => (superPanel ? 'SP2M' : 'SPM');
const superTapePrefix = (superPanel: number) => (superPanel ? 'SP2.' : 'SP.');
/** Gives the line of super panel p's user (1-8), kept in this browser; panel 1 is never on panel 0's line. */
const superLine = (superPanel = 0): number => {
  let lineNumber = superPanel + 1;
  try { const stored = +(localStorage.getItem(SUPER_KEYS[superPanel]!) ?? superPanel + 1); if (stored >= 1 && stored <= LINES.length) lineNumber = stored; } catch { /* the default */ }
  if (superPanel && lineNumber === superLine(0)) lineNumber = lineNumber % LINES.length + 1;
  return lineNumber;
};
/** Keeps the line of super panel p's user. */
const setSuperLine = (superPanel: number, lineNumber: number) => { try { localStorage.setItem(SUPER_KEYS[superPanel]!, String(lineNumber)); } catch { /* only for this visit */ } };
/** Steps super panel p to the next line that the other panel is not on. */
export const stepSuperLine = (superPanel: number) => { let lineNumber = superLine(superPanel); do lineNumber = lineNumber % LINES.length + 1; while (lineNumber === superLine(1 - superPanel)); setSuperLine(superPanel, lineNumber); };
/** Gives the super panel that is on line n (0 or 1). */
export const superPanelOfLine = (lineNumber: number) => (lineNumber === superLine(1) ? 1 : 0);
/** Gives the group that key module m of super panel p shows (0 or 1). */
export const superGroup = (keyModule: number, superPanel = 0) => Math.min(SUPER_GROUPS - 1, keyPage(`${superPrefix(superPanel)}${keyModule + 1}`));
/** Gives the cell of key module m, group g, place j. */
const superCell = (keyModule: number, group: number, place: number) => (group * SUPER_MODULES + keyModule) * SUPER_PER_GROUP + place;
/**
 * Gives the TALK and LISTEN keys of cell i of line n, TALK over LISTEN, each as wide as the column (user, 2026-12-13:
 * "stack the talk and listen, use the horizontal space up as best as we can, no border around the keys"); `screenTop` is the
 * row's screen top. An empty cell has keys that do nothing.
 */
const superKeys = (lineNumber: number, cellIndex: number, centre: number, screenTop: number): PanelItem[] => {
  const upper = screenTop - SUPER_TALK_DROP, lower = screenTop - SUPER_LISTEN_DROP;
  const wide = (item: PanelItem): PanelItem => ({ ...item, diameter: SUPER_KEY_HEIGHT, width: SUPER_KEY_WIDTH } as PanelItem);
  if (cellIndex < CELLS.length || keyTarget(`LINE${lineNumber}`, cellIndex)) return cellKeys('LINE', lineNumber, cellIndex, centre, upper, lower, SUPER_KEY_HEIGHT).map(wide);
  return [{ kind: 'push', key: `none_${cellIndex}`, label: `KEY ${cellIndex + 1}: not assigned`, at: [centre, upper], diameter: SUPER_KEY_HEIGHT, width: SUPER_KEY_WIDTH, colour: 'black' },
    { kind: 'push', key: `none_${cellIndex}`, label: `KEY ${cellIndex + 1}: not assigned`, at: [centre, lower], diameter: SUPER_KEY_HEIGHT, width: SUPER_KEY_WIDTH, colour: 'black' }];
};
/** Gives what cell i of line n says on its red screen. */
const superLabel = (lineNumber: number, cellIndex: number) => (cellIndex < CELLS.length || keyTarget(`LINE${lineNumber}`, cellIndex) ? cellLabel('LINE', lineNumber, cellIndex) : '-');
/** Gives the panel of key module m of the super panel (line n). */
const keyExpansionKeys = (lineNumber: number, keyModule: number, superPanel = 0): Panel => {
  const group = superGroup(keyModule, superPanel);
  return {
    width: 40.64, top: 128, bottom: 4,
    items: [
      ...[0, 1, 2, 3, 4, 5].flatMap((place) => superKeys(lineNumber, superCell(keyModule, group, place), SUPER_COLUMNS[place % 2]!, SUPER_ROWS[Math.floor(place / 2)]!)),
      { kind: 'push', key: 'page_back', label: 'BACK: the other group of keys', at: [SUPER_RING_COLUMNS[0]!, SUPER_RING_HEIGHT], diameter: RING_DIAMETER, colour: 'black' },
      { kind: 'push', key: 'page_next', label: 'NEXT: the other group of keys', at: [SUPER_RING_COLUMNS[1]!, SUPER_RING_HEIGHT], diameter: RING_DIAMETER, colour: 'black' },
    ],
  };
};
/** Gives the lamps of a key module's BACK and NEXT: lit when its other group has a key that is in. */
const superLamps = (lineNumber: number, keyModule: number, keyStates: KeyStates, superPanel = 0) => {
  const group = 1 - superGroup(keyModule, superPanel);
  const live = [0, 1, 2, 3, 4, 5].some((place) => superKeys(lineNumber, superCell(keyModule, group, place), 0, 0).some((item) => item.kind === 'push' && keyStates[item.key] === true));
  return { page_back: live, page_next: live };
};
/** Gives the group screen, the cells' red screens and the tapes of key module m. */
const keyExpansionKeysExtra = (lineNumber: number, keyModule: number, superPanel = 0) => {
  const group = superGroup(keyModule, superPanel), groupId = `${superPrefix(superPanel)}${keyModule + 1}.${group}`, groupName = names[groupId] ?? `GROUP ${group * SUPER_MODULES + keyModule + 1}`;
  // green while a TALK key of the group is open; each key's own screen green while its TALK key is
  return screen(8.5, SUPER_RING_HEIGHT + 2.9, 32.14, SUPER_RING_HEIGHT - 2.9, [groupName.slice(0, 8)], `${groupName} (click: name this group)`, 8, talkInk('LINE', lineNumber, [0, 1, 2, 3, 4, 5].map((place) => superCell(keyModule, group, place))))
    .replace('class="coms-screen"', `class="coms-screen coms-name" data-coms-name="${groupId}" data-coms-max="8" role="button" tabindex="0"`).replace('class="coms-screen ', 'class="coms-screen coms-sp1 ')
    + [0, 1, 2, 3, 4, 5].map((place) => {
      const cellIndex = superCell(keyModule, group, place), centre = SUPER_COLUMNS[place % 2]!, screenTop = SUPER_ROWS[Math.floor(place / 2)]!;
      return screen(centre - SUPER_SCREEN_HALF_WIDTH, screenTop, centre + SUPER_SCREEN_HALF_WIDTH, screenTop - SUPER_SCREEN_HEIGHT, [superLabel(lineNumber, cellIndex).slice(0, 8)], '', 4, talkInk('LINE', lineNumber, [cellIndex]), superLabel(lineNumber, cellIndex).length > 4 ? 2 : 1)
        .replace('class="coms-screen"', `class="coms-screen coms-pick coms-assign coms-sp${place % 2 ? ' coms-sp-r' : ''}" data-coms-assign="LINE${lineNumber}:${cellIndex}" role="button" tabindex="0" aria-haspopup="listbox"`)
        .replace(/title="[^"]*"/, () => `title="${escapeMarkup(`KEY ${cellIndex + 1}: ${superLabel(lineNumber, cellIndex)} (click: assign this key)`)}"`)
        + numbers(centre - 9.2, screenTop - SUPER_TAPE_TOP, centre + 9.2, screenTop - SUPER_TAPE_BOTTOM, [''], `${superTapePrefix(superPanel)}${cellIndex}`);
    }).join('');
};
/** The user's line in the M451: line n's TALK and CUE levels, CUE and its PROGRAM, NDI, `RX` and `TX`. Its keys stay M7888.<n>'s. */
const talkbackLine = (lineNumber: number): Panel => {
  // the M494's own parts, each moved by its height in the M451
  const shift = (height: number) => (height > LAMP_HEIGHT - 1 ? M451_HEIGHT.lamp - LAMP_HEIGHT : height < CUE_HEIGHT + 1 ? M451_HEIGHT.cue - CUE_HEIGHT : M451_HEIGHT.knob - KNOB_HEIGHT);
  return { width: 40.64, top: 128, bottom: 4, items: lineModulePanel(lineNumber).items.filter((item) => 'at' in item && item.at[1] >= 84).map((item) => ({ ...item, at: [(item as { at: [number, number] }).at[0], (item as { at: [number, number] }).at[1] + shift((item as { at: [number, number] }).at[1])] }) as PanelItem) };
};
/** Gives the screens of the user's line in the M451: the line's name and CUE, the LINE step screen. */
const talkbackLineExtra = (lineNumber: number, superPanel = 0) => topExtra(lineNumber)
  + screen(2.5, M451_HEIGHT.line, 38.1, M451_HEIGHT.line - 4.6, [`LINE ${lineNumber}`], `Super panel ${superPanel + 1} is LINE ${lineNumber}'s (click: the next line)`, 8)
    .replace('class="coms-screen"', `class="coms-screen coms-pick" data-coms-super="${superPanel}" role="button" tabindex="0"`);
/** The M5040R of the intercom: the log of every message over the way to the MATRIX. Why: the place that the M451 freed. */
const ANC_LOG_PANEL: Panel = { width: 40.64, top: 128, bottom: 4, items: [] };
const ancLogExtra = () => ancLogHtml(box(1.2, 126.5, 39.44, 15))
  + `<button type="button" class="wbs-key coms-jump-key coms-jump-mini" data-coms-jump="${SUPER_PANELS + 1}" title="To the Talk Crosspoints">MATRIX →</button>`;
/** Gives one super panel's modules: its talkback, eight key modules and the log. Why: two users have one each. */
export function superRack(frame: Frame, state: Coms, talkSide: string, superPanel: number): string[] {
  const superLineNumber = superLine(superPanel), superEndpoint = `LINE${superLineNumber}`;
  const counts: Record<string, [number, number]> = {};
  const superKeyStates: KeyStates = {
    talk: coms.crosspoint('TALK', superEndpoint).on, cue: coms.crosspoint('PROGRAM', superEndpoint).on, party: coms.crosspoint(superEndpoint, 'PARTY').on, ndi: onNdi(superLineNumber),
    talk_db: coms.crosspoint('TALK', superEndpoint).db, cue_db: coms.crosspoint('PROGRAM', superEndpoint).db,
    ...Object.fromEntries(LINES.filter((other) => other !== superLineNumber).flatMap((other) => [[`to_LINE${other}`, coms.crosspoint(superEndpoint, `LINE${other}`).on], [`from_LINE${other}`, coms.crosspoint(`LINE${other}`, superEndpoint).on]])),
    talk_all: allLit(others('LINE', superLineNumber).map((other) => coms.crosspoint(superEndpoint, other).on), counts, 'talk_all'),
    listen_all: allLit(others('LINE', superLineNumber).map((other) => coms.crosspoint(other, superEndpoint).on), counts, 'listen_all'),
    ...Object.fromEntries(keyTargets(superEndpoint).filter((target) => target !== 'ALL').flatMap((target) => [[`to_${target}`, coms.crosspoint(superEndpoint, target).on], [`from_${target}`, coms.crosspoint(target, superEndpoint).on]])),
  };
  const keys = [...Array(SUPER_MODULES).keys()].map((keyModule) => frame.slot('', `M7888.${superLineNumber}.${keyModule + 1}`, 'M7888', `Super${superPanel ? ' 2 ·' : ''} ${keyModule + 1}`,
    onPanel(intercomKeys(partlyTitles(panelHtml({ id: `M7888.${superLineNumber}.${keyModule + 1}` }, keyExpansionKeys(superLineNumber, keyModule, superPanel), { ...superKeyStates, ...superLamps(superLineNumber, keyModule, superKeyStates, superPanel) }), counts),
      (key) => key.startsWith('from_') || key === 'talk' || key === 'listen_all'), keyExpansionKeysExtra(superLineNumber, keyModule, superPanel))));
  // the M451 at the left of its keys, with the user's line on its face (user, 2026-12-16), and the log at the right
  const talkbackStrip = frame.slot(frame.pick(`line${superLineNumber}` as ReceiverSlot, `LINE ${superLineNumber} RX`) + `<div class="ir-tx" title="transmits ${escapeMarkup(state.flows[superEndpoint] ?? '')}">${escapeMarkup(state.flows[superEndpoint] ?? '')}</div>` + frame.pick('op', 'OPERATOR MIC') + frame.pick('prod', 'PRODUCER MIC'),
    superPanel ? `M451.${superPanel + 1}` : 'M451', 'M451', `Talkback · Line ${superLineNumber}`,
    joinPanels(talkSide, onPanel(intercomKeys(panelHtml({ id: `M7888.${superLineNumber}` }, talkbackLine(superLineNumber), superKeyStates)), talkbackLineExtra(superLineNumber, superPanel)), `M7888.${superLineNumber}`));
  const log = frame.slot('', superPanel ? `ADR40.${superPanel + 1}` : 'ADR40', 'M5040R', 'Intercom ANC Receiver', onPanel(panelHtml({ id: 'ADR40' }, ANC_LOG_PANEL, {}), ancLogExtra()));
  return [talkbackStrip, ...keys, log];
}
