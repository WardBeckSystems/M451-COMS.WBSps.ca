/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the M451 TALKBACK panel.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 * Acronyms: NDI (Network Device Interface).
 */

import { knob, keyRow, rowScreen, screen, onPanel, intercomKeys, allLit, partlyTitles } from './panel-parts';
import { type PanelKnob, type Panel, type PanelItem, panelHtml } from '../../../src/modules/insert-rack';
import { BUSES } from '../names';
import { coms, type Coms } from '../coms';
import { withSignalType } from '../../../src/core/signal-types';

/**
 * The heights of the M451. From the top: the user's own line (its name, `RX` / `TX`, TALK and CUE levels, NDI, CUE and its
 * program, the LINE screen), the two microphones, THRESHOLD beside LEVEL, SLATE, and the routing keys.
 *
 * Why: the user asked for it (user, 2026-12-16: the super panel's TALK / CUE module "should be a part of the M451 … the
 * M451 should then become all together with the 7888"). One module has the whole talk side of the panel.
 */
export const M451_HEIGHT = { name: 126.2, lamp: 117.6, knob: 108.6, cue: 93.6, line: 88.6, operator: 79, producer: 70.6, dynamics: 59, slate: 42.6, firstBuses: 34.8, secondBuses: 27, party: 19.2, all: 11.4 };
/** The M451's THRESHOLD knob (the compressor). Why: M451_PANEL. */
export const THRESHOLD = { ...knob('threshold_db', 'THRESHOLD', 0, -40, 0, [[-40, '−40'], [-20, '−20'], [0, '0']]), at: [10.6, M451_HEIGHT.dynamics], diameter: 8 } as PanelKnob;
/** The M451's LEVEL knob. Why: M451_PANEL. */
export const LEVEL = { ...knob('level_db', 'LEVEL', 0, -20, 10, [[-20, '−20'], [0, '0'], [10, '+10']]), at: [30, M451_HEIGHT.dynamics], diameter: 8 } as PanelKnob;
/** The routing keys of the M451. Why: each is a crosspoint of the talk; ALL is each bus at once. */
const M451_ROUTES = ['TB1', 'TB2', 'TB3', 'TB4', 'PARTY', 'ALL'] as const;
/** Where each routing key of the M451 is: TB 1-4 two to a row, PARTY and ALL a row each. Why: M451_PANEL and its screens. */
const M451_AT: Record<(typeof M451_ROUTES)[number], [number, number]> = {
  TB1: [6, M451_HEIGHT.firstBuses], TB2: [24.5, M451_HEIGHT.firstBuses], TB3: [6, M451_HEIGHT.secondBuses], TB4: [24.5, M451_HEIGHT.secondBuses], PARTY: [8, M451_HEIGHT.party], ALL: [8, M451_HEIGHT.all],
};
/** The M451 TALKBACK panel, without the user's line (talkbackLine). Why: the first module of the bucket. */
const M451_PANEL: Panel = {
  width: 40.64, top: 128, bottom: 4,
  items: [
    ...keyRow('op_talk', 'OPERATOR', M451_HEIGHT.operator, 'white'),
    ...keyRow('prod_talk', 'PRODUCER', M451_HEIGHT.producer, 'white'),
    THRESHOLD, { kind: 'text', at: [10.6, M451_HEIGHT.dynamics - 9.5], text: 'THRESHOLD', size: 2.1 },
    { kind: 'led', label: 'compressing', at: [20.3, M451_HEIGHT.dynamics - 5.5], colour: 'amber', meter: 'gr' },
    LEVEL, { kind: 'text', at: [30, M451_HEIGHT.dynamics - 9.5], text: 'LEVEL', size: 2.1 },
    ...keyRow('slate', 'SLATE', M451_HEIGHT.slate, 'black'),
    // The routing keys, one for each talk bus: each is a crosspoint of the talk. ALL (white): each bus at once.
    // Two to a row, each key with its name to its right; PARTY and ALL each a row of their own (user, 2026-12-13: "the
    // all key should be in its own row. one rows of 2 buttons not 3 wide", "wider dot matrix text").
    ...M451_ROUTES.map((route): PanelItem => ({ kind: 'push', key: `to_${route}`, label: `TALK to ${route}`, at: M451_AT[route], diameter: 6.8, colour: route === 'ALL' ? 'white' : 'black' })),
  ],
};
/** The screens of the M451. Why: the names of its rows. Each declares its type, talkback (the web console, src/core/signal-types.ts). */
const talkbackScreen = (markup: string): string => withSignalType(markup, 'talkback');
const M451_EXTRA = talkbackScreen(rowScreen('OPERATOR', M451_HEIGHT.operator)) + talkbackScreen(rowScreen('PRODUCER', M451_HEIGHT.producer)) + talkbackScreen(rowScreen('SLATE', M451_HEIGHT.slate))
  + (['TB1', 'TB2', 'TB3', 'TB4'] as const).map((bus) => { const [left, height] = M451_AT[bus]; return talkbackScreen(screen(left + 4.2, height + 2.4, left + 13.6, height - 2.4, [bus], '', 3)); }).join('')
  + talkbackScreen(rowScreen('PARTY', M451_AT.PARTY[1])) + talkbackScreen(rowScreen('ALL', M451_AT.ALL[1]));
/** Gives the face of the M451 with its keys lit from the state. Why: it stands alone, or beside the super panel's keys. */
export function talkbackFace(state: Coms): string {
  const counts: Record<string, [number, number]> = {};
  return onPanel(intercomKeys(partlyTitles(panelHtml({ id: 'M451' }, M451_PANEL, {
    op_talk: state.op_talk, prod_talk: state.prod_talk, slate: state.slate, threshold_db: state.threshold_db, level_db: state.level_db,
    ...Object.fromEntries(BUSES.map((bus) => [`to_${bus}`, coms.crosspoint('TALK', bus).on])),
    // ALL: partly on while TALK goes to only some of the buses (XTM (Ward-Beck XTM console) #409)
    to_ALL: allLit(BUSES.map((bus) => coms.crosspoint('TALK', bus).on), counts, 'to_ALL'),
  }), counts)), M451_EXTRA);
}
