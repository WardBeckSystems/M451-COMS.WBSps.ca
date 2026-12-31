/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the TEST VU (Volume Unit) modules.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 */

import { vuSize, type Panel, type PanelItem, panelHtml } from '../../../src/modules/insert-rack';
import { screen, onPanel } from './panel-parts';
import { testName, testOn } from '../test-points';
import type { Frame } from '../view/frame';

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
  width: 40.64, top: 128, bottom: 4,
  items: TEST_COLUMNS.map((column, place): PanelItem => ({ kind: 'vu', at: [column, 116 - M467_VU[1] / 2], width: M467_VU[0], height: M467_VU[1], meter: `test${testModule * 2 + place}` })),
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
/** Gives the two TEST VU modules in their slots. Why: the rack. */
export const testModules = (frame: Frame): string[] => [0, 1].map((testModule) => frame.slot('', `TVU${testModule + 1}`, 'M405F', 'Test Meters', onPanel(panelHtml({ id: `TVU${testModule + 1}` }, testPanel(testModule), {}), testExtra(testModule)), 1, 'VU Test Meters'));
