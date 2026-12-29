/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * Checks the pages of keys of the M7887 (web/keys.ts): the ring loops, BACK / NEXT glow for a live key on a page that
 * is not shown, and the page is kept across a reload.
 *
 * Why: the user asked for six keys a module (user, 2026-12-13: "this is too high density.... make it only 6 buttons
 * per module"). A key that is in on a page not shown must not be lost, and the page must survive a reload. The check
 * runs with no browser and no TAP: a headless page would talk to the live TAP, and a click on a key there would
 * switch a crosspoint.
 * Run: node SUB MODULE - COMS.WBSps.ca/test/check-pages.mjs (from the XTM (Ward-Beck XTM console); module-test.mjs runs it).
 */
import { build } from 'rolldown';
import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const repository = join(dirname(fileURLToPath(import.meta.url)), '..');
const out = await build({ input: join(repository, 'web', 'keys.ts'), write: false, output: { format: 'esm' }, logLevel: 'silent' });
const code = Buffer.from(out.output[0].code).toString('base64');
/** A fresh copy of keys.ts, as after a reload (its module state starts again; the store stays). */
const load = (tag) => import(`data:text/javascript;base64,${code}#${tag}`);

// A localStorage like the browser's.
const store = new Map();
globalThis.localStorage = { getItem: (key) => store.get(key) ?? null, setItem: (key, value) => store.set(key, String(value)), removeItem: (key) => store.delete(key) };

const bad = [];
const keysModule = await load('a');
const eq = (got, want, what) => { if (JSON.stringify(got) !== JSON.stringify(want)) bad.push(`${what}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`); };

// 1. The ring: NEXT 0 → 1 → 2 → 0, BACK 0 → 2.
eq(keysModule.PAGES * keysModule.PER_PAGE, 9, 'nine cells');
eq([0, 1, 2].map((page) => keysModule.pageStep(page, 1)), [1, 2, 0], 'NEXT loops');
eq([0, 1, 2].map((page) => keysModule.pageStep(page, -1)), [2, 0, 1], 'BACK loops');

// 2. A live key on a page not shown: the key that goes there glows; one on the page shown lights neither.
const live = (...cells) => Array.from({ length: 9 }, (_, cell) => cells.includes(cell));
eq(keysModule.hiddenLive(0, live()), { back: false, next: false }, 'nothing in');
eq(keysModule.hiddenLive(0, live(4)), { back: false, next: true }, 'page 1, key 5 in');
eq(keysModule.hiddenLive(0, live(8)), { back: true, next: false }, 'page 1, ALL in');
eq(keysModule.hiddenLive(1, live(0, 8)), { back: true, next: true }, 'page 2, keys 1 and ALL in');
eq(keysModule.hiddenLive(2, live(6, 7)), { back: false, next: false }, 'page 3, its own keys in');

// 3. The page is kept per line, and a reload reads it back; a bad value gives page 1.
eq(keysModule.keyPage('LINE3'), 0, 'no page kept: the first');
keysModule.setKeyPage('LINE3', 2);
keysModule.setKeyPage('LINE5', 1);
const K2 = await load('b');
eq([K2.keyPage('LINE3'), K2.keyPage('LINE5'), K2.keyPage('LINE1')], [2, 1, 0], 'kept after a reload');
K2.setKeyPage('LINE3', 0);
eq(JSON.parse(store.get('xtm.coms.pages')), { LINE5: 1 }, 'page 1 is not stored');
store.set('xtm.coms.pages', '{"LINE2": 7, "LINE4": "x"}');
eq([K2.keyPage('LINE2'), K2.keyPage('LINE4')], [0, 0], 'a bad page gives the first');
store.set('xtm.coms.pages', 'not json');
eq(K2.keyPage('LINE2'), 0, 'a store that does not parse gives the first');

// 4. The face uses it: one page of three cells, BACK / NEXT with their lamps from hiddenLive, a tap on the screen steps.
const face = ['panels', 'view'].flatMap((folder) => readdirSync(join(repository, 'web', folder)).sort().map((name) => readFileSync(join(repository, 'web', folder, name), 'utf8'))).join('\n');
for (const [what, re] of [
  ['the M7887 draws one page of cells', /\[0, 1, 2\]\.flatMap\(\(place\): PanelItem\[\] => cellKeys\('LINE', lineNumber, keyPage\(`LINE\$\{lineNumber\}`\) \* PER_PAGE \+ place/],
  ['BACK and NEXT keys', /key: 'page_back'[\s\S]*key: 'page_next'/],
  ['their lamps from hiddenLive', /hiddenLive\(keyPage\(`LINE\$\{lineNumber\}`\), live\)/],
  ['BACK / NEXT step the page', /setKeyPage\(endpoint, pageStep\(keyPage\(endpoint\), key === 'page_next' \? 1 : -1\)\)/],
  ['a tap on the screen steps', /setKeyPage\(panel, pageStep\(keyPage\(panel\), 1\)\)/],
  ['the tape follows the page', /`LINE\$\{lineNumber\}\.\$\{page\}`\)[\s\S]{0,120}\(keyPage\(`LINE\$\{lineNumber\}`\)\)/],
  ['a hold drops on pointercancel', /'pointercancel'/],
]) if (!re.test(face)) bad.push(`web/panels and web/view: ${what} not found`);

if (bad.length) { console.error(`FAILED: ${bad.join('; ')}`); process.exit(1); }
console.log('COMS pages: the ring loops, a live key on a hidden page lights BACK or NEXT, the page is kept per line across a reload');
