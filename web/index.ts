/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The COMS rack: the INTERCOM tab of the XTM (Ward-Beck XTM console).
 *
 * The user asked for it (user, 2026-12-04: "a whole rack called COMS … the M451, the talkback, the headphone
 * interrupt, the bus slating, the coms line, the transmit, the receiver, the party bus … like talk busses … an
 * operator `mic` … a push button that routes to all of them … these crosspoints and send levels should be adjustable …
 * 32ME, that ilk screen"). It started with four talk buses and four coms lines (2026-12-04: "make it 8 coms lines").
 * The COMS rack has the M451, eight M494s and the MATRIX. The IFBs show in the Monitoring rack (user, 2026-12-04:
 * "these belong in the monitoring section"): the same view with `part: 'ifb'`, which the host mounts there.
 *
 * The modules:
 * - M451 TALKBACK (1977): the OPERATOR and PRODUCER microphones, each heard while its TALK key is in; THRESHOLD (the 5:1
 *   compressor), LEVEL; SLATE (the 25 hertz slating oscillator); the routing keys TB 1 … 4, PARTY, ALL.
 * - M7887 LINE ×8 (its ids stay M494.<n>): a coms line: what comes back (its receiver), TALK (the M451 down the line), CUE (PROGRAM down the
 *   line), PARTY (on the party bus, which it hears minus its own voice), the TALK and CUE send levels.
 * - M7880 `PNL` ×8: the wide line panel (PANELS tabs; POP OUT at …/M494.<n>), with the keys of the M494 on its own `PNL`
 *   n.
 * - IFB (Interruptible Foldback, in the Monitoring rack): the headphone interrupt: a program receiver, the inputs that interrupt it, and how
 *   far it goes DOWN.
 * - M7886 ×8: the ANNOUNCER TURRET, `STN n` (user, 2026-12-06: "These are Announcer Turrets", "new number"; "this
 *   should be a turret as well, I would like a rack of these in the intercoms", "4 modules wide that can pop out"):
 *   the speaker grille, `MIC ON` / `OFF` (its microphone, receiver `stn<n>`, latched), TALKBACK (open while held), SPEAKER LEVEL
 *   and HEADSET L / R (what it hears: its own `STN n` mix, on `wbs-coms-stn<n>`). It has its own tab. POP OUT under its
 *   bottom screw puts it alone in a window at ward-beck.ca/M7886.<n>.
 * - CHAIN ×8: the processing of the microphone beside each turret (user, 2026-12-10: "Right beside each announcer turret I
 *   would like an `EQ` and Compressor and GATE. So turret then channel of processing for the microphone", "each turret
 *   needs this rack setup so now 8 racks"): M467.<40+n> gate → M462B.<40+n> equaliser → M466.<40+n> compressor, with its
 *   M466M meter beside it (the gate first: user, 2026-12-10). These are the insert racks' own faces and DSP (Digital Signal Processing)
 *   (src/modules/insert-rack.ts, in this bay: InsertHost). The Tap wires them (COMS rust wire_chains) and hears the
 *   microphone of `STN n` through them. The IN key of each module is its bypass. Turret n starts a rack of its own: 4 + 4
 *   modules.
 * - M755 ×8: the TALLY beside each turret (user, 2026-12-10: "the module beside the turret should be the TALLY
 *   module … a BIG LIGHT that turns on when the `mic` turns on … a FLICK button square one that flicks the tally
 *   light"; 2026-12-12: "`MIC` on is RED... `mic` off is green"): the archive's M755 1-Lamp Driver Module (1971), one
 *   big lamp, and FLICK (it blinks the lamp while held, three blinks at least). Its lamps are IS-07 tallies
 *   (NMOS-IS-07 tally.ts). It lights red also while an NDI (Network Device Interface) transmitter sends the turret's voice and the far end
 *   puts it on program (stn.program, NDI.WBSps.ca#4).
 * - C303 CAPTIONING ×24 (Captioner.WBSps.ca; user, 2026-12-16: "I would like each announcer to go through a closed
 *   caption module", "each whisper module should be independent"): the last module of each turret's bucket, after the
 *   M466M, and a bucket each for the panels and the lines. Its C304 remote is a strip on the M7886 and the M7880
 *   ("the C304 is a remote for this and should be on the terminal").
 * - MATRIX ×2: the 32ME's kind of screen, five modules wide each, a whole rack together: each source × destination.
 *   The rows go over the two (TALK · PROGRAM · LINES · PANELS, then TURRETS · ROUTER); the columns are in groups
 *   (TALK BUSES · LINES · PANELS · TURRETS · PARTY · IFB · `AUX` · ZONE). A crosspoint is lit when on, with its send
 *   level in it (click: on / off; wheel or drag: level; double-click: 0 decibels). PROGRAM's receiver is under it.
 *
 * Each panel is its own endpoint (user, 2026-12-09: "the intercom matrix should be much larger", "the announcer
 * turrets and the panels and the intercoms are all different panels", "8 announce turrets, then 8 panels then 8
 * module panels"). LINE n (M7887), `PNL n` (M7880) and `STN n` (M7886) each have their own receiver (`line<n>` / `pnl<n>` /
 * `stn<n>`, picked at its `RX` lamp), their own row and column on the MATRIX, and their own transmit. The keys of a
 * panel work its own crosspoints: the M494's to the other LINEs, the M7880's to the other PNLs. The lines and panels
 * each have their own CUE input.
 *
 * The Tap does the audio (COMS.WBSps.ca/rust → /api/coms). The talk buses, the line transmits, the party bus and the
 * IFBs are MXL (Media eXchange Layer) flows (wbs-coms-tb1 …) for the router and each receiver. Without the Tap, the modules show in colour
 * with nothing lit, and the receivers say 'no TAP'.
 *
 * Files: index.ts (the faces and the view), coms.ts (the client of /api/coms), names.ts (the names), test-points.ts
 * (the TEST VU (Volume Unit) points), mc3.ts and mc3-socket.ts (MICROCOM III), coms.css.
 */

import { patchRack, markDrawn } from '../../src/modules/rack-patch';
import { InsertRack, installKnobDefs, panelHtml, toT, fromT, receiverScrew, receiverSlotOpen, receiverScrewClick, moveVane, vuSize, type Panel, type PanelKnob, type PanelItem } from '../../src/modules/insert-rack';
import { racks } from '../../src/audio/engine/racks';
import { flowOptions } from '../../src/modules/flow-options';
import { WBS_LOGO_PATH } from '../../src/views/xtm/lib/wbs-logo';
import { shownFrames, putVar, isShown, onShown } from '../../src/modules/visible-loop';
import { registerApiHover, type ApiTarget } from '../../src/app/api-hover';
import { renderDotMatrix, DOT_MATRIX_TALL, DOT_MATRIX_RADIUS } from '../../src/views/xtm/lib/dot-matrix';
import { DOT_MATRIX_GREEN, DOT_MATRIX_YELLOW } from '../../src/views/xtm/lib/dot-name';
import { FONT_5X7 } from '../../src/views/xtm/lib/font-5x7';
import { coms, SOURCES, DESTINATIONS, LINES, IFBS, KINDS, type Kind, type ReceiverSlot } from './coms';
import { openDotMenu, dotMenuOpenFrom, closeDotMenu, type DotChoice } from '../../src/views/xtm/lib/dot-select';
import { openDotKeyboard, type DotKeyboard } from '../../src/views/xtm/lib/dot-keyboard';
import { editTape, maskingTape, tapeBusy, tapeStore, type TapeStore } from '../../src/modules/masking-tape';
import { mountMc3, setMasterControlVenue, venuePickerHtml } from './mc3';
import { timerCount, watchTimers } from '../../src/app/timer-feed';
import { captioner, c303Html, c304Html, paintCaptions, pressCaptions, captionsApiOf } from '../../src/app/captioner-feed';
import { PANEL, popOutPanel, panelOut, onPanels, panelUrl } from '../../src/app/lower-unit-switcher';
import { M462B, M466, makeCompressorMeterFace, M467, inRowHeight } from '../../src/modules/insert-faces';
import type { InsertFace } from '../../src/modules/insert-rack';
import { knobDragT, wheelT } from '../../src/modules/knob-drag';
import { BUSES, decibelsText, DESTINATION_GROUPS, GROUP_START, kindOf, names, nice, ROUTER_NAME, routerNo, setName, SOURCE_GROUPS, whatIs, zonesNow } from './names';
import { hiddenLive, keyPage, keyTarget, keyTargets, pageStep, PER_PAGE, setKeyPage, setKeyTarget } from './keys';
import { ancPanels, ancScreen, openAnc } from './anc-screen';
import { ancLog, ancLogHtml } from './anc-log';
import { onState } from '../../src/state/statebase';
import { setTest, testChoices, testDbfs, testName, testOn } from './test-points';
import { escapeMarkup } from '../../src/core/escape-markup';

/* The keys (user, 2026-12-04: "in the coms I would like buttons like this … like swooped pyramids … one per talk
 * down … so each M494 has 8 like each module … and has a little screen that displays the input … same as xtm but
 * red"): the square keys of the intercom key panel, black (the module's own pair white), with faces like swooped
 * pyramids and the lamp IN the key (lit while it is down). Their names are in a red dot-matrix strip (the XTM's 5x7
 * display, red), and the column numbers are on a yellow strip under them. */

/** The size of a COMS face in millimetres: 40.64 wide, from 128 to 4 high. Why: `box` places each screen on the panel. */
const MODULE_WIDTH = 40.64, TOP = 128, SPAN = 124;
/**
 * The width of the panel that the screens go on: one module, or the five of a panel alone (WIDE), or the turret's
 * four. Why: render() sets it before it draws each face.
 */
let faceWidth = MODULE_WIDTH;
/** Gives the CSS (Cascading Style Sheets) of a box over the panel from panel millimetres. Why: the screens and strips sit on the panel art. */
const box = (left: number, top: number, right: number, bottom: number) =>
  `left:${((left / faceWidth) * 100).toFixed(2)}%;top:${(((TOP - top) / SPAN) * 100).toFixed(2)}%;width:${(((right - left) / faceWidth) * 100).toFixed(2)}%;height:${(((top - bottom) / SPAN) * 100).toFixed(2)}%`;
/** Gives text that the 5x7 font has (upper case; a blank for the rest). Why: the dot-matrix screens. */
const dotMatrixText = (text: string) => [...text.toUpperCase().replace(/[—–]/g, '-')].map((character) => (FONT_5X7[character] ? character : ' ')).join('');
/**
 * Gives the dots of one line of a screen, spread so that the line fills the screen from side to side.
 *
 * Why: a screen's text sticks to both sides of its window, east and west (user, 2026-12-12: "always sticky east
 * west"). The window is often wider than the text at its own spacing, so each character gets a wider place; the dots
 * keep their size. `viewBoxWidth` is the width of the view box that has the shape of the window.
 */
function spreadLine(line: string, viewBoxWidth: number, top: number, on: string | ((characterIndex: number) => [string, string]), off = ''): string {
  const pitch = Math.max(6.2, (viewBoxWidth - 2) / Math.max(1, line.length));
  const firstLeft = (viewBoxWidth - pitch * line.length) / 2 + 1.6;
  const ink = typeof on === 'function' ? on : () => [on, off] as [string, string];
  return [...line].map((character, characterIndex) => { const [lit, unlit] = ink(characterIndex); return renderDotMatrix(character, firstLeft + characterIndex * pitch, top, 1, lit, unlit, DOT_MATRIX_TALL, DOT_MATRIX_RADIUS); }).join('');
}
/** The ink of a COMS screen. */
type Ink = 'red' | 'yellow' | 'green';
/** Gives the lit and unlit colours of an ink. */
const inkDots = (ink: Ink): [string, string] => ink === 'yellow' ? [DOT_MATRIX_YELLOW, '#2a2304'] : ink === 'green' ? [DOT_MATRIX_GREEN, '#0f1a12'] : ['#ff3b2f', '#1b1a1a'];
/** Gives the width of a view box with the shape of a window of `left…right` by `top…bottom` and the height `viewBoxHeight`. Why: spreadLine fills that width. */
const windowViewBoxWidth = (left: number, top: number, right: number, bottom: number, viewBoxHeight: number, least: number): number =>
  Math.max(least, viewBoxHeight * Math.abs(right - left) / Math.max(0.1, Math.abs(bottom - top)));
/**
 * Gives a dot-matrix window: `cells` names side by side (one per column), or one line of text. Red, or yellow for a
 * label of the user (user, 2026-12-05: "IF IT's YELLOW dot matrix it is a user label"). `ink` is one ink for the
 * whole window or one for each cell: only the name of an open key goes green (user, 2026-12-13, "P4 PRTY P6" all green
 * with PRTY alone lit: if it glows it goes). Why: each name and value on the COMS faces.
 */
export function screen(left: number, top: number, right: number, bottom: number, cells: string[], title = '', width = 0, ink: Ink | Ink[] = 'red', rows: 1 | 2 = 1): string {
  // Each cell is `width` characters wide (the windows of a kind keep one size of letter).
  // one line of dots across the whole window: each cell centred in its `chars`, a space between cells, so the unlit
  // dots show in the blank space too (user, 2026-12-09: "the off dot matrix should display the blank space")
  const chars = rows === 2 ? Math.max(width, 1) : Math.max(width, 1, ...cells.map((cell) => cell.length));
  const fit = (text: string) => { const leftPadding = Math.floor((chars - text.length) / 2); return ' '.repeat(leftPadding) + text + ' '.repeat(chars - text.length - leftPadding); };
  // two rows a key (user, 2026-12-09: "all intercoms have double rowed alphas allowing for 8 chars"): a name broken at
  // its space when both halves fit, else after `chars` letters
  const two = (cell: string): [string, string] => {
    const text = dotMatrixText(cell).trim().replace(/\s+/g, ' ');
    if (text.length <= chars) return [text, ''];
    // at a space or a hyphen (WARD-BECK → WARD / BECK), the break itself not shown
    const breakAt = text.search(/[ -]/);
    if (breakAt > 0 && breakAt <= chars) return [text.slice(0, breakAt), text.slice(breakAt + 1).replace(/[ -]/g, '').slice(0, chars)];
    const joined = text.replace(/[ -]/g, '');
    return [joined.slice(0, chars), joined.slice(chars, chars * 2)];
  };
  const parts = (cells.length ? cells : ['']).map((cell) => (rows === 2 ? two(cell) : [dotMatrixText(cell).slice(0, chars), '']));
  const lines = Array.from({ length: rows }, (_, row) => parts.map((part) => fit(part[row])).join(' '));
  // a bit taller, the dots smaller and spaced, the unlit ones neutral (user, 2026-12-12: "cheat them a bit taller and
  // spaced out so we see the dots", "remove the red `bg` from the red dots")
  const viewBoxHeight = 10.5 * rows, viewBoxWidth = windowViewBoxWidth(left, top, right, bottom, viewBoxHeight, lines[0].length * 6.2 + 2);
  // green: a TALK key under it is open (user, 2026-12-13: "when the user has a talkback key open it should change the
  // colour of the dots to green")
  // the ink of the cell under character i (a cell is `chars` letters and a space)
  const inkAt = (characterIndex: number): [string, string] => inkDots(Array.isArray(ink) ? ink[Math.min(ink.length - 1, Math.floor(characterIndex / (chars + 1)))] ?? 'red' : ink);
  const dots = lines.map((line, row) => spreadLine(line, viewBoxWidth, 1 + row * 10.5, inkAt)).join('');
  return `<div class="coms-screen${ink === 'yellow' ? ' coms-yellow' : ''}" style="${box(left, top, right, bottom)}" title="${escapeMarkup(title || cells.join(' · '))}"><svg viewBox="0 0 ${viewBoxWidth} ${viewBoxHeight}" preserveAspectRatio="xMidYMid meet" aria-hidden="true">${dots}</svg></div>`;
}
/**
 * Gives a yellow (or red) window of one line, up to `per` characters, its letters two rows tall: the turret's name
 * (user, 2026-12-13: "this should be one line 16 chars 2 tall"). Why: a name of sixteen read as one line, not spread
 * over two.
 */
function screenTall(left: number, top: number, right: number, bottom: number, text: string, title: string, per = 16, ink: 'red' | 'yellow' = 'yellow'): string {
  // Letters at full height always: the view box is as wide as the text, the svg as tall as the window, and a name
  // longer than the window scrolls instead of shrinking (user, 2026-12-13: "TURRET 8" squeezed; "never scale it down")
  const shown = dotMatrixText(text).trim().slice(0, per) || ' ';
  const viewBoxHeight = 19.5, pitch = 12.4, viewBoxWidth = shown.length * pitch + 1.6; // dots 2 apart both ways: letters not squeezed
  const on = ink === 'yellow' ? DOT_MATRIX_YELLOW : '#ff3b2f', off = ink === 'yellow' ? '#2a2304' : '#1b1a1a';
  const dots = [...shown].map((character, characterIndex) => renderDotMatrix(character, 2 + characterIndex * pitch, 1, 2, on, off, DOT_MATRIX_TALL, DOT_MATRIX_RADIUS)).join('');
  return `<div class="coms-screen coms-full${ink === 'yellow' ? ' coms-yellow' : ''}" style="${box(left, top, right, bottom)}" title="${escapeMarkup(title)}"><svg viewBox="0 0 ${viewBoxWidth.toFixed(1)} ${viewBoxHeight}" aria-hidden="true">${dots}</svg></div>`;
}
/**
 * The labels and tape of the strips, by strip cell, kept in this browser (src/modules/masking-tape.ts). Why: the
 * user asked for it (user, 2026-12-06: "red orange yellow and the colours"; 2026-12-07: "randomly torn piece of
 * MASKING TAPE", "COLOURS", "TEXT", "a pencil").
 */
const tapes = tapeStore('xtm.coms');
/**
 * Gives a strip under a bank of keys: a piece of masking tape for each column, with its number or the label written
 * on it (a click: write, colour or draw on it). Why: the user names the keys.
 */
const numbers = (left: number, top: number, right: number, bottom: number, labels: string[], id = '', colour?: string) =>
  `<div class="coms-nums" style="${box(left, top, right, bottom)}">${labels.map((label, column) =>
    maskingTape(id ? tapes : null, id ? `${id}.${column}` : '', label, { cls: 'coms-tape', seed: `${id || box(left, top, right, bottom)}.${column}`, colour: colour })).join('')}</div>`;
/** Puts the extras (screens, strips) on a panel. Why: panelHtml draws only the panel. */
const onPanel = (html: string, extra: string) => html.replace(/<\/div>$/, `${extra}</div>`);
/**
 * Makes the panel's push buttons intercom keys: square, with the facets and the lamp in the key (not in a lower
 * key). Why: the intercom key look.
 */
const intercomKeys = (html: string, lower: (key: string) => boolean = () => false) =>
  html.replace(/<button type="button" class="ir-p ir-push ir-push-(\w+)([^"]*)" ([^>]*)><\/button>/g, (_wholeMatch, colour: string, stateClasses: string, rest: string) => {
    const key = /data-ir-key="([^"]+)"/.exec(rest)?.[1] ?? '';
    const isLowerKey = lower(key);
    // BACK / NEXT of a page (lineModulePanel) are momentary: lit, the lamp glows but the key does not stay down
    if (key.startsWith('page_')) { if (stateClasses.includes('active')) stateClasses = stateClasses.replace(' active', ' coms-key-lit'); rest = rest.replace(/ aria-pressed="\w+"/, ''); }
    return `<button type="button" class="ir-p ir-push ir-push-${colour}${stateClasses} coms-key coms-key-${colour === 'white' ? 'white' : 'black'}${isLowerKey ? ' coms-key-lo' : ''}" ${rest}>${isLowerKey ? '' : '<i class="coms-led"></i>'}</button>`;
  });

/** Gives a key with its name in a red window beside it and the lamp in the key. Why: the M451's rows. */
const keyRow = (key: string, label: string, height: number, colour: 'red' | 'white' | 'black', value?: number): PanelItem[] => [
  { kind: 'push', key, label, at: [8, height], d: 7.5, colour: colour === 'white' ? 'white' : 'black', value },
];
/** Gives the red name window of a key row. Why: the M451's rows. */
const rowScreen = (label: string, height: number) => screen(14, height + 2.6, 37.6, height - 2.6, [label], '', 8);
/** Gives a level knob of a COMS face. Why: all COMS knobs have one look. */
const knob = (key: string, label: string, verticalPosition: number, minimum: number, maximum: number, scale: [number, string][], unit = 'dB'): PanelKnob => ({
  kind: 'knob', key, label, at: [20.3, verticalPosition], d: 10, min: minimum, max: maximum, step: 0.5, unit, scale, fmt: (value) => `${decibelsText(value)} dB`,
});

/**
 * The heights of the M451. From the top: the user's own line (its name, `RX` / `TX`, TALK and CUE levels, NDI, CUE and its
 * program, the LINE screen), the two microphones, THRESHOLD beside LEVEL, SLATE, and the routing keys.
 *
 * Why: the user asked for it (user, 2026-12-16: the super panel's TALK / CUE module "should be a part of the M451 … the
 * M451 should then become all together with the 7888"). One module has the whole talk side of the panel.
 */
const M451_HEIGHT = { name: 126.2, lamp: 117.6, knob: 108.6, cue: 93.6, line: 88.6, operator: 79, producer: 70.6, dynamics: 59, slate: 42.6, firstBuses: 34.8, secondBuses: 27, party: 19.2, all: 11.4 };
/** The M451's THRESHOLD knob (the compressor). Why: M451_PANEL. */
const THRESHOLD = { ...knob('threshold_db', 'THRESHOLD', 0, -40, 0, [[-40, '−40'], [-20, '−20'], [0, '0']]), at: [10.6, M451_HEIGHT.dynamics], d: 8 } as PanelKnob;
/** The M451's LEVEL knob. Why: M451_PANEL. */
const LEVEL = { ...knob('level_db', 'LEVEL', 0, -20, 10, [[-20, '−20'], [0, '0'], [10, '+10']]), at: [30, M451_HEIGHT.dynamics], d: 8 } as PanelKnob;
/** The routing keys of the M451. Why: each is a crosspoint of the talk; ALL is each bus at once. */
const M451_ROUTES = ['TB1', 'TB2', 'TB3', 'TB4', 'PARTY', 'ALL'] as const;
/** Where each routing key of the M451 is: TB 1-4 two to a row, PARTY and ALL a row each. Why: M451_PANEL and its screens. */
const M451_AT: Record<(typeof M451_ROUTES)[number], [number, number]> = {
  TB1: [6, M451_HEIGHT.firstBuses], TB2: [24.5, M451_HEIGHT.firstBuses], TB3: [6, M451_HEIGHT.secondBuses], TB4: [24.5, M451_HEIGHT.secondBuses], PARTY: [8, M451_HEIGHT.party], ALL: [8, M451_HEIGHT.all],
};
/** The M451 TALKBACK panel, without the user's line (talkbackLine). Why: the first module of the bucket. */
const M451_PANEL: Panel = {
  w: 40.64, top: 128, bottom: 4,
  items: [
    ...keyRow('op_talk', 'OPERATOR', M451_HEIGHT.operator, 'white'),
    ...keyRow('prod_talk', 'PRODUCER', M451_HEIGHT.producer, 'white'),
    THRESHOLD, { kind: 'text', at: [10.6, M451_HEIGHT.dynamics - 9.5], s: 'THRESHOLD', size: 2.1 },
    { kind: 'led', label: 'compressing', at: [20.3, M451_HEIGHT.dynamics - 5.5], colour: 'amber', meter: 'gr' },
    LEVEL, { kind: 'text', at: [30, M451_HEIGHT.dynamics - 9.5], s: 'LEVEL', size: 2.1 },
    ...keyRow('slate', 'SLATE', M451_HEIGHT.slate, 'black'),
    // The routing keys, one for each talk bus: each is a crosspoint of the talk. ALL (white): each bus at once.
    // Two to a row, each key with its name to its right; PARTY and ALL each a row of their own (user, 2026-12-13: "the
    // all key should be in its own row. one rows of 2 buttons not 3 wide", "wider dot matrix text").
    ...M451_ROUTES.map((route): PanelItem => ({ kind: 'push', key: `to_${route}`, label: `TALK to ${route}`, at: M451_AT[route], d: 6.8, colour: route === 'ALL' ? 'white' : 'black' })),
  ],
};
/** The screens of the M451. Why: the names of its rows. */
const M451_EXTRA = rowScreen('OPERATOR', M451_HEIGHT.operator) + rowScreen('PRODUCER', M451_HEIGHT.producer) + rowScreen('SLATE', M451_HEIGHT.slate)
  + (['TB1', 'TB2', 'TB3', 'TB4'] as const).map((bus) => { const [left, height] = M451_AT[bus]; return screen(left + 4.2, height + 2.4, left + 13.6, height - 2.4, [bus], '', 3); }).join('')
  + rowScreen('PARTY', M451_AT.PARTY[1]) + rowScreen('ALL', M451_AT.ALL[1]);

/** Gives a send-level knob of a line (−∞ … +10 decibels). Why: the TALK and CUE levels, and the turret's levels. */
const lineKnob = (key: string, label: string, verticalPosition: number) => knob(key, label, verticalPosition, -60, 10, [[-60, '−∞'], [-20, '−20'], [0, '0'], [10, '+10']]);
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
const PAGE_COLUMNS = [7.3, 20.32, 33.34], PAGE_KEY_DIAMETER = 11.4;
const PAGE_HEIGHTS = { ring: 79.6, namesTop: 74.2, namesBottom: 62.4, up: 54, lower: 39.8, tapeTop: 32, tapeBottom: 10.5 };
/** The half width of the names screen and the tape, from the middle of the panel. Why: the edges of the keys. */
const PAGE_HALF_WIDTH = 18.6, PAGE_CENTRE = 20.32;
/** The x of BACK and NEXT, and their size. Why: the ring keys sit over the outer columns. */
const RING_COLUMNS = [5.4, 35.24], RING_DIAMETER = 6.6;
/** The cells, in line order, three to a page; the ninth is ALL. Why: the M494's pages. */
const CELLS = [...LINES, 'ALL'] as const;
/**
 * The y of the levels and CUE above the rows, and of the lamps over the left edges of the knobs. Why: the M494's
 * top.
 */
const KNOB_HEIGHT = 106, CUE_HEIGHT = 89, LAMP_HEIGHT = 115.5;
/**
 * The lines that have an NDI key: 1 … 4, one for each NDI transmitter / receiver pair (NDI.WBSps.ca has four).
 *
 * Why: the NDI LINE preset (NDI.WBSps.ca#6) patches LINE n to `NDI RX` n and out on `NDI TX` n. The face does not ask
 * the NDI rack (no imports between module repositories); the Tap refuses a line that NDI has no slot for.
 */
const NDI_LINES = 4;
/** Tells if LINE n is on NDI now: its receiver takes `NDI RX` n. Why: the NDI key's lamp (if it glows it goes). */
const onNdi = (lineNumber: number) => coms.state.rx[`line${lineNumber}` as ReceiverSlot]?.flow === `wbs-ndi-rx${lineNumber}`;
/**
 * Gives the two keys of cell i of a line or panel (kind k, number n): what the cell is assigned to (web/keys.ts),
 * else its default (its line; PARTY over TALK in its own cell; ALL in the ninth).
 *
 * Why: any cell can be assigned a new key or a talk-back bus (user, 2026-12-12). The upper key TALKs to the
 * assignment, the lower key LISTENs to it; a destination that is not a source (a talk bus, PARTY, an IFB, an auxiliary bus, a
 * zone) has nothing to LISTEN to, so its lower key does nothing.
 */
const cellKeys = (kind: Kind, panelNumber: number, cellIndex: number, left: number, upper: number, lower: number, diameter: number): PanelItem[] => {
  const defaultCell = CELLS[cellIndex]!, assigned = keyTarget(`${kind}${panelNumber}`, cellIndex), word = kind === 'PNL' ? 'panel' : 'line';
  if (assigned === 'ALL' || (!assigned && defaultCell === 'ALL')) {
    return [{ kind: 'push', key: 'talk_all', label: `TALK to every ${word}`, at: [left, upper], d: diameter, colour: 'black' },
      { kind: 'push', key: 'listen_all', label: `LISTEN to every ${word}`, at: [left, lower], d: diameter, colour: 'black' }];
  }
  if (!assigned && defaultCell === panelNumber) {
    return [{ kind: 'push', key: 'party', label: `PARTY: this ${word} on the party bus`, at: [left, upper], d: diameter, colour: 'white' },
      { kind: 'push', key: 'talk', label: `TALK: the M451 down this ${word}`, at: [left, lower], d: diameter, colour: 'white' }];
  }
  const target = assigned ?? `${kind}${defaultCell}`, isSource = (SOURCES as readonly string[]).includes(target);
  return [{ kind: 'push', key: `to_${target}`, label: `TALK to ${nice(target)}`, at: [left, upper], d: diameter, colour: 'black' },
    { kind: 'push', key: isSource ? `from_${target}` : `nolisten_${cellIndex}`, label: isSource ? `LISTEN to ${nice(target)}` : `${nice(target)}: nothing to LISTEN to`, at: [left, lower], d: diameter, colour: 'black' }];
};
/** Gives what cell i of a line or panel says on its name screen (at most 9 letters, two rows of 4). Why: the screens. */
const cellLabel = (kind: Kind, panelNumber: number, cellIndex: number): string => {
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
const talkInk = (kind: Kind, panelNumber: number, cellIndexes: number[]): 'red' | 'green' => (cellIndexes.some((cellIndex) => cellTalking(kind, panelNumber, cellIndex)) ? 'green' : 'red');
/** Gives the ink of each name over cells `cellIndexes`: green only over an open TALK key (user, 2026-12-13: only the selected one). */
const talkInks = (kind: Kind, panelNumber: number, cellIndexes: number[]): ('red' | 'green')[] => cellIndexes.map((cellIndex) => (cellTalking(kind, panelNumber, cellIndex) ? 'green' : 'red'));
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
const assignHits = (kind: Kind, panelNumber: number, bank: number, left: number, top: number, right: number, bottom: number, paged = false): string => {
  const cellWidth = (right - left) / 3;
  return [0, 1, 2].map((place) => {
    const cellIndex = bank * 3 + place;
    const how = paged ? 'tap: the next 3 keys · hold or right click: assign this key' : 'click: assign this key';
    return `<div class="coms-pick coms-assign" data-coms-assign="${kind}${panelNumber}:${cellIndex}"${paged ? ` data-coms-page="${kind}${panelNumber}"` : ''} role="button" tabindex="0" aria-haspopup="listbox" style="${box(left + cellWidth * place, top, left + cellWidth * (place + 1), bottom)}" title="${escapeMarkup(`KEY ${cellIndex + 1}: ${cellWhat(kind, panelNumber, cellIndex)} (${how})`)}"></div>`;
  }).join('');
};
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
const lineModulePanel = (lineNumber: number): Panel => ({
  w: 40.64, top: 128, bottom: 4,
  items: [
    ...[0, 1, 2].flatMap((place): PanelItem[] => cellKeys('LINE', lineNumber, keyPage(`LINE${lineNumber}`) * PER_PAGE + place, PAGE_COLUMNS[place]!, PAGE_HEIGHTS.up, PAGE_HEIGHTS.lower, PAGE_KEY_DIAMETER)),
    // BACK and NEXT: the setting ring (src/views/xtm/lib/dot-step.ts) on the keys of the intercom. A lamp lit in one
    // of them: a key is in on the page that it goes to (lineFace, hiddenLive).
    { kind: 'push', key: 'page_back', label: 'BACK: the 3 keys before', at: [RING_COLUMNS[0]!, PAGE_HEIGHTS.ring], d: RING_DIAMETER, colour: 'black' },
    { kind: 'text', at: [RING_COLUMNS[0]! + 8.4, PAGE_HEIGHTS.ring - 0.7], s: 'BACK', size: 2.1 },
    { kind: 'push', key: 'page_next', label: 'NEXT: the next 3 keys', at: [RING_COLUMNS[1]!, PAGE_HEIGHTS.ring], d: RING_DIAMETER, colour: 'black' },
    { kind: 'text', at: [RING_COLUMNS[1]! - 8.4, PAGE_HEIGHTS.ring - 0.7], s: 'NEXT', size: 2.1 },
    { ...lineKnob('talk_db', 'TALK LEVEL', KNOB_HEIGHT), at: [10.6, KNOB_HEIGHT], d: 8 }, { kind: 'text', at: [10.6, KNOB_HEIGHT - 9.5], s: 'TALK', size: 2.1 },
    { ...lineKnob('cue_db', 'CUE LEVEL', KNOB_HEIGHT), at: [30, KNOB_HEIGHT], d: 8 }, { kind: 'text', at: [30, KNOB_HEIGHT - 9.5], s: 'CUE', size: 2.1 },
    { kind: 'push', key: 'cue', label: 'CUE: PROGRAM down this line', at: [8, CUE_HEIGHT], d: 7.5, colour: 'black' },
    // Each lamp is at the left edge of its pot, and its name is to the right (user, 2026-12-10: "the `rx` light should be
    // on the left and the `tx` and `rx` to the right of the bul", "the bul should be to the left edge of the pot").
    { kind: 'led', label: 'receiving', at: [8.9, LAMP_HEIGHT], colour: 'green', meter: 'rx' }, { kind: 'text', at: [13.4, LAMP_HEIGHT - 0.6], s: 'RX', size: 1.8 },
    { kind: 'led', label: 'transmitting', at: [28.3, LAMP_HEIGHT], colour: 'red', meter: 'tx' }, { kind: 'text', at: [32.8, LAMP_HEIGHT - 0.6], s: 'TX', size: 1.8 },
    // NDI: this line out on `NDI TX` n and back on `NDI RX` n, one push (NDI.WBSps.ca#6); lines 1 … 4 only
    ...(lineNumber <= NDI_LINES ? [{ kind: 'push', key: 'ndi', label: `NDI: this line out on NDI TX ${lineNumber} and back on NDI RX ${lineNumber}`, at: [20.32, KNOB_HEIGHT - 8.6], d: 4.8, colour: 'black' } as PanelItem,
      { kind: 'text', at: [20.32, KNOB_HEIGHT - 4.6], s: 'NDI', size: 1.8 } as PanelItem] : []),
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
const pageLamps = (lineNumber: number, keyStates: Record<string, number | boolean>) => {
  const live = CELLS.map((_, cellIndex) => cellKeys('LINE', lineNumber, cellIndex, 0, 0, 0, 0).some((item) => item.kind === 'push' && keyStates[item.key] === true));
  const hidden = hiddenLive(keyPage(`LINE${lineNumber}`), live);
  return { page_back: hidden.back, page_next: hidden.next };
};

/**
 * The M7880: a line alone at its own address (PANEL), five modules wide, each part twice the size (user, 2026-12-06:
 * "when the intercom is in full screen mode... the buttons should be 2X in size spread across M494-1 2 3 4 5
 * modules"). Why: its width in modules and in millimetres.
 */
const WIDE = 5, WIDE_WIDTH = MODULE_WIDTH * WIDE;
/** The width of one of the nine cells in one row, and the centre of cell i. Why: the M7880's keys. */
const WIDE_CELL_WIDTH = WIDE_WIDTH / 9, wideCellCentre = (cellIndex: number) => WIDE_CELL_WIDTH * (cellIndex + 0.5);
/** The y of the M7880's row: names, upper key, lower key, numbers. Why: the M7880's keys. */
const WIDE_HEIGHTS = { names: 73, up: 57, lower: 41, tape: 28 };
/**
 * Gives the M7880 panel of line n: the name across the top, the levels, lamps and CUE under it, then the nine cells
 * in one row. Why: a panel alone in its window.
 */
const widePanel = (panelNumber: number): Panel => ({
  w: WIDE_WIDTH, top: 128, bottom: 4,
  items: [
    ...CELLS.flatMap((_, cellIndex): PanelItem[] => cellKeys('PNL', panelNumber, cellIndex, wideCellCentre(cellIndex), WIDE_HEIGHTS.up, WIDE_HEIGHTS.lower, 14.4)),
    { ...lineKnob('talk_db', 'TALK LEVEL', 104), at: [26, 104], d: 16 }, { kind: 'text', at: [26, 86.5], s: 'TALK', size: 3.6 },
    { ...lineKnob('cue_db', 'CUE LEVEL', 104), at: [66, 104], d: 16 }, { kind: 'text', at: [66, 86.5], s: 'CUE', size: 3.6 },
    { kind: 'led', label: 'receiving', at: [43, 118], colour: 'green', meter: 'rx', size: 7 }, { kind: 'text', at: [36.4, 117.4], s: 'RX', size: 3.6 },
    { kind: 'led', label: 'transmitting', at: [83, 118], colour: 'red', meter: 'tx', size: 7 }, { kind: 'text', at: [76.4, 117.4], s: 'TX', size: 3.6 },
    { kind: 'push', key: 'cue', label: 'CUE: PROGRAM (or its own CUE input) to this panel', at: [116, 100], d: 15, colour: 'black' },
  ],
});
/**
 * Gives the screens and strips of the M7880: a names screen and a yellow strip for each three cells, as on the
 * module. Why: onPanel adds them.
 */
const widePanelExtra = (panelNumber: number) => {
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
/**
 * The M7886 announcer turret (the panel in the photos of the 1994 TV broadcast intercom): four modules wide. Why:
 * its width in millimetres.
 */
const TURRET_WIDTH = MODULE_WIDTH * 4;
/** Gives a level knob along the foot of the turret. Why: SPEAKER and HEADSET L / R. */
const TURRET_KNOB = (key: string, label: string, left: number): PanelItem => ({ ...lineKnob(key, label, 41), at: [left, 41], d: 14 });
/**
 * The turret's SPEAKER DIM knob (−∞ … 0 decibels): how far the speaker goes down while its own microphone is open. Why: the speaker
 * must not feed the microphone (COMS#3, as a console's microphone-on dim). It is small, beside `MIC ON`.
 */
const TURRET_DIM = { ...knob('dim_db', 'SPEAKER DIM: the speaker goes down this much while the mic is open', 0, -60, 0, [[-20, '−20']]), at: [145, 97], d: 10 } as PanelKnob;
/**
 * The M7886 panel: the speaker grille top left, `MIC` over its ON key, OFF and TALKBACK under them, the three levels
 * under the grille, then the long ANC (ancillary data) message screen (anc-screen.ts), and the WBS (Ward-Beck Systems) badge below it, bottom right. Why: the turret face.
 */
const TURRET_PANEL: Panel = {
  w: TURRET_WIDTH, top: 128, bottom: 4,
  items: [
    { kind: 'text', at: [118, 113], s: 'MIC', size: 3.4 },
    { kind: 'push', key: 'mic_on', label: 'MIC ON: the turret talks (its own STN row on the MATRIX)', at: [118, 100], d: 15, colour: 'white' },
    // The input of its own microphone: a click on the `RX` lamp (user, 2026-12-09: each panel has its own receive).
    { kind: 'led', label: 'receiving', at: [145, 113], colour: 'green', meter: 'rx' }, { kind: 'text', at: [140.2, 112.1], s: 'RX', size: 2.6 },
    { kind: 'text', at: [118, 88.5], s: 'ON', size: 3.4 },
    TURRET_DIM, { kind: 'text', at: [145, 88.5], s: 'DIM', size: 3 },
    { kind: 'push', key: 'mic_off', label: 'MIC OFF', at: [118, 72], d: 15, colour: 'black' },
    { kind: 'text', at: [118, 60.5], s: 'OFF', size: 3.4 },
    { kind: 'push', key: 'talkback', label: 'TALKBACK: hold to talk (momentary)', at: [145, 72], d: 15, colour: 'black' },
    { kind: 'text', at: [145, 60.5], s: 'TALKBACK', size: 3.4 },
    TURRET_KNOB('spk_db', 'SPEAKER LEVEL', 20), { kind: 'text', at: [20, 28], s: 'SPEAKER LEVEL', size: 3 },
    TURRET_KNOB('hs_l_db', 'HEADSET L', 46), { kind: 'text', at: [46, 28], s: 'L', size: 3 },
    TURRET_KNOB('hs_r_db', 'HEADSET R', 72), { kind: 'text', at: [72, 28], s: 'R', size: 3 },
    { kind: 'text', at: [59, 22], s: 'HEADSET', size: 3 },
  ],
};
/**
 * The M755 TALLY beside turret n: one big lamp (green: microphone off; RED: microphone on, on air; yellow: TALKBACK held) and
 * FLICK. Why: the user asked for a tally beside each turret.
 */
const TALLY_PANEL: Panel = {
  w: MODULE_WIDTH, top: 128, bottom: 4,
  items: [
    { kind: 'push', key: 'flick', label: 'FLICK: blink the tally light (while held)', at: [MODULE_WIDTH / 2, 40], d: 15, colour: 'black' },
    { kind: 'text', at: [MODULE_WIDTH / 2, 28.5], s: 'FLICK', size: 3.4 },
  ],
};
/**
 * Gives the big lamp of the tally: microphone on lights it red (user, 2026-12-12: "`MIC` on is RED... `mic` off is green"),
 * TALKBACK yellow over it; unlit it shows green. Why: onPanel adds it.
 */
const tallyExtra = (turretNumber: number) =>
  // its masking tape, fed by the turret (~ = inherited; user, 2026-12-12: "~Turret feeds this")
  numbers(3.2, 24, 37.4, 9.5, [fed(turretNumber, 1)], `M755.${turretNumber}`, fedColour(turretNumber, 1))
  + `<div class="coms-tally" data-ir-lamp="mic" style="${box(4.3, 118, 36.3, 54)}" title="${escapeMarkup(`TALLY: announcer ${turretNumber}'s mic (red on or on program over NDI, yellow talkback, green off)`)}"><i class="coms-tally-tb" data-ir-lamp="tb"></i></div>`;
/** The shortest flick without a Tap, in milliseconds: three blinks. Why: a short press still shows. With a Tap, the Tap keeps it. */
const FLICK_SHORTEST_MILLISECONDS = 900;
/**
 * Blinks the tally here while the FLICK key is held, three blinks at least. Why: FLICK without a Tap. With one, the
 * key goes to the Tap and paint() blinks the lamp on each console and in each window (user, 2026-12-16: "the flick is
 * local only").
 */
function flick(lamp: HTMLElement | null, held?: Promise<void>): void {
  if (!lamp) return;
  lamp.classList.add('coms-flick');
  const startTime = performance.now();
  void (held ?? Promise.resolve()).then(() => setTimeout(() => lamp.classList.remove('coms-flick'), Math.max(0, FLICK_SHORTEST_MILLISECONDS - (performance.now() - startTime))));
}

/**
 * Gives the extras of the turret: the grille, its name (yellow: a label of the user), its `RX` pick and the badge.
 * Why: onPanel adds them.
 */
const turretExtra = (turretNumber: number) => {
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
    // A piece of masking tape four rows tall over the badge (user, 2026-12-10: "the turret needs a 4 row piece of tape
    // as well").
    + numbers(92, 54, 157, 23, [''], `STN${turretNumber}.tape`).replace('class="coms-nums"', 'class="coms-nums coms-nums4"')
    + `<div class="coms-badge" style="${box(141, 4.6, 160, -1.2)}" aria-label="Ward-Beck Systems"><svg class="coms-badge-wbs" viewBox="0 0 74 22" aria-hidden="true"><path d="${WBS_LOGO_PATH}" fill="currentColor" fill-rule="evenodd"/></svg>`
    // The MXL theme shows the MXL logo (user, 2026-12-10: "in the turrets all MXL logos").
    + `<svg class="coms-badge-mxl" viewBox="0 0 74 22" aria-hidden="true"><rect x="1.5" y="1.5" width="71" height="19" rx="2" fill="none" stroke="currentColor" stroke-width="2.4"/><text x="37" y="16.6" text-anchor="middle" font-family="Arial, sans-serif" font-size="15" font-weight="900" letter-spacing="1" fill="currentColor">MXL</text></svg></div>`; // the logo, not lettering (user, 2026-12-09: "these need logos")
};

/** Gives the receiver of a panel (LINE n: `line<n>`; `PNL n`: `pnl<n>`; `STN n`: `stn<n>`). Why: the `RX` picks. */
const receiverSlot = (kind: Kind, panelNumber: number) => `${kind.toLowerCase()}${panelNumber}` as ReceiverSlot;
/** Gives the CUE input of a panel (LINE n: cue<n>; `PNL n`: pnlcue<n>; the turrets have no CUE). Why: the CUE picks. */
const cueSlot = (kind: Kind, panelNumber: number) => (kind === 'PNL' ? `pnlcue${panelNumber}` : `cue${panelNumber}`) as ReceiverSlot;
/** The word for each kind on the title of a list. Why: the `RX` lists. */
const KIND_WORD: Record<Kind, string> = { LINE: 'LINE', PNL: 'PANEL', STN: 'TURRET' };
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
const cueScreen = (kind: Kind, panelNumber: number, left: number, top: number, right: number, bottom: number, width = 8) =>
  screen(left, top, right, bottom, [cueName(kind, panelNumber).slice(0, width)], `CUE sends ${cueName(kind, panelNumber)} (click: choose its input)`, width)
    .replace('class="coms-screen"', `class="coms-screen coms-pick" data-coms-pick="${cueSlot(kind, panelNumber)}" role="button" tabindex="0"`);
/**
 * Gives the click area over the `RX` lamp and its name: a click opens the list of what this panel receives (user,
 * 2026-12-06: "this needs an input … it could be the sound card … or anything as a `tx` input"). Each panel has its
 * own (LINE n, `PNL n`, `STN n`). Why: the `RX` pick.
 */
const receiverHit = (kind: Kind, panelNumber: number, left: number, top: number, right: number, bottom: number) => {
  const received = coms.state.rx[receiverSlot(kind, panelNumber)];
  return `<div class="coms-pick coms-rx-hit" data-coms-pick="${receiverSlot(kind, panelNumber)}" role="button" tabindex="0" style="${box(left, top, right, bottom)}" title="${escapeMarkup(`RX: ${KIND_WORD[kind]} ${panelNumber} receives ${received?.flow ? (received.label || received.flow) : 'nothing'} (click: choose its input)`)}"></div>`;
};
/**
 * Gives each panel of its kind but this one, as crosspoint names. Why: the keys of a panel reach the others of its
 * kind.
 */
const others = (kind: Kind, panelNumber: number) => LINES.filter((otherNumber) => otherNumber !== panelNumber).map((otherNumber) => `${kind}${otherNumber}`);
/**
 * Gives the name of a panel on a key: its name, else what it receives (short), else its number. Why: the name
 * screens of the banks.
 */
const shortName = (kind: Kind, panelNumber: number) => {
  const label = names[`${kind}${panelNumber}`] ?? coms.state.rx[receiverSlot(kind, panelNumber)]?.label ?? '';
  // At most 8 letters: two rows of 4 on the key (screen rows 2).
  const text = dotMatrixText(label).trim().replace(/\s+/g, ' ');
  return text ? text.slice(0, 9) : `${kind[0]}${panelNumber}`;
};
/** Gives the top of a line's face: its yellow name screen, the CUE screen and the `RX` pick. Why: the M451 (its user's line). */
const topExtra = (lineNumber: number) => {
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
const lineModuleExtra = (lineNumber: number) => {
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
const SUPER_COLUMNS = [10.6, 30.04], SUPER_ROWS = [119.6, 81.3, 43], SUPER_RING_HEIGHT = 123.4, SUPER_RING_COLUMNS = [4.6, 36.04], SUPER_SCREEN_HALF_WIDTH = 9.72, SUPER_MODULES = 8, SUPER_GROUPS = 2, SUPER_PER_GROUP = 6;
/**
 * The super panels: two of them, each its own user's line (user, 2026-12-13: "I would like a second super panel created
 * so there could be two of them"). Panel 0 keeps the keys it had (xtm.coms.super, SPM…, SP.…); panel 1 its own
 * (xtm.coms.super2, SP2M…, SP2.…). The two are never on the same line.
 */
const SUPER_PANELS = 2;
const SUPER_KEYS = ['xtm.coms.super', 'xtm.coms.super2'];
/** The prefix of super panel p's key pages and group names, and of its tapes. */
const superPrefix = (superPanel: number) => (superPanel ? 'SP2M' : 'SPM');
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
const stepSuperLine = (superPanel: number) => { let lineNumber = superLine(superPanel); do lineNumber = lineNumber % LINES.length + 1; while (lineNumber === superLine(1 - superPanel)); setSuperLine(superPanel, lineNumber); };
/** Gives the super panel that is on line n (0 or 1). */
const superPanelOfLine = (lineNumber: number) => (lineNumber === superLine(1) ? 1 : 0);
/** Gives the group that key module m of super panel p shows (0 or 1). */
const superGroup = (keyModule: number, superPanel = 0) => Math.min(SUPER_GROUPS - 1, keyPage(`${superPrefix(superPanel)}${keyModule + 1}`));
/** Gives the cell of key module m, group g, place j. */
const superCell = (keyModule: number, group: number, place: number) => (group * SUPER_MODULES + keyModule) * SUPER_PER_GROUP + place;
/**
 * Gives the TALK and LISTEN keys of cell i of line n, TALK over LISTEN, each as wide as the column (user, 2026-12-13:
 * "stack the talk and listen, use the horizontal space up as best as we can, no border around the keys"); `screenTop` is the
 * row's screen top. An empty cell has keys that do nothing.
 */
const superKeys = (lineNumber: number, cellIndex: number, centre: number, screenTop: number): PanelItem[] => {
  const upper = screenTop - SUPER_TALK_DROP, lower = screenTop - SUPER_LISTEN_DROP;
  const wide = (item: PanelItem): PanelItem => ({ ...item, d: SUPER_KEY_HEIGHT, w: SUPER_KEY_WIDTH } as PanelItem);
  if (cellIndex < CELLS.length || keyTarget(`LINE${lineNumber}`, cellIndex)) return cellKeys('LINE', lineNumber, cellIndex, centre, upper, lower, SUPER_KEY_HEIGHT).map(wide);
  return [{ kind: 'push', key: `none_${cellIndex}`, label: `KEY ${cellIndex + 1}: not assigned`, at: [centre, upper], d: SUPER_KEY_HEIGHT, w: SUPER_KEY_WIDTH, colour: 'black' },
    { kind: 'push', key: `none_${cellIndex}`, label: `KEY ${cellIndex + 1}: not assigned`, at: [centre, lower], d: SUPER_KEY_HEIGHT, w: SUPER_KEY_WIDTH, colour: 'black' }];
};
/** Gives what cell i of line n says on its red screen. */
const superLabel = (lineNumber: number, cellIndex: number) => (cellIndex < CELLS.length || keyTarget(`LINE${lineNumber}`, cellIndex) ? cellLabel('LINE', lineNumber, cellIndex) : '-');
/** Gives the panel of key module m of the super panel (line n). */
const keyExpansionKeys = (lineNumber: number, keyModule: number, superPanel = 0): Panel => {
  const group = superGroup(keyModule, superPanel);
  return {
    w: 40.64, top: 128, bottom: 4,
    items: [
      ...[0, 1, 2, 3, 4, 5].flatMap((place) => superKeys(lineNumber, superCell(keyModule, group, place), SUPER_COLUMNS[place % 2]!, SUPER_ROWS[Math.floor(place / 2)]!)),
      { kind: 'push', key: 'page_back', label: 'BACK: the other group of keys', at: [SUPER_RING_COLUMNS[0]!, SUPER_RING_HEIGHT], d: RING_DIAMETER, colour: 'black' },
      { kind: 'push', key: 'page_next', label: 'NEXT: the other group of keys', at: [SUPER_RING_COLUMNS[1]!, SUPER_RING_HEIGHT], d: RING_DIAMETER, colour: 'black' },
    ],
  };
};
/** Gives the lamps of a key module's BACK and NEXT: lit when its other group has a key that is in. */
const superLamps = (lineNumber: number, keyModule: number, keyStates: Record<string, number | boolean>, superPanel = 0) => {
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
        .replace(/title="[^"]*"/, `title="${escapeMarkup(`KEY ${cellIndex + 1}: ${superLabel(lineNumber, cellIndex)} (click: assign this key)`)}"`)
        + numbers(centre - 9.2, screenTop - SUPER_TAPE_TOP, centre + 9.2, screenTop - SUPER_TAPE_BOTTOM, [''], `${superTapePrefix(superPanel)}${cellIndex}`);
    }).join('');
};
/** The user's line in the M451: line n's TALK and CUE levels, CUE and its PROGRAM, NDI, `RX` and `TX`. Its keys stay M7888.<n>'s. */
const talkbackLine = (lineNumber: number): Panel => {
  // the M494's own parts, each moved by its height in the M451
  const shift = (height: number) => (height > LAMP_HEIGHT - 1 ? M451_HEIGHT.lamp - LAMP_HEIGHT : height < CUE_HEIGHT + 1 ? M451_HEIGHT.cue - CUE_HEIGHT : M451_HEIGHT.knob - KNOB_HEIGHT);
  return { w: 40.64, top: 128, bottom: 4, items: lineModulePanel(lineNumber).items.filter((item) => 'at' in item && item.at[1] >= 84).map((item) => ({ ...item, at: [(item as { at: [number, number] }).at[0], (item as { at: [number, number] }).at[1] + shift((item as { at: [number, number] }).at[1])] }) as PanelItem) };
};
/** Gives the screens of the user's line in the M451: the line's name and CUE, the LINE step screen. */
const talkbackLineExtra = (lineNumber: number, superPanel = 0) => topExtra(lineNumber)
  + screen(2.5, M451_HEIGHT.line, 38.1, M451_HEIGHT.line - 4.6, [`LINE ${lineNumber}`], `Super panel ${superPanel + 1} is LINE ${lineNumber}'s (click: the next line)`, 8)
    .replace('class="coms-screen"', `class="coms-screen coms-pick" data-coms-super="${superPanel}" role="button" tabindex="0"`);
/** The M5040R of the intercom: the log of every message over the way to the MATRIX. Why: the place that the M451 freed. */
const ANC_LOG_PANEL: Panel = { w: 40.64, top: 128, bottom: 4, items: [] };
const ancLogExtra = () => ancLogHtml(box(1.2, 126.5, 39.44, 15))
  + `<button type="button" class="wbs-key coms-jump-key coms-jump-mini" data-coms-jump="${SUPER_PANELS + 1}" title="To the Talk Crosspoints">MATRIX →</button>`;
/** Puts panel `guest` on panel `host`, its lamps under the module id `lampModule`. Why: the M451 has the user's line on its face. */
const joinPanels = (host: string, guest: string, lampModule: string) => host.replace(/<\/div>$/, `<div data-coms-lamps="${lampModule}" style="display:contents">${guest.replace(/^<div[^>]*>/, '').replace(/<\/div>$/, '')}</div></div>`);

/** The number of inputs of an IFB's INTERRUPT ORDER. Why: the Tap's IFB_ORDER. */
const IFB_ORDER = 5;
/** The IFB's DOWN knob: how far the program goes down. Why: IFB_PANEL. */
const DEPTH = knob('depth_db', 'DOWN', 48, -40, 0, [[-40, '−40'], [-24, '−24'], [-12, '−12'], [0, '0']]);
/** Gives the y of interrupt input j. Why: IFB_PANEL. */
const orderHeight = (place: number) => 115 - place * 10;
/**
 * The headphone interrupt (user, 2026-12-04: "this needs 5 inputs for interrupt order … this is a gate that opens …
 * interrupt order not just interrupt from"): the INTERRUPT ORDER, five inputs, each a gate (its lamp lit while
 * open); the first open one in the order is heard. Each is a red screen; a click or a right click sets it. Then how
 * far the program goes DOWN, and the INTERRUPT lamp. Why: the IFB face.
 */
const IFB_PANEL: Panel = {
  w: 40.64, top: 128, bottom: 4,
  items: [
    { kind: 'text', at: [20.3, 124], s: 'INTERRUPT ORDER', size: 2 },
    ...Array.from({ length: IFB_ORDER }, (_, place): PanelItem[] => [
      { kind: 'text', at: [4.2, orderHeight(place) - 0.8], s: String(place + 1), size: 2.6 },
      { kind: 'led', label: `gate ${place + 1} open`, at: [9.2, orderHeight(place)], colour: 'green', meter: `open${place}` },
    ]).flat(),
    DEPTH, { kind: 'text', at: [20.3, 38.5], s: 'PROGRAM DOWN', size: 2.1 },
    // INTERRUPT is a big square lamp, like the M490's `CH ON` (user, 2026-12-04: "interrupt larger square with radius
    // button").
    { kind: 'led', label: 'interrupting', at: [20.3, 22], colour: 'amber', meter: 'keyed', size: 11, square: true }, { kind: 'text', at: [20.3, 13.5], s: 'INTERRUPT', size: 2.1 },
    // The RETURN (user, 2026-12-08: "Each IFB needs a return"): lit while the talkback of the talent comes back.
    { kind: 'led', label: 'return', at: [35.5, 22], colour: 'green', meter: 'ret' }, { kind: 'text', at: [35.5, 17.5], s: 'RET', size: 1.8 },
  ],
};
/**
 * Gives the name of an interrupt input for its screen: TB 1, PARTY, LINE 3, the router's names. Why: the order
 * screens.
 */
const inputName = (input: string) => (!input ? '-' : ROUTER_NAME[input] ?? (input === 'TALK' ? 'TALK' : input === 'PROGRAM' ? 'PROGRAM' : nice(input)));
/**
 * Gives the order of an IFB. From a Tap before the order: its one bus first and the other buses after. Why: the
 * order screens.
 */
const orderOf = (ifbNumber: number): string[] => {
  const feed = coms.state.ifb[ifbNumber - 1];
  return feed?.order ?? (feed ? [feed.bus, ...BUSES.filter((bus) => bus !== feed.bus)] : []);
};
/**
 * Gives the five order screens, each one that can be set (data-coms-order="n:j"); the one that is heard glows. Why:
 * IFB_PANEL's extras.
 */
const ifbOrder = (ifbNumber: number) => {
  const feed = coms.state.ifb[ifbNumber - 1];
  const order = orderOf(ifbNumber);
  return Array.from({ length: IFB_ORDER }, (_, place) => {
    const input = order[place] ?? '';
    const height = orderHeight(place);
    return screen(13, height + 2.6, 37.6, height - 2.6, [inputName(input)], `${place + 1}: ${inputName(input)} (click or right click: assign)`, 8)
      .replace('class="coms-screen"', `class="coms-screen coms-order${feed?.live === place + 1 ? ' coms-live' : ''}" data-coms-order="${ifbNumber}:${place}" role="button" tabindex="0" aria-haspopup="listbox"`);
  }).join('');
};
/**
 * Gives what an interrupt can be: the buses, the M451's talk and the program, the lines, the router's transmitters.
 * Why: the list of an order screen.
 */
const orderChoices = (): DotChoice[] => {
  const all = coms.state.ifb_inputs?.length ? coms.state.ifb_inputs : [...BUSES, ...SOURCES];
  return [{ value: '', label: '- none -' }, ...all.map((input): DotChoice => ({
    value: input, label: inputName(input),
    group: BUSES.includes(input) ? 'BUSES' : input.startsWith('LINE') ? 'INTERCOM LINES' : input.startsWith('PNL') ? 'PANELS' : input.startsWith('STN') ? 'TURRETS' : input.startsWith('MXL67') ? 'ROUTER' : 'M451',
  }))];
};

/** The x of the two VUs of a TEST VU module. Why: testPanel and testExtra. */
const TEST_COLUMNS = [11, 29.6];
/**
 * The size of each VU: the M467's 22 × 80 millimetres on a 55.49 millimetres panel, scaled to this 40.64 millimetres one; under the screen that
 * names it. Why: the user asked for it (user, 2026-12-05: "these vertical meters should always be the same size as
 * the M467").
 */
const M467_VU = vuSize(40.64);
/**
 * Gives TEST VU module m: its two VUs read test points 2m and 2m + 1 (the second module's are VU 3 and 4, not 1 and
 * 2 again). Why: the TEST VU face.
 */
const testPanel = (testModule: number): Panel => ({
  w: 40.64, top: 128, bottom: 4,
  items: TEST_COLUMNS.map((column, place): PanelItem => ({ kind: 'vu', at: [column, 116 - M467_VU[1] / 2], w: M467_VU[0], h: M467_VU[1], meter: `test${testModule * 2 + place}` })),
});
/** Gives the screens of TEST VU module m: what each VU reads. Why: onPanel adds them. */
const testExtra = (testModule: number) => TEST_COLUMNS.map((column, place) => {
  const pointIndex = testModule * 2 + place;
  // The two names are stacked, each a full-width line of 16 across the 1.6" face (user, 2026-12-10: "USE THE SPACE";
  // "stack these and make the dot matrix full width"): the left VU's at the top, the right VU's at the bottom (user,
  // 2026-12-12: "stack one at the top and one at the bottom").
  const [top, bottom] = place ? [9.8, 6] : [125.6, 121.8];
  return screen(1.4, top, 39.24, bottom, [testName(testOn[pointIndex]!)], `VU ${pointIndex + 1}: ${testName(testOn[pointIndex]!)} (click: pick what it reads)`, 16, 'red', 1)
    .replace('class="coms-screen"', `class="coms-screen coms-test" data-coms-test="${pointIndex}" role="button" tabindex="0" aria-haspopup="listbox"`);
}).join('');

/**
 * Gives a knob, its value and what a turn sends, by module and key. Why: drag, wheel and turn work on each knob the
 * same way.
 */
function knobOf(moduleId: string, key: string): { panelKnob: PanelKnob; get: () => number; set: (value: number) => void } | null {
  const state = coms.state;
  if (moduleId === 'M451' && key === 'threshold_db') return { panelKnob: THRESHOLD, get: () => state.threshold_db, set: (value) => coms.set({ threshold_db: value }) };
  if (moduleId === 'M451' && key === 'level_db') return { panelKnob: LEVEL, get: () => state.level_db, set: (value) => coms.set({ level_db: value }) };
  const line = /^(M494|M7880|M7888)\.(\d)$/.exec(moduleId);
  if (line) {
    const destination = `${line[1] === 'M7880' ? 'PNL' : 'LINE'}${line[2]}`, source = key === 'talk_db' ? 'TALK' : 'PROGRAM';
    return { panelKnob: lineKnob(key, key === 'talk_db' ? 'TALK LEVEL' : 'CUE LEVEL', 0), get: () => coms.crosspoint(source, destination).db, set: (value) => coms.set({ xp: { src: source, dst: destination, db: value } }) };
  }
  const turretMatch = /^M7886\.(\d)$/.exec(moduleId);
  if (turretMatch && key === 'dim_db') {
    const turretNumber = +turretMatch[1]!;
    return { panelKnob: TURRET_DIM, get: () => state.stn[turretNumber - 1]?.dim_db ?? -20, set: (value) => coms.set({ stn: { n: turretNumber, dim_db: value } }) };
  }
  if (turretMatch && (key === 'spk_db' || key === 'hs_l_db' || key === 'hs_r_db')) {
    const turretNumber = +turretMatch[1]!, label = key === 'spk_db' ? 'SPEAKER LEVEL' : key === 'hs_l_db' ? 'HEADSET L' : 'HEADSET R';
    return { panelKnob: lineKnob(key, label, 0), get: () => state.stn[turretNumber - 1]?.[key] ?? 0, set: (value) => coms.set({ stn: { n: turretNumber, [key]: value } }) };
  }
  const ifbMatch = /^IFB(\d)$/.exec(moduleId);
  if (ifbMatch && key === 'depth_db') { const ifbNumber = +ifbMatch[1]; return { panelKnob: DEPTH, get: () => state.ifb[ifbNumber - 1]?.depth_db ?? -24, set: (value) => coms.set({ ifb: { n: ifbNumber, depth_db: value } }) }; }
  return null;
}

/** The meters' tapes (Compressor.WBSps.ca M466M: xtm.meters). Why: an M466M keeps the tape it already has. */
const meterTapes = tapeStore('xtm.meters');
/**
 * The tapes down a turret's rack, in the order of the signal: the turret, its M755 TALLY, the M462B equaliser, the M466M
 * meter (the M467 and M466 have no room for one). Why: fed().
 */
const turretTapes = (turretNumber: number): [TapeStore, string][] => [
  [tapes, `STN${turretNumber}.tape.0`], [tapes, `M755.${turretNumber}.0`], [tapes, `M462B.${40 + turretNumber}.tape`], [meterTapes, `M466M.${40 + turretNumber}`],
];
/**
 * Gives what the tape at place `at` of turret n's rack says when nothing is written on it: the nearest written tape
 * above it in the signal (else the turret's name), with ~ before it.
 *
 * Why: the user asked for it (user, 2026-12-12: "the signal should flow from the announcer turret.... and trickle
 * downward", "preceded with ~", "~Turret feeds this and this ~ then inherits it"). A name written on the turret
 * shows on every module of its rack; a module with its own writing feeds the ones below it.
 */
/**
 * Gives the colour that the tape at place `at` of turret n's rack inherits: the colour of the nearest coloured tape
 * above it in the signal (undefined: plain masking tape).
 *
 * Why: the label is a coloured label that travels (user, 2026-12-12: "clearly making it a colours label that
 * transfers").
 */
const fedColour = (turretNumber: number, at: number): string | undefined => {
  let colour: string | undefined;
  for (const [store, id] of turretTapes(turretNumber).slice(0, at)) if (store.col[id]) colour = store.col[id];
  return colour;
};
/**
 * Gives the tape of each turret for the Tap's transmitters: its voice (wbs-coms-mic<n>) and what it hears
 * (`wbs-coms-stn<n>`) carry the turret's tape (text and colour) in their SDP (Session Description Protocol) (`a=x-wbs-tape`).
 *
 * Why: the label travels with the stream (user, 2026-12-12: "the masking tape of the SDP should also travel").
 */
const turretSdpTapes = (): Record<string, { text: string; col: string }> => Object.fromEntries(LINES.flatMap((turretNumber) => {
  const turret = coms.state.stn[turretNumber - 1];
  const text = fed(turretNumber, 1).slice(1), colour = fedColour(turretNumber, 1) ?? '';
  return [turret?.mic_flow ?? `wbs-coms-mic${turretNumber}`, turret?.flow ?? `wbs-coms-stn${turretNumber}`].map((flow) => [flow, { text, col: colour }]);
}));
const fed = (turretNumber: number, at: number): string => {
  let text = names[`STN${turretNumber}`] || `TURRET ${turretNumber}`;
  for (const [store, id] of turretTapes(turretNumber).slice(0, at)) if (store.text[id]) text = store.text[id]!;
  return `~${text.replace(/^~+/, '')}`;
};
/**
 * Gives an insert face with the masking tape of turret n's rack in the gap above its IN row (as on the console's
 * equalisers). Why: the equaliser of the chain shows who it is for.
 */
const turretTaped = (face: InsertFace, turretNumber: number, at: number): InsertFace => {
  const facePanel = face.panel!, [store, id] = turretTapes(turretNumber)[at]!;
  return {
    ...face, tapes: store, tapeMaximum: 16,
    panel: { ...facePanel, items: [...facePanel.items, { kind: 'html', key: 'tape', at: [facePanel.w / 2, inRowHeight(facePanel) + 9], w: facePanel.w - 8 }] },
    html: (values) => ({ ...(face.html?.(values) ?? {}), tape: maskingTape(store, id, fed(turretNumber, at), { cls: 'ir-tape', colour: fedColour(turretNumber, at) }) }),
  };
};
/**
 * Gives the microphone chain of turret n (the Tap's COMS chain_module): gate, equaliser, compressor and its meter; ids M467.<40+n>
 * … Why: each turret's InsertRack.
 */
const chainFaces = (turretNumber: number): InsertFace[] => [
  { ...M467, id: `M467.${40 + turretNumber}` }, turretTaped({ ...M462B, id: `M462B.${40 + turretNumber}` }, turretNumber, 2), { ...M466, id: `M466.${40 + turretNumber}` },
  makeCompressorMeterFace(`M466.${40 + turretNumber}`, { store: meterTapes, id: `M466M.${40 + turretNumber}`, fallback: () => fed(turretNumber, 3), colour: () => fedColour(turretNumber, 3) }),
];
/** Tells if an event is on a turret's chain. Why: its own rack (InsertRack) handles it, not the INTERCOM. */
const onChain = (eventOrElement: Event | Element): boolean => !!((eventOrElement instanceof Element ? eventOrElement : eventOrElement.target) as Element | null)?.closest?.('.coms-chain');

/**
 * The modules that a view draws: the COMS rack (M451, lines, MATRIX), or the IFBs (in the Monitoring rack). Why: one
 * view serves both racks.
 */
export interface ComsViewOptions { part?: 'coms' | 'ifb' }

/**
 * The view of the COMS rack (or of the IFBs): it draws the modules, follows the Tap, and sends the user's changes.
 * Why: src/app.ts mounts it on the INTERCOM tab and in the Monitoring rack.
 */
export class ComsView {
  /** True while a knob or a level is in the hand. Why: render() does not replace that element. */
  private dragging = false;
  /** The client's reply count that the lamps last drew from. Why: paint() runs only when it changes. */
  private stamp = -1;
  /** The rack element that the lamps last drew on. Why: paint() runs again after the rack is drawn again. */
  private drawn: Element | null = null;
  /**
   * The microphone chain of each turret: its own element (display: contents), kept across draws, with its rack driving it.
   * Why: the chains keep their state.
   */
  private chains: HTMLElement[] = [];
  /** The rack of each chain. Why: it draws again when the names fed down from its turret change (fed()). */
  private chainRacks: InsertRack[] = [];
  /** The names fed down the chains when they last drew. Why: redraw the chains only when these change. */
  private fedDrawn = '';
  /** The tapes last sent to the Tap for the SDPs. Why: send only on a change. */
  private sdpTapes = '';
  /** Makes the view on an element. Why: build() then draws it. */
  constructor(private element: HTMLElement, private options: ComsViewOptions = {}) {}

  /**
   * Wires the view: lazy polls and draws while it shows, the chains of the turrets, the clicks, keys, picks, drags
   * and wheel, the API (Application Programming Interface) hover and the frame loop. Why: the host calls it once.
   */
  build(): this {
    installKnobDefs();
    // Lazy: poll and draw only while on screen. The IFBs' element is display: contents and has no box, so watch the bay
    // of its rack.
    const seen = (this.options.part === 'ifb' ? this.element.parentElement : null) ?? this.element;
    // Draw when on screen, else once when it next shows (#66: a hidden INTERCOM drew again on each poll of the racks).
    let owed = false;
    const due = () => { if (isShown(seen)) this.render(); else owed = true; };
    // On show: draw what it owes, or when it was not drawn with the current zone names. (A draw that was skipped under
    // a
    // label being written or a knob in the hand owes nothing; the zone names of the place can have come then.)
    onShown(seen, (on) => { if (on && (owed || this.zonesDrawn !== zonesNow())) { owed = false; this.render(); } });
    coms.onChange(due);
    // the tapes, names and key assignments that another window or machine wrote (the STATEBASE)
    onState((stateKey) => /^xtm\.(coms|meters)\.tape|^xtm\.coms\.(keys|names)$/.test(stateKey), due);
    onPanels(due); // a line moved out to its own window, or back
    coms.watch(seen);
    if (this.options.part !== 'ifb') { captioner.watch(seen, this.element, () => paintCaptions(this.element)); ancPanels.watch(seen, this.element); if (!PANEL) ancLog.watch(seen, this.element); }
    racks.onChange(due); // the flows the receivers offer
    addEventListener('xtm-coms-zones', due); // the place's loudspeaker zones named (the MATRIX's ZONE columns)
    racks.watch(seen);
    // The chains of the turrets (not in the IFBs of the Monitoring rack, and not in the window of a panel alone).
    if (this.options.part !== 'ifb' && !PANEL) {
      this.chains = LINES.map((turretNumber) => {
        const chain = document.createElement('div');
        chain.className = 'coms-chain';
        chain.dataset.comsChain = String(turretNumber);
        this.chainRacks[turretNumber - 1] = new InsertRack(chain, chainFaces(turretNumber), 'TR', { seen, rack: turretNumber, places: 4 }).build();
        return chain;
      });
    }
    this.render();
    this.element.addEventListener('click', (clickEvent) => {
      if (onChain(clickEvent)) return;
      // under the bottom screw (user, 2026-12-06: "click the screw to 'Get to the bottom of that'"): the line alone in
      // its own window
      const popOutLink = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-popout]');
      if (popOutLink) { clickEvent.preventDefault(); popOutPanel(popOutLink.dataset.comsPopout!, coms.online); return; }
      if (this.messages(clickEvent) || pressCaptions(clickEvent)) return;
      if (!this.tape(clickEvent) && !this.assign(clickEvent) && !this.order(clickEvent) && !this.test(clickEvent) && !this.rename(clickEvent) && !this.pickInput(clickEvent)) this.click(clickEvent); });
    this.element.addEventListener('contextmenu', (menuEvent) => {
      if (onChain(menuEvent)) return;
      // a hold on the M7887's screen opened its list already (a finger's long press also sends contextmenu)
      if ((menuEvent.target as HTMLElement).closest('[data-coms-page]') && performance.now() < this.heldUntil) { menuEvent.preventDefault(); return; }
      if (!this.assign(menuEvent, true) && !this.order(menuEvent)) this.test(menuEvent);
    });
    // TALKBACK from the keyboard: open while Space / Enter is held
    const talkbackKey = (keyEvent: KeyboardEvent, on: boolean) => {
      const button = (keyEvent.target as HTMLElement).closest<HTMLElement>('button[data-ir-key="talkback"][data-ir-mod^="M7886."]');
      if (!button || (keyEvent.key !== ' ' && keyEvent.key !== 'Enter')) return false;
      keyEvent.preventDefault();
      if (!keyEvent.repeat && coms.online) { coms.set({ stn: { n: +button.dataset.irMod!.slice(6), talkback: on } }); button.classList.toggle('active', on); }
      return true;
    };
    this.element.addEventListener('keyup', (keyEvent) => { talkbackKey(keyEvent, false); });
    this.element.addEventListener('keydown', (keyEvent) => { if (talkbackKey(keyEvent, true)) return; if ((keyEvent.key === 'Enter' || keyEvent.key === ' ') && (this.messages(keyEvent) || pressCaptions(keyEvent))) return; if (!onChain(keyEvent) && (keyEvent.key === 'Enter' || keyEvent.key === ' ') && !this.assign(keyEvent) && !this.order(keyEvent) && !this.pickInput(keyEvent)) this.rename(keyEvent); });
    this.element.addEventListener('change', (changeEvent) => {
      if (onChain(changeEvent)) return;
      const select = (changeEvent.target as HTMLElement).closest<HTMLSelectElement>('select[data-coms-rx]');
      if (select) coms.set({ rx: { [select.dataset.comsRx!]: select.value } });
    });
    this.element.addEventListener('dblclick', (clickEvent) => {
      if (onChain(clickEvent)) return;
      const crosspoint = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-xp]');
      if (crosspoint) coms.set({ xp: { src: crosspoint.dataset.src!, dst: crosspoint.dataset.dst!, db: 0 } });
    });
    this.element.addEventListener('pointerdown', (pointerEvent) => { if (!onChain(pointerEvent)) { this.hold(pointerEvent); this.drag(pointerEvent); } });
    this.element.addEventListener('wheel', (wheelEvent) => { if (!onChain(wheelEvent)) this.wheel(wheelEvent); }, { passive: false });
    registerApiHover((element) => this.apiOf(element));
    // lazy: a frame loop only while on screen, and it draws only when the TAP said something new (or the rack was drawn
    // again)
    watchTimers(seen);
    shownFrames(seen, () => {
      this.vanes();
      this.timerCounts();
      if (coms.stamp === this.stamp && this.element.firstElementChild === this.drawn) return;
      this.stamp = coms.stamp;
      this.drawn = this.element.firstElementChild;
      this.paint();
    });
    return this;
  }

  /** Draws each turret's TIMER A and TIMER B count when it changed. Why: they run between the COMS states. */
  private timerCounts(): void {
    this.element.querySelectorAll<HTMLElement>('[data-coms-timer]').forEach((screenElement) => {
      const row = Number(screenElement.dataset.comsTimer);
      const count = timerCount(row);
      if (screenElement.dataset.count === count) return;
      screenElement.dataset.count = count;
      const drawn = document.createElement('div');
      drawn.innerHTML = screenTall(0, 0, 0, 0, count, '', 9, 'red');
      screenElement.innerHTML = drawn.firstElementChild!.innerHTML;
    });
  }

  /**
   * Gives the receiver pick of a slot: a <select> of the flows (not the COMS outputs), with a lost flow kept. Why:
   * each receiver drawer.
   */
  private pick(slot: ReceiverSlot, name: string): string {
    const current = coms.state.rx[slot]?.flow ?? '', currentLabel = coms.state.rx[slot]?.label ?? '';
    const { attribute: attributes, options: optionsHtml } = flowOptions('coms', (flow) => flow.id.startsWith('wbs-coms-'), current, { title: (flow) => `${flow.domain} · ${flow.channels} ch · ${flow.rate / 1000} kHz` });
    const lost = current && !racks.flows.some((flow) => flow.id === current) ? `<option value="${escapeMarkup(current)}" selected>${escapeMarkup(currentLabel || current)}</option>` : '';
    return `<select class="ir-rx-pick"${attributes} data-coms-rx="${slot}"${slot.startsWith('ifb') ? ' data-dm-rows="2"' : ''} aria-label="${escapeMarkup(`${name} receives`)}"${coms.online ? '' : ' disabled title="Start the Ward-Beck Audio Tap: it runs the INTERCOM"'}><option value="">${coms.online ? `${name} —` : 'no TAP'}</option>${lost}${optionsHtml}</select>`;
  }

  /**
   * Gives one module in its slot: the receivers in the bottom screw's drawer (or, for an IFB in the Monitoring rack,
   * on its face), the face, POP OUT and MOVED. `label` is its stored name when the number on the face is newer: the
   * tallies (IS-07, LOGIC) are kept under the aria-label (ifb/IFB 1 Headphone Interrup/KEYED). Why: each module of
   * the rack.
   */
  private slot(hat: string, moduleId: string, model: string, does: string, face: string, units = 1, label = `${model} ${does}`): string {
    // without the TAP: drawn in colour all the same, nothing lit (user, 2026-12-04); the receivers say 'no TAP'
    const dim = coms.online ? '' : ' ir-idle';
    // in the Monitoring rack an IFB is a module like the M475As beside it: its program receiver on its face, at the top
    if (this.options.part === 'ifb') {
      return `<section class="wbs-mod ir-mod coms-mod coms-ifb" data-coms="${moduleId}" aria-label="${escapeMarkup(label)}" title="${escapeMarkup(`${model} ${label}`)}">
        <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>${escapeMarkup(model)}</span></div>
        <div class="wbs-mod-does">${escapeMarkup(does)}</div>
        <div class="wbs-mod-grp ir-rx coms-rx">${hat}</div>
        <div class="wbs-mod-grp ir-panel-grp${dim}">${face}</div>
      </section>`;
    }
    // the receivers hidden in the module's bottom screw, as on the insert racks (src/modules/insert-rack.ts)
    // no receivers (the TEST VUs): no drawer, no screw to open one
    return `<div class="ir-slot coms-slot${hat ? receiverSlotOpen(`coms.${moduleId}`) : ''}" data-rack-units="${units}">${hat ? `
      <div class="wbs-mod-grp ir-rx coms-rx" data-title="RECEIVERS">${hat}${(model === 'M7887' || model === 'M7886') && !PANEL ? `
        <button type="button" class="coms-popout" data-coms-popout="${moduleId}" title="${escapeMarkup(`${moduleId} alone in its own window, at its own address (…/${moduleId})`)}">POP OUT</button>` : ''}</div>${receiverScrew(`coms.${moduleId}`, coms.online ? `${model} receivers` : 'needs the Ward-Beck Audio Tap')}` : ''}
      <section class="wbs-mod ir-mod coms-mod" data-coms="${moduleId}" aria-label="${escapeMarkup(label)}" title="${escapeMarkup(does)}">
        <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>${escapeMarkup(model)}</span></div>
        <div class="wbs-mod-does">${escapeMarkup(does)}</div>
        <div class="wbs-mod-grp ir-panel-grp${dim}">${face}</div>${!PANEL && panelOut(moduleId) ? `
        <a class="coms-moved" href="${escapeMarkup(panelUrl(moduleId, coms.online))}" data-coms-popout="${moduleId}" title="${escapeMarkup(`${moduleId} is out in its own window: bring it forward`)}"><b>MOVED</b><span>${escapeMarkup(panelUrl(moduleId, coms.online).replace(/^https?:\/\//, ''))}</span></a>` : ''}
      </section></div>`;
  }

  /** Handles a touch on a message screen: it opens the history and the reply. Gives true when it handled the event. */
  private messages(clickEvent: Event): boolean {
    const screenElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-anc]');
    if (!screenElement) return false;
    clickEvent.preventDefault();
    const id = screenElement.dataset.comsAnc!, panelNumber = id.slice(3);
    openAnc(screenElement, names[`${id.startsWith('stn') ? 'STN' : 'PNL'}${panelNumber}`] || `${id.startsWith('stn') ? 'TURRET' : 'PANEL'} ${panelNumber}`);
    return true;
  }

  /**
   * Handles a click on the CUE screen or the `RX` lamp: it opens the list of inputs (the sound cards first, then each
   * MXL flow) and sets the pick. Gives true when it handled the event. Why: each panel picks its inputs.
   */
  private pickInput(clickEvent: Event): boolean {
    const screenElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-pick]');
    if (!screenElement) return false;
    clickEvent.preventDefault();
    clickEvent.stopPropagation();
    if (dotMenuOpenFrom(screenElement)) { closeDotMenu(); return true; }
    if (!coms.online) return true;
    const slot = screenElement.dataset.comsPick as ReceiverSlot, cue = /cue\d$/.test(slot);
    const current = coms.state.rx[slot]?.flow ?? '';
    const choices: DotChoice[] = [
      { value: '', label: cue ? 'PROGRAM' : '- none -' },
      // ungrouped, so it opens as the STREAM MANAGER: families, and type to filter (user, 2026-12-09: "this program
      // should be a search list with filter")
      ...(coms.state.hw_inputs ?? []).map((input): DotChoice => ({ value: input.id, label: `SOUND CARD ${input.label}` })),
      ...racks.flows.filter((flow) => !flow.id.startsWith('wbs-coms-')).map((flow): DotChoice => ({ value: flow.id, label: `${flow.label} (${flow.channels})`, title: `${flow.channels} ch · ${flow.rate / 1000} kHz` })),
    ];
    if (current && !choices.some((choice) => choice.value === current)) choices.push({ value: current, label: coms.state.rx[slot]?.label || current });
    // its title: whose input it is (`LINE 3 RX`, `PANEL 3 CUE`, `TURRET 3 MIC`)
    const [, slotKind = '', slotNumber = ''] = /^([a-z]+?)(?:cue)?(\d)$/.exec(slot.startsWith('cue') ? `line${slot.slice(3)}` : slot) ?? [];
    const who = { line: 'LINE', pnl: 'PANEL', stn: 'TURRET' }[slotKind] ?? slotKind.toUpperCase();
    openDotMenu(screenElement, choices, current, (flow) => coms.set({ rx: { [slot]: flow } }), undefined, `${who} ${slotNumber} ${cue ? 'CUE' : slotKind === 'stn' ? 'MIC' : 'RX'}`);
    return true;
  }

  /**
   * Handles a click on the tape of a strip: write, colour or draw on it in place (src/modules/masking-tape.ts).
   * Gives true when it handled the event. Why: the user labels the keys.
   */
  private tape(clickEvent: Event): boolean {
    const tapeElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('.coms-tape[data-mtape]');
    if (!tapeElement) return false;
    clickEvent.preventDefault();
    clickEvent.stopPropagation();
    editTape(tapeElement, tapes, () => this.render(), tapeElement.closest('.coms-nums4') ? 48 : 24);
    return true;
  }

  /**
   * Handles a click on a yellow name screen: the dot keyboard names the endpoint. Gives true when it handled the
   * event. Why: yellow = a label of the user.
   */
  private rename(clickEvent: Event): boolean {
    const screenElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-name]');
    if (!screenElement) return false;
    clickEvent.preventDefault();
    clickEvent.stopPropagation();
    const longest = screenElement.dataset.comsMax ? +screenElement.dataset.comsMax : PANEL === `M494.${screenElement.dataset.comsName!.slice(4)}` ? 16 : 10;
    // Each kind has its own names (LINE n the M494, `PNL n` the M7880, `STN n` the M7886). Control+← / → (or Control+Enter) goes
    // to the next of the same kind.
    const [, kind = 'LINE'] = /^([A-Z]+)\d+$/.exec(screenElement.dataset.comsName!) ?? [];
    const what: Record<string, string> = { LINE: 'LINE', PNL: 'M7880 PANEL', STN: 'M7886 TURRET' };
    // an M7888's group name (SP<n>.<group>): its own title, no neighbour
    const groupMatch = /^SP(2?)M(\d+)\.(\d+)$/.exec(screenElement.dataset.comsName!);
    const keyboardFor = (nameKey: string): DotKeyboard => ({ title: groupMatch ? `SUPER PANEL ${groupMatch[1] ? 2 : 1} GROUP ${+groupMatch[3]! * SUPER_MODULES + +groupMatch[2]!}` : `${what[kind] ?? kind} ${nameKey.slice(kind.length)}`, value: names[nameKey] ?? '', max: longest,
      // T9 offers the names on the panels first: the lines' names and what they receive
      words: [...Object.values(names), ...Object.values(coms.state.rx).map((receiver) => receiver?.label ?? '')].filter(Boolean) as string[], done: (value) => { setName(nameKey, value); this.render(); },
      neighbour: (direction) => { if (groupMatch) return null; const neighbourNumber = +nameKey.slice(kind.length) + direction; return neighbourNumber >= 1 && neighbourNumber <= LINES.length ? keyboardFor(`${kind}${neighbourNumber}`) : null; } });
    openDotKeyboard(keyboardFor(screenElement.dataset.comsName!));
    return true;
  }

  /**
   * Handles a click on a key cell's name screen of a line or panel: it opens the list of what the cell can be and
   * assigns it (web/keys.ts). Gives true when it handled the event.
   *
   * Why: any key can be given a new line, panel, turret or talk-back bus (user, 2026-12-12). It needs no TAP: the keys
   * then work the crosspoints of the assignment.
   */
  private assign(clickEvent: Event, menu = false): boolean {
    const screenElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-assign]');
    if (!screenElement) return false;
    clickEvent.preventDefault();
    clickEvent.stopPropagation();
    if (screenElement.dataset.comsPage && !menu) {
      // the M7887's screen: a tap steps to the next page (the click after a hold opened the list does not)
      if (performance.now() < this.heldUntil) return true;
      if (dotMenuOpenFrom(screenElement)) { closeDotMenu(); return true; }
      const panel = screenElement.dataset.comsPage;
      setKeyPage(panel, pageStep(keyPage(panel), 1));
      this.render();
      return true;
    }
    if (dotMenuOpenFrom(screenElement)) { closeDotMenu(); return true; }
    const [panel = '', cellText = '0'] = screenElement.dataset.comsAssign!.split(':');
    const cellIndex = +cellText, kind: Kind = panel.startsWith('PNL') ? 'PNL' : 'LINE', panelNumber = +panel.slice(kind.length), defaultCell = CELLS[cellIndex];
    const defaultLabel = defaultCell === undefined ? 'NOTHING' : defaultCell === panelNumber ? 'PARTY + TALK' : defaultCell === 'ALL' ? 'ALL' : nice(`${kind}${defaultCell}`);
    const choices: DotChoice[] = [
      { value: '', label: `${defaultLabel} (default)` },
      { value: 'ALL', label: `ALL ${kind === 'PNL' ? 'PANELS' : 'LINES'}`, group: 'ALL' },
      ...DESTINATION_GROUPS.flatMap(([group, destinations]) => destinations.filter((destination) => destination !== panel).map((destination): DotChoice => ({ value: destination, label: nice(destination), group: group === 'TB' ? 'TALK BACK' : group, title: `${nice(destination)}${whatIs(destination)}` }))),
    ];
    openDotMenu(screenElement, choices, keyTarget(panel, cellIndex) ?? '', (target) => { setKeyTarget(panel, cellIndex, target); this.render(); }, undefined, `${kind === 'PNL' ? 'PANEL' : 'LINE'} ${panelNumber} KEY ${cellIndex + 1}`);
    return true;
  }

  /** Until when a click on a paged screen is the end of a hold (it opened the list) and not a tap. Why: hold(). */
  private heldUntil = 0;
  /**
   * Opens the list of what a key cell can be after the pointer is held 0.5 s on the M7887's names screen.
   *
   * Why: a tap on that screen steps the page (user, 2026-12-13), so assigning a key (user, 2026-12-12) is a hold, by
   * finger as by mouse (or a right click). The screen keeps touch-action: manipulation, so a finger can still scroll
   * the rack; the browser then sends pointercancel, which drops the hold.
   */
  private hold(pointerEvent: PointerEvent): void {
    const screenElement = (pointerEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-page]');
    if (!screenElement || pointerEvent.button > 0) return;
    const startLeft = pointerEvent.clientX, startTop = pointerEvent.clientY;
    const stop = () => { clearTimeout(timer); screenElement.removeEventListener('pointermove', move); };
    const move = (moveEvent: PointerEvent) => { if (Math.hypot(moveEvent.clientX - startLeft, moveEvent.clientY - startTop) > 8) stop(); };
    const timer = setTimeout(() => { stop(); this.heldUntil = performance.now() + 700; this.assign(pointerEvent, true); }, 500);
    screenElement.addEventListener('pointermove', move);
    for (const eventName of ['pointerup', 'pointercancel', 'pointerleave'] as const) screenElement.addEventListener(eventName, stop, { once: true });
  }

  /**
   * Handles a click or right click on an INTERRUPT ORDER screen: it opens the list of what the input can be and sets
   * the pick. Gives true when it handled the event. Why: the IFB's order.
   */
  private order(clickEvent: Event): boolean {
    const screenElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-order]');
    if (!screenElement) return false;
    clickEvent.preventDefault();
    clickEvent.stopPropagation();
    if (dotMenuOpenFrom(screenElement)) { closeDotMenu(); return true; }
    if (!coms.online) return true;
    const [ifbNumber, place] = screenElement.dataset.comsOrder!.split(':').map(Number);
    openDotMenu(screenElement, orderChoices(), orderOf(ifbNumber)[place] ?? '', (input) => coms.set({ ifb: { n: ifbNumber, slot: place + 1, input: input } }), undefined, `IFB ${ifbNumber} interrupt ${place + 1}`);
    return true;
  }

  /**
   * Handles a click on a TEST VU's screen: it opens the list of what the VU can read. Gives true when it handled the
   * event. Why: the TEST VU picks.
   */
  private test(clickEvent: Event): boolean {
    const screenElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-test]');
    if (!screenElement) return false;
    clickEvent.preventDefault();
    clickEvent.stopPropagation();
    if (dotMenuOpenFrom(screenElement)) { closeDotMenu(); return true; }
    const pointIndex = +screenElement.dataset.comsTest!;
    openDotMenu(screenElement, testChoices(), testOn[pointIndex]!, (point) => { setTest(pointIndex, point); this.render(); }, undefined, `VU ${pointIndex + 1} reads`);
    return true;
  }

  /**
   * Moves the vanes of the TEST VUs each frame (their own ballistics; at rest without the Tap). Why: the frame loop.
   */
  private vanes(): void {
    this.element.querySelectorAll<HTMLElement>('[data-ir-vu^="test"]').forEach((vane) => {
      const pointIndex = +vane.dataset.irVu!.slice(4), decibels = coms.online ? testDbfs(testOn[pointIndex]!) + 18 : -30;
      const needle = vane.querySelector('.ir-vu-needle');
      if (needle) moveVane(needle, decibels);
    });
  }

  /** The zone names of the last draw (zonesNow). Why: the view draws again when they change. */
  private zonesDrawn: string | null = null;
  /**
   * Draws the modules again from the state, unless a label is being written or a knob is in the hand. Why: on each
   * change of shape.
   */
  private render(): void {
    if (tapeBusy(this.element)) return;
    if (this.dragging) return; // the knob in the hand keeps its element
    if (this.element.querySelector('.mtape-in') === document.activeElement && document.activeElement) return; // a label being written
    this.zonesDrawn = zonesNow();
    // a turret's name or tape changed: its chain shows the new ~name (fed())
    const fedNow = LINES.map((turretNumber) => `${fed(turretNumber, 2)}|${fed(turretNumber, 3)}`).join('\n');
    if (fedNow !== this.fedDrawn) { this.fedDrawn = fedNow; this.chainRacks.forEach((chainRack) => chainRack.redraw()); }
    // the turrets' tapes into the SDP of their streams, when they change (and again when the Tap comes back)
    if (coms.online) { const tapesJson = JSON.stringify(turretSdpTapes()); if (tapesJson !== this.sdpTapes) { this.sdpTapes = tapesJson; coms.tapes(JSON.parse(tapesJson)); } } else this.sdpTapes = '';
    const state = coms.state;
    const talkSide = onPanel(intercomKeys(panelHtml({ id: 'M451' }, M451_PANEL, {
      op_talk: state.op_talk, prod_talk: state.prod_talk, slate: state.slate, threshold_db: state.threshold_db, level_db: state.level_db,
      ...Object.fromEntries(BUSES.map((bus) => [`to_${bus}`, coms.crosspoint('TALK', bus).on])),
      to_ALL: BUSES.every((bus) => coms.crosspoint('TALK', bus).on),
    })), M451_EXTRA);
    // a line's face: the M7887 in the rack (LINE n; its own model no., not the console's M494: user, 2026-12-10:
    // "those rack mounted ones need a unique name"), or the M7880 (five wide, everything twice the size; `PNL n`, its own
    // endpoint) alone or in PANELS. Both keep the module id M494.<n> (its address, …/M494.<n>, its POP OUT, its tab);
    // the M7880's keys are M7880.<n> (they work `PNL n`'s crosspoints)
    const lineFace = (lineNumber: number, wide: boolean) => {
      const kind: Kind = wide ? 'PNL' : 'LINE', endpoint = `${kind}${lineNumber}`;
      faceWidth = wide ? WIDE_WIDTH : MODULE_WIDTH;
      const keyStates: Record<string, number | boolean> = {
        talk: coms.crosspoint('TALK', endpoint).on, cue: coms.crosspoint('PROGRAM', endpoint).on, party: coms.crosspoint(endpoint, 'PARTY').on,
        talk_db: coms.crosspoint('TALK', endpoint).db, cue_db: coms.crosspoint('PROGRAM', endpoint).db,
        ...Object.fromEntries(LINES.filter((other) => other !== lineNumber).flatMap((other) => [[`to_${kind}${other}`, coms.crosspoint(endpoint, `${kind}${other}`).on], [`from_${kind}${other}`, coms.crosspoint(`${kind}${other}`, endpoint).on]])),
        talk_all: others(kind, lineNumber).every((other) => coms.crosspoint(endpoint, other).on), listen_all: others(kind, lineNumber).every((other) => coms.crosspoint(other, endpoint).on),
        // the keys assigned to other targets (web/keys.ts): their lamps
        ...Object.fromEntries(keyTargets(endpoint).filter((target) => target !== 'ALL').flatMap((target) => [[`to_${target}`, coms.crosspoint(endpoint, target).on], [`from_${target}`, coms.crosspoint(target, endpoint).on]])),
      };
      // the M7880 has no RECEIVERS drawer: the inputs are picked at the CUE screen and the `RX` lamp
      const out = this.slot(wide ? '' : this.pick(`line${lineNumber}` as ReceiverSlot, `LINE ${lineNumber} RX`) + `<div class="ir-tx" title="transmits ${escapeMarkup(state.flows[endpoint] ?? '')}">${escapeMarkup(state.flows[endpoint] ?? '')}</div>`,
        `M494.${lineNumber}`, wide ? 'M7880' : 'M7887', wide ? `Panel ${lineNumber}` : `Coms Line ${lineNumber}`,
        onPanel(intercomKeys(panelHtml({ id: `${wide ? 'M7880' : 'M494'}.${lineNumber}` }, (wide ? widePanel(lineNumber) : lineModulePanel(lineNumber)), {
          ...keyStates, ...(wide ? {} : pageLamps(lineNumber, keyStates)),
        }), (key) => key.startsWith('from_') || key === 'talk' || key === 'listen_all'), wide ? widePanelExtra(lineNumber) : lineModuleExtra(lineNumber)), wide ? WIDE : 1);
      faceWidth = MODULE_WIDTH;
      return wide ? out.replace('class="wbs-mod ir-mod coms-mod"', 'class="wbs-mod ir-mod coms-mod coms-wide"') : out;
    };
    const lines = LINES.map((lineNumber) => lineFace(lineNumber, PANEL === `M494.${lineNumber}`));
    // the M7888 SUPER PANEL (user, 2026-12-13): eight key modules and the global one of the user's line; the
    // M7887s on a tab of their own, MODULAR PANEL
    // each super panel (two, user 2026-12-13): eight key modules and the global one of its user's line
    const superOf = (superPanel: number) => {
      const superLineNumber = superLine(superPanel), superEndpoint = `LINE${superLineNumber}`;
      const superKeyStates: Record<string, number | boolean> = {
        talk: coms.crosspoint('TALK', superEndpoint).on, cue: coms.crosspoint('PROGRAM', superEndpoint).on, party: coms.crosspoint(superEndpoint, 'PARTY').on, ndi: onNdi(superLineNumber),
        talk_db: coms.crosspoint('TALK', superEndpoint).db, cue_db: coms.crosspoint('PROGRAM', superEndpoint).db,
        ...Object.fromEntries(LINES.filter((other) => other !== superLineNumber).flatMap((other) => [[`to_LINE${other}`, coms.crosspoint(superEndpoint, `LINE${other}`).on], [`from_LINE${other}`, coms.crosspoint(`LINE${other}`, superEndpoint).on]])),
        talk_all: others('LINE', superLineNumber).every((other) => coms.crosspoint(superEndpoint, other).on), listen_all: others('LINE', superLineNumber).every((other) => coms.crosspoint(other, superEndpoint).on),
        ...Object.fromEntries(keyTargets(superEndpoint).filter((target) => target !== 'ALL').flatMap((target) => [[`to_${target}`, coms.crosspoint(superEndpoint, target).on], [`from_${target}`, coms.crosspoint(target, superEndpoint).on]])),
      };
      const keys = [...Array(SUPER_MODULES).keys()].map((keyModule) => this.slot('', `M7888.${superLineNumber}.${keyModule + 1}`, 'M7888', `Super${superPanel ? ' 2 ·' : ''} ${keyModule + 1}`,
        onPanel(intercomKeys(panelHtml({ id: `M7888.${superLineNumber}.${keyModule + 1}` }, keyExpansionKeys(superLineNumber, keyModule, superPanel), { ...superKeyStates, ...superLamps(superLineNumber, keyModule, superKeyStates, superPanel) }),
          (key) => key.startsWith('from_') || key === 'talk' || key === 'listen_all'), keyExpansionKeysExtra(superLineNumber, keyModule, superPanel))));
      // the M451 at the left of its keys, with the user's line on its face (user, 2026-12-16), and the log at the right
      const talkbackStrip = this.slot(this.pick(`line${superLineNumber}` as ReceiverSlot, `LINE ${superLineNumber} RX`) + `<div class="ir-tx" title="transmits ${escapeMarkup(state.flows[superEndpoint] ?? '')}">${escapeMarkup(state.flows[superEndpoint] ?? '')}</div>` + this.pick('op', 'OPERATOR MIC') + this.pick('prod', 'PRODUCER MIC'),
        superPanel ? `M451.${superPanel + 1}` : 'M451', 'M451', `Talkback · Line ${superLineNumber}`,
        joinPanels(talkSide, onPanel(intercomKeys(panelHtml({ id: `M7888.${superLineNumber}` }, talkbackLine(superLineNumber), superKeyStates)), talkbackLineExtra(superLineNumber, superPanel)), `M7888.${superLineNumber}`));
      const log = this.slot('', superPanel ? `ADR40.${superPanel + 1}` : 'ADR40', 'M5040R', 'Intercom ANC Receiver', onPanel(panelHtml({ id: 'ADR40' }, ANC_LOG_PANEL, {}), ancLogExtra()));
      return [talkbackStrip, ...keys, log];
    };
    const superRacks = PANEL ? [] : [...Array(SUPER_PANELS).keys()].map(superOf);
    const supers = superRacks[0] ?? [];
    // the second super panel: a rack page of its own after the first
    const super2 = (superRacks[1] ?? []).map((html, index) => (index ? html : html.replace('data-rack-units="1"', 'data-rack-units="1" data-rack-break="page"')));
    const modular = supers.length ? lines.map((html, index) => (index ? html : html.replace('data-rack-units="1"', 'data-rack-units="1" data-rack-break="page"'))) : lines;
    // PANELS (user, 2026-12-08: "each of these panels should be on the rack to start", "then a pop out button on the
    // panel"): every M7880 racked, on tabs of their own (the footer's PANELS lists them), each with its POP OUT key
    const panels = PANEL ? [] : LINES.map((lineNumber) => {
      const out = lineFace(lineNumber, true).replace(/<\/section><\/div>$/, `<button type="button" class="coms-popout coms-popout-face" data-coms-popout="M494.${lineNumber}" title="${escapeMarkup(`M7880 · PANEL ${lineNumber} alone in its own window, at its own address (…/M494.${lineNumber})`)}">POP OUT</button></section></div>`);
      return lineNumber === 1 ? out.replace('data-rack-units="5"', 'data-rack-units="5" data-rack-break="page"') : out;
    });
    const ifbs = IFBS.map((ifbNumber) => {
      const ifb = state.ifb[ifbNumber - 1];
      return this.slot(this.pick(`ifb${ifbNumber}` as ReceiverSlot, `IFB ${ifbNumber} PROGRAM`) + this.pick(`ret${ifbNumber}` as ReceiverSlot, `IFB ${ifbNumber} RETURN`) + `<div class="ir-tx" title="transmits ${escapeMarkup(ifb?.flow ?? '')}">${escapeMarkup(ifb?.flow ?? '')}</div>`,
        `IFB${ifbNumber}`, 'M7889', `Headphone IFB ${ifbNumber}`,
        onPanel(panelHtml({ id: `IFB${ifbNumber}` }, IFB_PANEL, { depth_db: ifb?.depth_db ?? -24 }), ifbOrder(ifbNumber)), 1, `IFB ${ifbNumber} Headphone Interrupt`);
    });
    // the router's own crosspoints (WebRouter .wr-matrix-btn: the same button, lamp and colours in every theme;
    // user, 2026-12-04: "a matrix that matches and includes the router"), the send level under a made one.
    // Every panel its own row and column (user, 2026-12-09: "the intercom matrix should be much larger"): 32 × 41, two
    // modules five wide (a whole rack), the rows split over them, each with every column, the columns grouped
    const groups = DESTINATION_GROUPS.map(([group, destinations]) => `<th scope="colgroup" colspan="${destinations.length}" aria-label="${group}" class="coms-grp" title="${escapeMarkup(group)}">${destinations.length > 1 ? group : ''}</th>`).join('');
    const head = DESTINATIONS.map((destination) => `<th scope="col" data-dst-head="${destination}"${GROUP_START.has(destination) ? ' class="coms-g0"' : ''} title="${escapeMarkup(nice(destination) + whatIs(destination))}"><span>${escapeMarkup(nice(destination))}</span><i class="coms-bar" data-dst-bar="${destination}"></i></th>`).join('');
    const row = (source: string) => `<tr class="${source in ROUTER_NAME ? 'coms-router' : ''}"><th scope="row" data-src-head="${source}" title="${escapeMarkup(source in ROUTER_NAME ? `the router's ${routerNo(source)} (${state.router?.[source] ?? ''})` : nice(source) + whatIs(source))}"><span>${source in ROUTER_NAME ? `<b>${routerNo(source)}</b> ${ROUTER_NAME[source]}` : escapeMarkup(nice(source))}</span><i class="coms-bar" data-src-bar="${source}"></i></th>${DESTINATIONS.map((destination) => {
      const groupStart = GROUP_START.has(destination) ? ' coms-g0' : '';
      if (source === destination) return `<td class="wr-td-crosspoint coms-xp-none${groupStart}"></td>`;
      const crosspoint = coms.crosspoint(source, destination);
      const name = (endpoint: string) => ROUTER_NAME[endpoint] ?? nice(endpoint);
      return `<td class="wr-td-crosspoint${groupStart}"><button type="button" class="wr-matrix-btn coms-xp${crosspoint.on ? ' connected' : ''}" data-xp data-src="${source}" data-dst="${destination}" aria-pressed="${crosspoint.on}" aria-label="${escapeMarkup(`${name(source)} to ${nice(destination)}`)}" title="${escapeMarkup(`${name(source)} → ${nice(destination)}${whatIs(destination)} · ${decibelsText(crosspoint.db)} dB`)}" data-db="${crosspoint.on && crosspoint.db ? decibelsText(crosspoint.db) : ''}"><span class="wr-matrix-led"></span></button></td>`;
    }).join('')}</tr>`;
    const section = (title: string) => `<tr class="coms-sect"><th colspan="${DESTINATIONS.length + 1}">${title}</th></tr>`;
    const rowsOf = (part: (typeof SOURCE_GROUPS)[number][]) => part.map(([title, sources]) => (title ? section(title) : '') + sources.map(row).join('')).join('');
    const table = (part: (typeof SOURCE_GROUPS)[number][], what: string) =>
      `<table class="coms-matrix" aria-label="${escapeMarkup(`INTERCOM crosspoints, ${what}: sources down, destinations across`)}"><thead><tr class="coms-grps"><th></th>${groups}</tr><tr><th></th>${head}</tr></thead><tbody>${rowsOf(part)}</tbody></table>`;
    const matrix = this.slot(this.pick('program', 'PROGRAM (CUE)') + `<div class="ir-tx${state.error ? ' ir-tx-err' : ''}" title="${escapeMarkup(state.error)}">${escapeMarkup(state.error)}</div>`,
      'MATRIX', 'M712M', 'Talk Matrix · Lines · Panels', table(SOURCE_GROUPS.slice(0, 3), 'the M451, the program, the lines and the panels'), 5, 'MATRIX Talk Crosspoints · Lines · Panels');
    // the second half: the turrets and the router; the way back to the panels on it (user, 2026-12-06: "panels button
    // should be on this panel on the right")
    const matrix2 = this.slot('', 'MATRIX2', 'M712M', 'Talk Matrix · Turrets · Router',
      table(SOURCE_GROUPS.slice(3), 'the turrets and the router')
      + '<button type="button" class="wbs-key coms-jump-key coms-jump-mini" data-coms-jump="1" title="Back to the Panels">← PANELS</button>', 5, 'MATRIX Talk Crosspoints · Turrets · Router');
    // the IFBs: into the Monitoring rack's bay as they are (their element is display: contents)
    // the last panel of the lines jumps to the MATRIX on the next tab, and the MATRIX has one back (user, 2026-12-05:
    // "the last panel on the intercom should be a jump to the matrix and the matrix needs a jump back to the panels")
    const jump = (to: number, model: string, does: string, key: string) => `<div class="ir-slot coms-slot coms-jump" data-rack-units="1">
      <section class="wbs-mod ir-mod coms-mod" aria-label="${escapeMarkup(`${model} ${does}`)}" title="${escapeMarkup(does)}">
        <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>${escapeMarkup(model)}</span></div>
        <div class="wbs-mod-does">${escapeMarkup(does)}</div>
        <div class="wbs-mod-grp ir-panel-grp"><button type="button" class="wbs-key coms-jump-key" data-coms-jump="${to}" title="${escapeMarkup(does)}">${key}</button></div>
      </section></div>`;
    const tests = [0, 1].map((testModule) => this.slot('', `TVU${testModule + 1}`, 'M405F', 'Test Meters', onPanel(panelHtml({ id: `TVU${testModule + 1}` }, testPanel(testModule), {}), testExtra(testModule)), 1, 'VU Test Meters'));
    // MICROCOM III: the assignment software's screen, four modules wide (an 80 × 25 screen is 1.6 : 1)
    // (a fifth module where its row has one free: the screen as big as the 3U height allows, rack-ratio.ts)
    const mc3 = `<div class="ir-slot coms-slot coms-mc3" data-rack-units="4" data-rack-grow="5">
      <section class="wbs-mod ir-mod coms-mod" data-coms="MC3" aria-label="MICROCOM III Assignment Software" title="MicroCOM III: the intercom matrix's assignment software (click the screen to type; Alt+1 … Alt+0 = F1 … F10)">
        <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M7003</span></div>
        <div class="wbs-mod-does">MICROCOM III</div>
        <div class="wbs-mod-grp mc3-mcr" data-title="MASTER CONTROL">${venuePickerHtml()}</div>
        <div class="wbs-mod-grp ir-panel-grp mc3-face"><div class="mc3-crt"><div class="mc3-glass" data-mc3></div></div></div>
      </section></div>`;
    const stations = LINES.map((turretNumber) => {
      const turret = state.stn[turretNumber - 1]!;
      faceWidth = TURRET_WIDTH;
      const out = this.slot(PANEL ? '' : this.pick(`stn${turretNumber}` as ReceiverSlot, `ANNOUNCER ${turretNumber} MIC`) + `<div class="ir-tx" title="hears ${escapeMarkup(turret.flow)}">${escapeMarkup(turret.flow)}</div>`,
        `M7886.${turretNumber}`, 'M7886', `Announcer ${turretNumber}`,
        onPanel(intercomKeys(panelHtml({ id: `M7886.${turretNumber}` }, TURRET_PANEL, {
          mic_on: turret.mic, mic_off: !turret.mic, talkback: turret.talkback, spk_db: turret.spk_db, hs_l_db: turret.hs_l_db, hs_r_db: turret.hs_r_db, dim_db: turret.dim_db ?? -20,
        })), turretExtra(turretNumber)), 4);
      faceWidth = MODULE_WIDTH;
      // the TALLY beside it (M755): its big lamp and FLICK
      const tally = PANEL ? '' : this.slot('', `M755.${turretNumber}`, 'M755', `Tally ${turretNumber}`, onPanel(intercomKeys(panelHtml({ id: `M755.${turretNumber}` }, TALLY_PANEL, { flick: false })), tallyExtra(turretNumber)));
      // the stations start a tab of their own, each a rack of its own: the turret, its TALLY, then its microphone's chain
      return (out.replace('data-rack-units="4"', `data-rack-units="4" data-rack-break="${turretNumber === 1 ? 'page' : 'rack'}"`)
        .replace('class="wbs-mod ir-mod coms-mod"', 'class="wbs-mod ir-mod coms-mod coms-stn"') + tally);
    });
    // each turret then its chain (its own element, put in after the mount)
    const turrets = stations.flatMap((html, index) => (this.chains[index] ? [html, `<div class="coms-chain" data-coms-chain="${index + 1}"></div>`, c303Html(`stn${index + 1}`, names[`STN${index + 1}`] ?? '')] : [html]));
    // the captioners of the panels and of the lines: a tab, a bucket each
    const captions = (['PNL', 'LINE'] as const).flatMap((kind) => LINES.map((lineNumber) => c303Html(`${kind.toLowerCase()}${lineNumber}`, names[`${kind}${lineNumber}`] ?? '', lineNumber === 1 ? (kind === 'PNL' ? 'page' : 'rack') : '')));
    // a lone panel at its own address: only that module
    if (PANEL && this.options.part !== 'ifb') {
      this.mount([...lines.filter((_, index) => `M494.${LINES[index]}` === PANEL), ...stations.filter((_, index) => `M7886.${LINES[index]}` === PANEL)]);
      return;
    }
    this.mount(this.options.part === 'ifb' ? ifbs : [
      // the M451, its eight key modules and the M5040R (the way to the MATRIX is on it); a panel alone: the M451 and the way
      ...(supers.length ? supers : [this.slot(this.pick('op', 'OPERATOR MIC') + this.pick('prod', 'PRODUCER MIC'), 'M451', 'M451', 'Talkback', talkSide), jump(2, 'MATRIX', 'To the Talk Crosspoints', 'MATRIX<br>→')]),
      // the MATRIX a rack of its own (two halves, five wide each), its way back on its right half
      ...super2, matrix, matrix2, ...tests, mc3, ...turrets, ...panels, ...modular, ...captions]);
    // the chains' own elements in their places (a new bay came with empty stand-ins)
    // patchRack keeps a chain in its place: it is marked as drawn from the stand-in's HTML (HyperText Markup Language) (rack-patch.ts markDrawn).
    this.element.querySelectorAll<HTMLElement>('.coms-chain').forEach((standIn) => {
      const chain = this.chains[+standIn.dataset.comsChain! - 1];
      if (chain && standIn !== chain) { markDrawn(chain, standIn.outerHTML); standIn.replaceWith(chain); }
    });
    const glass = this.element.querySelector<HTMLElement>('[data-mc3]');
    if (glass) mountMc3(glass);
    const venue = this.element.querySelector<HTMLSelectElement>('[data-mc3-venue]');
    if (venue && !venue.dataset.wired) {
      venue.dataset.wired = '1';
      venue.addEventListener('change', () => { void setMasterControlVenue(Number(venue.value)).then((said) => console.info(`[microcom] ${said}`)); });
    }
  }

  /** The HTML of the rack at the last mount. Why: mount() does nothing when it is the same. */
  private built = '';
  /**
   * Puts the modules up with patchRack (src/modules/rack-patch.ts): a module whose values changed is updated in
   * place, a changed module is swapped, the others stay.
   *
   * Why: the user asked for it (user, 2026-12-05: "every time I click a button on the intercom the intercom matrix
   * pops in and redraws itself"). A whole new bay came in without the rack's .rack-spill (the MATRIX on the next
   * tab) and showed until the rack fitted again. #43: one lamp or label changed, and before, its whole module was
   * built again.
   */
  private mount(parts: string[]): void {
    const isIfb = this.options.part === 'ifb';
    const html = isIfb ? parts.join('') : `<div class="wbs-bay ir-bay coms-bay">${parts.join('')}</div>`;
    // The same rack as the last time (most polls): parse nothing.
    if (html === this.built && (isIfb ? this.element.firstElementChild : this.element.querySelector(':scope > .coms-bay'))) return;
    this.built = html;
    if (!patchRack(this.element, html)) return;
    this.paintTargets = null; // paint() finds its lamps and bars again.
    ancPanels.paint(this.element); // a face drawn new has a dark message screen
    ancLog.paint(this.element);
    paintCaptions(this.element);
    this.drawn = null; // Paint the lamps again.
  }

  /** Handles a click on a key, a crosspoint, a screw or a jump. Why: the keys and the matrix. */
  private click(clickEvent: Event): void {
    if (receiverScrewClick(clickEvent)) return;
    // the super panel's LINE screen: the next line is the user's
    const superScreen = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-super]');
    if (superScreen) { stepSuperLine(+(superScreen.dataset.comsSuper || 0)); this.render(); return; }
    const jump = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-jump]');
    if (jump) {
      // the INTERCOM's tab by the address (lower-unit-switcher.ts: #coms, #coms-2; the skin after the /)
      const skin = location.hash.slice(1).split('/')[1];
      const page = +jump.dataset.comsJump!;
      // the rack it is in turns its tab, top or bottom (user, 2026-12-06: "in `APK` mode, matrix and panels toggles
      // should
      // work on the top rack or bottom rack"): the switcher takes it when the view is on a rack of its own
      const pageEvent = new CustomEvent('xtm-view-page', { cancelable: true, detail: { view: 'coms', page: page - 1 } });
      if (!window.dispatchEvent(pageEvent)) return;
      location.hash = `coms${page > 1 ? `-${page}` : ''}${skin ? `/${skin}` : ''}`;
      return;
    }
    const crosspoint = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-xp]');
    if (crosspoint) { coms.set({ xp: { src: crosspoint.dataset.src!, dst: crosspoint.dataset.dst!, on: !coms.crosspoint(crosspoint.dataset.src!, crosspoint.dataset.dst!).on } }); this.render(); return; }
    const keyButton = (clickEvent.target as HTMLElement).closest<HTMLElement>('button[data-ir-mod]');
    if (!keyButton) return;
    const moduleId = keyButton.dataset.irMod!, key = keyButton.dataset.irKey!, state = coms.state;
    if (moduleId === 'M451') {
      if (key === 'op_talk' || key === 'prod_talk' || key === 'slate') coms.set({ [key]: !state[key] });
      else if (key === 'to_ALL') coms.set({ all: !BUSES.every((bus) => coms.crosspoint('TALK', bus).on) });
      else if (key.startsWith('to_')) { const destination = key.slice(3); coms.set({ xp: { src: 'TALK', dst: destination, on: !coms.crosspoint('TALK', destination).on } }); }
    } else if (moduleId.startsWith('M7886.')) {
      const turretNumber = +moduleId.slice(6);
      if (key === 'mic_on' || key === 'mic_off') coms.set({ stn: { n: turretNumber, mic: key === 'mic_on' } });
      // TALKBACK is momentary: a pointer holds it (drag()), the keyboard while Space / Enter is down (the keydown
      // below)
    } else if (moduleId.startsWith('M755.')) {
      // FLICK from the keyboard (a pointer flicks on pointerdown, drag())
      if (key === 'flick' && (clickEvent as MouseEvent).detail === 0) { const turretNumber = +moduleId.slice(5); coms.set({ stn: { n: turretNumber, flick: true } }); coms.set({ stn: { n: turretNumber, flick: false } }); }
      if (key === 'flick' && (clickEvent as MouseEvent).detail === 0 && coms.state.stn[+moduleId.slice(5) - 1]?.flick === undefined) flick(keyButton.closest('.coms-mod')?.querySelector<HTMLElement>('.coms-tally') ?? null);
      return;
    } else if (/^(M494|M7880|M7888)\./.test(moduleId)) {
      // the M494's (M7887) and M7888's keys on LINE n, the M7880's on `PNL n`
      const kind: Kind = moduleId.startsWith('M7880.') ? 'PNL' : 'LINE', endpoint = `${kind}${moduleId.split('.')[1]}`;
      // BACK / NEXT: the page of keys (no TAP needed); the M7888's two groups
      if ((key === 'page_back' || key === 'page_next') && /^M7888\.\d+\.\d+$/.test(moduleId)) { const [, lineText, moduleText] = moduleId.split('.'), keyModule = +moduleText! - 1, superPanel = superPanelOfLine(+lineText!); setKeyPage(`${superPrefix(superPanel)}${keyModule + 1}`, (superGroup(keyModule, superPanel) + 1) % SUPER_GROUPS); }
      else if (key.startsWith('none_')) { /* an empty cell: its keys do nothing until assigned */ }
      else if (key === 'page_back' || key === 'page_next') setKeyPage(endpoint, pageStep(keyPage(endpoint), key === 'page_next' ? 1 : -1));
      else if (key === 'talk') coms.set({ xp: { src: 'TALK', dst: endpoint, on: !coms.crosspoint('TALK', endpoint).on } });
      else if (key === 'cue') coms.set({ xp: { src: 'PROGRAM', dst: endpoint, on: !coms.crosspoint('PROGRAM', endpoint).on } });
      // NDI: the NDI LINE preset on or off; the Tap sets both sides (`NDI TX` n and the line's receiver `NDI RX` n)
      else if (key === 'ndi') { const lineNumber = +moduleId.split('.')[1]!; coms.set({ ndi_line: { n: lineNumber, on: !onNdi(lineNumber) } }); }
      else if (key === 'party') coms.set({ xp: { src: endpoint, dst: 'PARTY', on: !coms.crosspoint(endpoint, 'PARTY').on } });
      else if (key === 'talk_all' || key === 'listen_all') {
        // every other line, one crosspoint each: all on unless all are on already
        const panelNumber = +endpoint.slice(kind.length), pair = (other: string): [string, string] => (key === 'talk_all' ? [endpoint, other] : [other, endpoint]);
        const on = !others(kind, panelNumber).every((other) => coms.crosspoint(...pair(other)).on);
        for (const otherPanel of others(kind, panelNumber)) { const [source, destination] = pair(otherPanel); coms.set({ xp: { src: source, dst: destination, on } }); }
      }
      else if (key.startsWith('to_')) { const target = key.slice(3); coms.set({ xp: { src: endpoint, dst: target, on: !coms.crosspoint(endpoint, target).on } }); }
      else if (key.startsWith('from_')) { const source = key.slice(5); coms.set({ xp: { src: source, dst: endpoint, on: !coms.crosspoint(source, endpoint).on } }); }
    }
    this.render();
  }

  /** Changes the level of a crosspoint by `change` decibels (and sets it on). Why: the wheel on the matrix. */
  private nudge(crosspoint: HTMLElement, change: number): void {
    const current = coms.crosspoint(crosspoint.dataset.src!, crosspoint.dataset.dst!);
    const decibels = Math.max(-60, Math.min(10, Math.round((current.db + change) * 2) / 2));
    coms.set({ xp: { src: crosspoint.dataset.src!, dst: crosspoint.dataset.dst!, db: decibels, on: true } });
    crosspoint.dataset.db = decibels ? decibelsText(decibels) : '';
    crosspoint.classList.add('connected');
  }

  /** Turns a knob to `position` (0 … 1) and sends the value in 0.5 decibel steps. Why: drag and wheel on a knob. */
  private turn(knob: HTMLElement, position: number): void {
    const control = knobOf(knob.dataset.irMod!, knob.dataset.irKey!);
    if (!control) return;
    const value = Math.round(fromT(control.panelKnob, Math.max(0, Math.min(1, position))) * 2) / 2;
    if (value === control.get()) return;
    control.set(value);
    knob.querySelectorAll('.ir-rot').forEach((rotor) => rotor.setAttribute('transform', `rotate(${(-150 + 300 * toT(control.panelKnob, value)).toFixed(1)})`));
    knob.title = `${control.panelKnob.label} ${decibelsText(value)} dB`;
  }

  /**
   * Handles a pointer down: FLICK, TALKBACK and other held keys, and the drag of a knob or of a crosspoint's level.
   * Why: the keys that are held and the knobs.
   */
  private drag(pointerEvent: PointerEvent): void {
    // a TALLY's FLICK: the lamp blinks while held, on each console (without a TAP, or with an older one, only here)
    const flickKey = (pointerEvent.target as HTMLElement).closest<HTMLElement>('button[data-ir-key="flick"][data-ir-mod^="M755."]');
    if (flickKey) {
      flickKey.classList.add('active');
      flickKey.setPointerCapture(pointerEvent.pointerId);
      if (coms.online && coms.state.stn[+flickKey.dataset.irMod!.slice(5) - 1]?.flick !== undefined) {
        const turretNumber = +flickKey.dataset.irMod!.slice(5);
        coms.set({ stn: { n: turretNumber, flick: true } });
        const up = () => { flickKey.classList.remove('active'); coms.set({ stn: { n: turretNumber, flick: false } }); };
        flickKey.addEventListener('pointerup', up, { once: true });
        flickKey.addEventListener('pointercancel', up, { once: true });
        return;
      }
      flick(flickKey.closest('.coms-mod')?.querySelector<HTMLElement>('.coms-tally') ?? null, new Promise((done) => {
        const up = () => { flickKey.classList.remove('active'); done(); };
        flickKey.addEventListener('pointerup', up, { once: true });
        flickKey.addEventListener('pointercancel', up, { once: true });
      }));
      return;
    }
    if (!coms.online) return;
    // a station's TALKBACK is momentary (user, 2026-12-12: "talkback is not latching, momentary"; it latched from
    // 2026-12-10): open while held, shut when let go
    const talkbackButton = (pointerEvent.target as HTMLElement).closest<HTMLElement>('button[data-ir-key="talkback"][data-ir-mod^="M7886."]');
    if (talkbackButton) {
      const turretNumber = +talkbackButton.dataset.irMod!.slice(6);
      talkbackButton.setPointerCapture(pointerEvent.pointerId);
      coms.set({ stn: { n: turretNumber, talkback: true } });
      talkbackButton.classList.add('active');
      const up = () => { coms.set({ stn: { n: turretNumber, talkback: false } }); talkbackButton.classList.remove('active'); };
      talkbackButton.addEventListener('pointerup', up, { once: true });
      talkbackButton.addEventListener('pointercancel', up, { once: true });
      return;
    }
    const crosspoint = (pointerEvent.target as HTMLElement).closest<HTMLElement>('[data-xp]');
    const knob = (pointerEvent.target as HTMLElement).closest<HTMLElement>('.ir-knob[data-ir-mod]');
    const control = !crosspoint && knob ? knobOf(knob.dataset.irMod!, knob.dataset.irKey!) : null;
    if (knob && control) {
      // The drag law (src/modules/knob-drag.ts): up / down, 200 pixels for the sweep; a tap changes nothing.
      knobDragT(pointerEvent, knob, control.panelKnob, toT(control.panelKnob, control.get()), (position) => { this.dragging = true; this.turn(knob, position); }, (moved) => { this.dragging = false; if (moved) this.render(); });
      return;
    }
    const target = crosspoint;
    if (!target) return;
    const startTop = pointerEvent.clientY;
    let moved = false;
    const start = coms.crosspoint(crosspoint!.dataset.src!, crosspoint!.dataset.dst!).db;
    let last = start;
    const move = (moveEvent: PointerEvent) => {
      if (!moved && Math.abs(startTop - moveEvent.clientY) < 3) return;
      if (!moved) { moved = true; this.dragging = true; target.setPointerCapture(pointerEvent.pointerId); }
      const level = start + (startTop - moveEvent.clientY) / 4; if (Math.abs(level - last) >= 0.5) { this.nudge(crosspoint!, level - coms.crosspoint(crosspoint!.dataset.src!, crosspoint!.dataset.dst!).db); last = level; }
    };
    const up = () => {
      target.removeEventListener('pointermove', move);
      if (moved) {
        // a drag is not a click: swallow the click that follows it
        target.addEventListener('click', (clickEvent) => clickEvent.stopPropagation(), { once: true, capture: true });
        this.dragging = false;
        this.render();
      }
    };
    target.addEventListener('pointermove', move);
    target.addEventListener('pointerup', up, { once: true });
    target.addEventListener('pointercancel', up, { once: true });
  }

  /** Handles the wheel on a knob or a crosspoint. Why: a fine change of level. */
  private wheel(wheelEvent: WheelEvent): void {
    if (!coms.online) return;
    const crosspoint = (wheelEvent.target as HTMLElement).closest<HTMLElement>('[data-xp]');
    const knob = (wheelEvent.target as HTMLElement).closest<HTMLElement>('.ir-knob[data-ir-mod]');
    if (!crosspoint && !knob) return;
    wheelEvent.preventDefault();
    if (crosspoint) { this.nudge(crosspoint, wheelEvent.deltaY < 0 ? 1 : -1); return; }
    const control = knobOf(knob!.dataset.irMod!, knob!.dataset.irKey!);
    const step = control ? wheelT(wheelEvent, control.panelKnob) : 0;
    if (control && step) this.turn(knob!, toT(control.panelKnob, control.get()) + step);
  }

  /** Paints the lamps and the bars each frame that the tab shows. Why: the meters and keys follow the Tap. */
  private paint(): void {
    const state = coms.state, online = coms.online;
    const hot = (decibels: number | undefined) => (decibels ?? -120) > -50;
    const lamps: Record<string, Record<string, boolean>> = {
      M451: { op: state.op_talk, prod: state.prod_talk, slate: state.slate, gr: state.gr_db > 0.5 },
      ...Object.fromEntries(IFBS.map((ifbNumber) => [`IFB${ifbNumber}`, { keyed: !!state.ifb[ifbNumber - 1]?.keyed, ret: hot(state.ifb[ifbNumber - 1]?.ret_dbfs) }])),
    };
    for (const lineNumber of LINES) {
      for (const [moduleId, endpoint] of [[`M494.${lineNumber}`, `LINE${lineNumber}`], [`M7888.${lineNumber}`, `LINE${lineNumber}`], [`M7880.${lineNumber}`, `PNL${lineNumber}`]]) {
        lamps[moduleId!] = { talk: coms.crosspoint('TALK', endpoint!).on, cue: coms.crosspoint('PROGRAM', endpoint!).on, party: coms.crosspoint(endpoint!, 'PARTY').on, rx: hot(state.src_dbfs[endpoint!]), tx: hot(state.dst_dbfs[endpoint!]), ndi: onNdi(lineNumber) };
      }
      // a turret's `RX`: its microphone heard (open and talking)
      lamps[`M7886.${lineNumber}`] = { rx: hot(state.src_dbfs[`STN${lineNumber}`]) };
      // its TALLY: red while the microphone is on or its voice is on program over NDI (stn.program, NDI.WBSps.ca#4), yellow
      // while TALKBACK is held
      lamps[`M755.${lineNumber}`] = { mic: !!state.stn[lineNumber - 1]?.mic || !!state.stn[lineNumber - 1]?.program, tb: !!state.stn[lineNumber - 1]?.talkback };
    }
    for (const ifbNumber of IFBS) for (let place = 0; place < IFB_ORDER; place++) lamps[`IFB${ifbNumber}`][`open${place}`] = !!state.ifb[ifbNumber - 1]?.open?.[place];
    const targets = this.findPaintTargets();
    // a lamp is written only when it turns on or off (most sit still from poll to poll)
    for (const { element, moduleId, key } of targets.lamps) {
      const lit = online && !!lamps[moduleId]?.[key];
      if (element.classList.contains('lit') !== lit) element.classList.toggle('lit', lit);
    }
    // FLICK: the Tap says which lamps blink. The blink keeps to the wall clock, so each window blinks at the same time.
    for (const { element, turretNumber } of targets.tallies) {
      const flickOn = state.stn[turretNumber - 1]?.flick;
      if (flickOn === undefined || !online || element.classList.contains('coms-flick') === flickOn) continue;
      if (flickOn) element.style.animationDelay = `${-(Date.now() % 300)}ms`;
      element.classList.toggle('coms-flick', flickOn);
    }
    const bar = (element: HTMLElement, decibels: number | undefined) => putVar(element, '--h', `${Math.max(0, Math.min(100, (((decibels ?? -120) + 60) / 60) * 100)).toFixed(0)}%`);
    for (const { element, key } of targets.sources) bar(element, state.src_dbfs[key]);
    for (const { element, key } of targets.destinations) bar(element, state.dst_dbfs[key]);
  }

  /**
   * The lamps and bars that paint() writes, found once for each mount (not ten times a second), and cleared when a
   * module is swapped. Why: speed.
   */
  private paintTargets: { tallies: { element: HTMLElement; turretNumber: number }[]; lamps: { element: HTMLElement; moduleId: string; key: string }[]; sources: { element: HTMLElement; key: string }[]; destinations: { element: HTMLElement; key: string }[] } | null = null;
  /** Finds the lamps and bars that paint() writes. Why: `paintTargets`. */
  private findPaintTargets(): NonNullable<ComsView['paintTargets']> {
    if (this.paintTargets && this.paintTargets.lamps.every((lamp) => lamp.element.isConnected)) return this.paintTargets;
    const lamps: { element: HTMLElement; moduleId: string; key: string }[] = [];
    // an M7880 (module id M494.<n>, wide) lights by `PNL n`: its lamps under M7880.<n>
    this.element.querySelectorAll<HTMLElement>('[data-coms]').forEach((module) => {
      const moduleId = module.classList.contains('coms-wide') ? module.dataset.coms!.replace(/^M494\./, 'M7880.') : module.dataset.coms!;
      module.querySelectorAll<HTMLElement>('[data-ir-lamp]').forEach((lampElement) => lamps.push({ element: lampElement, moduleId: lampElement.closest<HTMLElement>('[data-coms-lamps]')?.dataset.comsLamps ?? moduleId, key: lampElement.dataset.irLamp! }));
    });
    const bars = (selector: string, dataKey: 'srcBar' | 'dstBar') => Array.from(this.element.querySelectorAll<HTMLElement>(selector), (barElement) => ({ element: barElement, key: barElement.dataset[dataKey]! }));
    const tallies = Array.from(this.element.querySelectorAll<HTMLElement>('[data-coms^="M755."] .coms-tally'), (tallyElement) => ({ element: tallyElement, turretNumber: +tallyElement.closest<HTMLElement>('[data-coms]')!.dataset.coms!.slice(5) }));
    return (this.paintTargets = { tallies, lamps, sources: bars('[data-src-bar]', 'srcBar'), destinations: bars('[data-dst-bar]', 'dstBar') });
  }

  /**
   * Gives what a COMS control is on the Audio Tap, for the card that a resting pointer opens (src/app/api-hover.ts).
   * Why: each control shows its API.
   */
  private apiOf(element: Element): ApiTarget | null {
    if (!this.element.contains(element) || onChain(element)) return null;
    const hovered = element as HTMLElement;
    const captionsTarget = captionsApiOf(hovered);
    if (captionsTarget) return captionsTarget;
    const moduleElement = hovered.closest<HTMLElement>('[data-coms]') ?? hovered.closest('.ir-slot')?.querySelector<HTMLElement>('[data-coms]');
    const module = moduleElement?.getAttribute('aria-label') ?? 'INTERCOM';
    const does = 'Ward-Beck INTERCOM: talk buses TB 1–4, lines (M7887) 1–8, panels (M7880) 1–8, turrets (M7886) 1–8, the party bus, eight IFBs and AUX 1–4, every one an MXL flow (wbs-coms-…)';
    const read = (field: string) => `/api/coms → ${field}`;
    const post = (control: string, value: string, range: string, body: Record<string, unknown>, readField: string): ApiTarget =>
      ({ module, does, control, value, range, method: 'POST', path: '/api/coms', body, read: read(readField) });
    if (hovered.matches('[data-xp]')) {
      const crosspoint = coms.crosspoint(hovered.dataset.src!, hovered.dataset.dst!);
      return post(`${nice(hovered.dataset.src!)} → ${nice(hovered.dataset.dst!)}`, crosspoint.on ? `on, ${decibelsText(crosspoint.db)} dB` : 'off', 'on: true | false · db: −60 … +10',
        { xp: { src: hovered.dataset.src, dst: hovered.dataset.dst, on: !crosspoint.on, db: crosspoint.db } }, `xp["${hovered.dataset.src}>${hovered.dataset.dst}"]`);
    }
    if (hovered.matches('select[data-coms-rx]')) {
      const slot = hovered.dataset.comsRx!;
      return post(`${slot} receiver`, coms.state.rx[slot as ReceiverSlot]?.label || 'nothing', 'any MXL flow: GET /api/racks/flows', { rx: { [slot]: (hovered as HTMLSelectElement).value || '<flow id>' } }, `rx.${slot}`);
    }
    const moduleId = hovered.dataset.irMod, key = hovered.dataset.irKey;
    if (!moduleId || !key) return null;
    const knobFound = knobOf(moduleId, key);
    if (knobFound) {
      const body = moduleId === 'M451' ? { [key]: knobFound.get() } : moduleId.startsWith('M7886.') ? { stn: { n: +moduleId.slice(6), [key]: knobFound.get() } } : moduleId.startsWith('IFB') ? { ifb: { n: +moduleId.slice(3), depth_db: knobFound.get() } }
        : { xp: { src: key === 'talk_db' ? 'TALK' : 'PROGRAM', dst: `${moduleId.startsWith('M7880.') ? 'PNL' : 'LINE'}${moduleId.split('.')[1]}`, db: knobFound.get() } };
      return post(knobFound.panelKnob.label, `${decibelsText(knobFound.get())} dB`, `${knobFound.panelKnob.min} … ${knobFound.panelKnob.max} dB`, body, moduleId === 'M451' ? key : moduleId.startsWith('M7886.') ? `stn[${+moduleId.slice(6) - 1}].${key}` : moduleId.startsWith('IFB') ? `ifb[${+moduleId.slice(3) - 1}].depth_db` : 'xp');
    }
    if (moduleId === 'M451') {
      if (key === 'to_ALL') return post('ALL', String(BUSES.every((bus) => coms.crosspoint('TALK', bus).on)), 'true | false: TALK to TB 1–4 and PARTY', { all: true }, 'xp["TALK>…"]');
      if (key.startsWith('to_')) { const bus = key.slice(3); return post(`TALK to ${nice(bus)}`, String(coms.crosspoint('TALK', bus).on), 'true | false', { xp: { src: 'TALK', dst: bus, on: !coms.crosspoint('TALK', bus).on } }, `xp["TALK>${bus}"]`); }
      const value = (coms.state as any)[key];
      return post(key.replace('_', ' ').toUpperCase(), String(value), 'true | false', { [key]: !value }, key);
    }
    if (moduleId.startsWith('M7886.')) {
      const turretNumber = +moduleId.slice(6), turret = coms.state.stn[turretNumber - 1]!;
      if (key === 'talkback') return post('TALKBACK', String(turret.talkback), 'momentary: true while held', { stn: { n: turretNumber, talkback: true } }, `stn[${turretNumber - 1}].talkback`);
      return post(key === 'mic_on' ? 'MIC ON' : 'MIC OFF', turret.mic ? 'mic on' : 'mic off', 'mic: true | false', { stn: { n: turretNumber, mic: key === 'mic_on' } }, `stn[${turretNumber - 1}].mic`);
    }
    if (/^(M494|M7880)\./.test(moduleId)) {
      const kind: Kind = moduleId.startsWith('M7880.') ? 'PNL' : 'LINE', panelNumber = +moduleId.split('.')[1]!, endpoint = `${kind}${panelNumber}`;
      if (key === 'talk_all' || key === 'listen_all') {
        const talking = key === 'talk_all', all = others(kind, panelNumber).every((other) => (talking ? coms.crosspoint(endpoint, other) : coms.crosspoint(other, endpoint)).on);
        return post(talking ? `TALK to every ${KIND_WORD[kind].toLowerCase()}` : `LISTEN to every ${KIND_WORD[kind].toLowerCase()}`, String(all), `true | false: one crosspoint per other ${KIND_WORD[kind].toLowerCase()}`, { xp: talking ? { src: endpoint, dst: `${kind}…`, on: !all } : { src: `${kind}…`, dst: endpoint, on: !all } }, talking ? `xp["${endpoint}>${kind}…"]` : `xp["${kind}…>${endpoint}"]`);
      }
      const [source, destination] = key === 'talk' ? ['TALK', endpoint] : key === 'cue' ? ['PROGRAM', endpoint] : key.startsWith('to_') ? [endpoint, key.slice(3)] : key.startsWith('from_') ? [key.slice(5), endpoint] : [endpoint, 'PARTY'];
      return post(key.startsWith('to_') ? `TALK to ${nice(key.slice(3))}` : key.startsWith('from_') ? `LISTEN to ${nice(key.slice(5))}` : key.toUpperCase(), String(coms.crosspoint(source, destination).on), 'true | false', { xp: { src: source, dst: destination, on: !coms.crosspoint(source, destination).on } }, `xp["${source}>${destination}"]`);
    }

    return null;
  }
}
