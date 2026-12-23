/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The test points of the TEST VU (Volume Unit) modules: which point each of the four VUs reads, its level, its name, and the list
 * to pick from.
 *
 * Why a separate file: the choice of the test points is one job, apart from the drawing of the VUs. index.ts uses
 * it.
 */

import type { DotChoice } from '../../src/views/xtm/lib/dot-select';
import { coms, IFBS, KINDS, LINES, SOURCES, type Kind } from './coms';
import { BUSES, kindOf, nice, ROUTER_NAME } from './names';

/**
 * The local storage key of the TEST VU points (user, 2026-12-05: "a test vu meters"). There are two modules of two
 * edgewise VUs (the M466M / M467 movement). Each VU reads a point of the intercom: a bus, the `RX` of a line (what comes
 * back) or its `TX` (what goes down it), the M451's talk, the program, the router's transmitters, the IFBs. The red
 * screen over each tells what it reads, and a click picks. 0 VU = −18 dBFS (docs/METERS.md).
 *
 * Why: the picks stay in this browser.
 */
const TEST_KEY = 'xtm.coms.testvu';
/** The point of each of the four VUs (kind:name, for example `dst:TB1`). Why: the VUs read them. */
export const testOn: string[] = (() => {
  const defaults = ['dst:TB1', 'dst:TB2', 'dst:TB3', 'dst:TB4'];
  try { const stored = JSON.parse(localStorage.getItem(TEST_KEY) ?? 'null'); return Array.isArray(stored) && stored.length === 4 ? stored : defaults; } catch { return defaults; }
})();
/** Sets the point of VU i and keeps it in this browser. Why: a pick from the list. */
export const setTest = (meter: number, point: string) => {
  testOn[meter] = point;
  try { localStorage.setItem(TEST_KEY, JSON.stringify(testOn)); } catch { /* Private window: only for this visit. */ }
};
/** Gives the level of a test point, in dBFS. Why: the VU needle. */
export const testDbfs = (point: string): number => {
  const [kind, name] = [point.slice(0, 3), point.slice(4)];
  if (kind === 'src') return coms.state.src_dbfs[name] ?? -120;
  if (kind === 'dst') return coms.state.dst_dbfs[name] ?? -120;
  if (kind === 'ifb') return coms.state.ifb[+name - 1]?.dbfs ?? -120;
  return -120;
};
/** Gives the short name of a test point for the VU's screen. Why: the screen tells what the VU reads. */
export const testName = (point: string): string => {
  const [kind, name] = [point.slice(0, 3), point.slice(4)];
  if (kind === 'ifb') return `IFB ${name}`;
  if (kindOf(name)) return `${nice(name).slice(0, 6)} ${kind === 'src' ? 'RX' : 'TX'}`;
  return ROUTER_NAME[name] ?? nice(name);
};
/** Gives each test point as a choice, in groups. Why: the list that a click on a VU's screen opens. */
export const testChoices = (): DotChoice[] => [
  ...BUSES.map((bus): DotChoice => ({ value: `dst:${bus}`, label: testName(`dst:${bus}`), group: 'BUSES' })),
  ...KINDS.flatMap((kind) => LINES.flatMap((number): DotChoice[] => [{ value: `src:${kind}${number}`, label: testName(`src:${kind}${number}`), group: KIND_GROUP[kind] }, { value: `dst:${kind}${number}`, label: testName(`dst:${kind}${number}`), group: KIND_GROUP[kind] }])),
  { value: 'src:TALK', label: 'TALK', group: 'M451' }, { value: 'src:PROGRAM', label: 'PROGRAM', group: 'M451' },
  ...IFBS.map((number): DotChoice => ({ value: `ifb:${number}`, label: `IFB ${number}`, group: 'IFB' })),
  ...SOURCES.filter((source) => source in ROUTER_NAME).map((source): DotChoice => ({ value: `src:${source}`, label: ROUTER_NAME[source]!, group: 'ROUTER' })),
];
/** The group name of each kind of panel in the list. Why: testChoices groups the panels. */
const KIND_GROUP: Record<Kind, string> = { LINE: 'INTERCOM LINES', PNL: 'PANELS', STN: 'TURRETS' };
