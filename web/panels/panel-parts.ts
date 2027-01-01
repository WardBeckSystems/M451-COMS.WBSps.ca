/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the parts every COMS face is made of: places on the panel, dot-matrix screens, tape strips, intercom keys and knobs.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 * Acronyms: XTM (Ward-Beck XTM console).
 */

import { litOf, partlyTitle, type Lit } from '../../../src/modules/partly-lit';
import { FONT_5X7 } from '../../../src/views/xtm/lib/font-5x7';
import { renderDotMatrix, DOT_MATRIX_TALL, DOT_MATRIX_RADIUS } from '../../../src/views/xtm/lib/dot-matrix';
import { DOT_MATRIX_YELLOW, DOT_MATRIX_GREEN } from '../../../src/views/xtm/lib/dot-name';
import { escapeMarkup } from '../../../src/core/escape-markup';
import { tapeStore, maskingTape } from '../../../src/modules/masking-tape';
import type { PanelItem, PanelKnob } from '../../../src/modules/insert-rack';
import { decibelsText } from '../names';

/* The keys (user, 2026-12-04: "in the coms I would like buttons like this … like swooped pyramids … one per talk
 * down … so each M494 has 8 like each module … and has a little screen that displays the input … same as xtm but
 * red"): the square keys of the intercom key panel, black (the module's own pair white), with faces like swooped
 * pyramids and the lamp IN the key (lit while it is down). Their names are in a red dot-matrix strip (the XTM's 5x7
 * display, red), and the column numbers are on a yellow strip under them. */

/** The size of a COMS face in millimetres: 40.64 wide, from 128 to 4 high. Why: `box` places each screen on the panel. */
export const MODULE_WIDTH = 40.64, TOP = 128, SPAN = 124;
/**
 * The width of the panel that the screens go on: one module, or the five of a panel alone (WIDE), or the turret's
 * four. Why: render() sets it before it draws each face.
 */
export let faceWidth = MODULE_WIDTH;
/** Sets the width of the panel that the screens go on. Why: the view draws the wide faces and sets it back. */
export const setFaceWidth = (width: number): void => { faceWidth = width; };
/** Gives the CSS (Cascading Style Sheets) of a box over the panel from panel millimetres. Why: the screens and strips sit on the panel art. */
export const box = (left: number, top: number, right: number, bottom: number) =>
  `left:${((left / faceWidth) * 100).toFixed(2)}%;top:${(((TOP - top) / SPAN) * 100).toFixed(2)}%;width:${(((right - left) / faceWidth) * 100).toFixed(2)}%;height:${(((top - bottom) / SPAN) * 100).toFixed(2)}%`;
/** Gives text that the 5x7 font has (upper case; a blank for the rest). Why: the dot-matrix screens. */
export const dotMatrixText = (text: string) => [...text.toUpperCase().replace(/[—–]/g, '-')].map((character) => (FONT_5X7[character] ? character : ' ')).join('');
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
export function screenTall(left: number, top: number, right: number, bottom: number, text: string, title: string, per = 16, ink: 'red' | 'yellow' = 'yellow'): string {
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
export const tapes = tapeStore('xtm.coms');
/**
 * Gives a strip under a bank of keys: a piece of masking tape for each column, with its number or the label written
 * on it (a click: write, colour or draw on it). Why: the user names the keys.
 */
export const numbers = (left: number, top: number, right: number, bottom: number, labels: string[], id = '', colour?: string) =>
  `<div class="coms-nums" style="${box(left, top, right, bottom)}">${labels.map((label, column) =>
    maskingTape(id ? tapes : null, id ? `${id}.${column}` : '', label, { className: 'coms-tape', seed: `${id || box(left, top, right, bottom)}.${column}`, colour: colour })).join('')}</div>`;
/** Puts the extras (screens, strips) on a panel. Why: panelHtml draws only the panel. */
export const onPanel = (html: string, extra: string) => html.replace(/<\/div>$/, () => `${extra}</div>`); // a function: `$` in a name stays text
/** A key of the face is on, off, or on for only some of its parts (src/modules/partly-lit.ts, XTM #409). */
export type KeyStates = Record<string, number | Lit>;
/**
 * Gives the state of a key that speaks for many crosspoints (TALK to every line, ALL of the M451): on when every one
 * is on, off when none is, else partly on. `counts` gets the count of `key`, for the tooltip of a key that is partly on.
 * Why: such a key looked off while some of its crosspoints were on.
 */
export function allLit(crosspoints: boolean[], counts: Record<string, [number, number]>, key: string): Lit {
  counts[key] = [crosspoints.filter(Boolean).length, crosspoints.length];
  return litOf(crosspoints);
}
/** Writes "PARTLY, 3 of 5" into the tooltip of each key of `html` that is partly on. Why: the count is the detail. */
export const partlyTitles = (html: string, counts: Record<string, [number, number]>) =>
  html.replace(/<button type="button" class="ir-p ir-push [^"]*\bpartly\b[^"]*"[^>]*? data-ir-key="([^"]+)"[^>]*>/g, (button: string, key: string) => {
    const count = counts[key];
    return count ? button.replace(/ title="([^"]*)"/, (_whole, title: string) => ` title="${partlyTitle(title, count[0], count[1])}"`) : button;
  });
/**
 * Makes the panel's push buttons intercom keys: square, with the facets and the lamp in the key (not in a lower
 * key). Why: the intercom key look.
 */
export const intercomKeys = (html: string, lower: (key: string) => boolean = () => false) =>
  html.replace(/<button type="button" class="ir-p ir-push ir-push-(\w+)([^"]*)" ([^>]*)><\/button>/g, (_wholeMatch, colour: string, stateClasses: string, rest: string) => {
    const key = /data-ir-key="([^"]+)"/.exec(rest)?.[1] ?? '';
    const isLowerKey = lower(key);
    // BACK / NEXT of a page (lineModulePanel) are momentary: lit, the lamp glows but the key does not stay down
    if (key.startsWith('page_')) { if (stateClasses.includes('active')) stateClasses = stateClasses.replace(' active', ' coms-key-lit'); rest = rest.replace(/ aria-pressed="\w+"/, ''); }
    return `<button type="button" class="ir-p ir-push ir-push-${colour}${stateClasses} coms-key coms-key-${colour === 'white' ? 'white' : 'black'}${isLowerKey ? ' coms-key-lo' : ''}" ${rest}>${isLowerKey ? '' : '<i class="coms-led"></i>'}</button>`;
  });
/** Gives a key with its name in a red window beside it and the lamp in the key. Why: the M451's rows. */
export const keyRow = (key: string, label: string, height: number, colour: 'red' | 'white' | 'black', value?: number): PanelItem[] => [
  { kind: 'push', key, label, at: [8, height], diameter: 7.5, colour: colour === 'white' ? 'white' : 'black', value },
];
/** Gives the red name window of a key row. Why: the M451's rows. */
export const rowScreen = (label: string, height: number) => screen(14, height + 2.6, 37.6, height - 2.6, [label], '', 8);
/** Gives a level knob of a COMS face. Why: all COMS knobs have one look. */
export const knob = (key: string, label: string, verticalPosition: number, minimum: number, maximum: number, scale: [number, string][], unit = 'dB'): PanelKnob => ({
  kind: 'knob', key, label, at: [20.3, verticalPosition], diameter: 10, minimum: minimum, maximum: maximum, step: 0.5, unit, scale, fmt: (value) => `${decibelsText(value)} dB`,
});
/** Gives a send-level knob of a line (−∞ … +10 decibels). Why: the TALK and CUE levels, and the turret's levels. */
export const lineKnob = (key: string, label: string, verticalPosition: number) => knob(key, label, verticalPosition, -60, 10, [[-60, '−∞'], [-20, '−20'], [0, '0'], [10, '+10']]);
/** Puts panel `guest` on panel `host`, its lamps under the module id `lampModule`. Why: the M451 has the user's line on its face. */
export const joinPanels = (host: string, guest: string, lampModule: string) => host.replace(/<\/div>$/, () => `<div data-coms-lamps="${lampModule}" style="display:contents">${guest.replace(/^<div[^>]*>/, '').replace(/<\/div>$/, '')}</div></div>`);
