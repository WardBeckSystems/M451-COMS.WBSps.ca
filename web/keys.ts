/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * What each key cell of a line or panel is assigned to.
 *
 * Why: the user asked for it (user, 2026-12-12: "i should be able to click on any of these... and assign it a new key
 * or a talk back module"). Each of the nine cells of an M494 (LINE n) or an M7880 (`PNL n`) is by default its line,
 * PARTY (its own cell) or ALL. A click on the cell's name screen assigns it any destination of the intercom: a talk
 * bus (TB 1-4), a line, a panel, a turret, PARTY, an IFB (Interruptible Foldback), an `AUX` or a zone. The upper key then TALKs to it, the lower
 * key LISTENs to it (when it is a source).
 *
 * Kept in localStorage `xtm.coms.keys` (shared through the STATEBASE of the TAP, like the names): { "LINE3": { "4":
 * "TB1" } }. A cell that is not in it has its default.
 *
 * Used by: web/panels/ (the line and wide panels, the screens) and web/view/dialogs.ts (assign()).
 */

import { DESTINATIONS } from './coms';

/** The localStorage key. Why: the STATEBASE shares it (SUB MODULE - Statebase.WBSps.ca/web/statebase.ts SHARED). */
const KEYS_KEY = 'xtm.coms.keys';

/** The last raw text read, and its parse. Why: each render reads the map; parse only when it changed. */
let raw: string | null = null;
let map: Record<string, Record<string, string>> = {};

/** Gives the map, read again when the store changed (another window, or the STATEBASE). */
const read = (): Record<string, Record<string, string>> => {
  let now: string | null = null;
  try { now = localStorage.getItem(KEYS_KEY); } catch { /* no storage: the defaults */ }
  if (now !== raw) {
    raw = now;
    try { map = JSON.parse(now || '{}') ?? {}; } catch { map = {}; }
  }
  return map;
};

/**
 * Tells if a stored assignment is one that the list of a key cell offers: ALL or a destination.
 *
 * Why: the store can be written from outside this page (another machine through the STATEBASE, an opened file), and an
 * assignment goes into the markup of its keys. Anything else counts as not assigned.
 */
const isTarget = (target: unknown): target is string => target === 'ALL' || (DESTINATIONS as readonly unknown[]).includes(target);

/** Gives what cell `cell` of `panel` (LINE3, PNL3) is assigned to, or undefined for its default. */
export const keyTarget = (panel: string, cell: number): string | undefined => {
  const target: unknown = read()[panel]?.[String(cell)];
  return isTarget(target) ? target : undefined;
};

/** Assigns cell `cell` of `panel` to `target`; '' gives it back its default. */
export const setKeyTarget = (panel: string, cell: number, target: string): void => {
  const assignments = { ...read() };
  const cells = { ...(assignments[panel] ?? {}) };
  if (target) cells[String(cell)] = target; else delete cells[String(cell)];
  if (Object.keys(cells).length) assignments[panel] = cells; else delete assignments[panel];
  const text = JSON.stringify(assignments);
  try { localStorage.setItem(KEYS_KEY, text); raw = text; map = assignments; } catch { raw = text; map = assignments; /* Private window: only for this visit. */ }
};

/** Gives every target assigned on `panel`. Why: the faces light the lamps of the assigned keys. */
export const keyTargets = (panel: string): string[] => Object.values(read()[panel] ?? {}).filter(isTarget);

/**
 * The page of keys that a line shows: 0 = KEYS 1-3, 1 = KEYS 4-6, 2 = KEYS 7-9 (ALL).
 *
 * Why: the user asked for it (user, 2026-12-13: "this is too high density.... make it only 6 buttons per module").
 * The M7887 shows one red screen of three places, each with its TALK and LISTEN key, and steps through the nine cells
 * three at a time (the setting ring of src/views/xtm/lib/dot-step.ts: NEXT after the last page gives the first).
 * The M7880 (five modules wide) keeps all nine in one row and has no page.
 *
 * Kept in localStorage `xtm.coms.pages` ({ "LINE3": 1 }): a reload and the .WBS of the whole console keep it. It
 * is not in the STATEBASE: the page is what this screen looks at, so two operators on two machines each keep their
 * own.
 */
const PAGES_KEY = 'xtm.coms.pages';
/** The number of pages, and of cells on a page. Why: 9 cells, three at a time. */
export const PAGES = 3, PER_PAGE = 3;

/** Gives the pages map from the store ({} when there is none or it does not parse). */
const pagesRead = (): Record<string, number> => {
  try { return JSON.parse(localStorage.getItem(PAGES_KEY) || '{}') ?? {}; } catch { return {}; }
};
/** Gives the page that `panel` (LINE3) shows; 0 when none was kept or the kept one is not a page. */
export const keyPage = (panel: string): number => {
  const page = pagesRead()[panel];
  return Number.isInteger(page) && page! >= 0 && page! < PAGES ? page! : 0;
};
/** Keeps the page that `panel` shows. */
export const setKeyPage = (panel: string, page: number): void => {
  const pages = pagesRead();
  if (page) pages[panel] = page; else delete pages[panel];
  try { localStorage.setItem(PAGES_KEY, JSON.stringify(pages)); } catch { /* Private window: only for this visit. */ }
};
/** Gives the page one step in `direction` from `page`, round the ring (BACK on the first gives the last). */
export const pageStep = (page: number, direction: 1 | -1): number => (page + direction + PAGES) % PAGES;

/**
 * Gives which of BACK and NEXT glow: the page that each goes to has a key that is live (`live[cell]`: a key of that cell
 * is in).
 *
 * Why: a key that is in on a page not shown must not be lost (if it glows it goes). With three pages the two pages
 * not shown are the one BACK goes to and the one NEXT goes to, so the lamp in BACK or NEXT tells which way the live
 * key is, and one push shows it.
 */
export const hiddenLive = (page: number, live: readonly boolean[]): { back: boolean; next: boolean } => {
  const on = (otherPage: number) => live.slice(otherPage * PER_PAGE, (otherPage + 1) * PER_PAGE).some(Boolean);
  return { back: on(pageStep(page, -1)), next: on(pageStep(page, 1)) };
};
