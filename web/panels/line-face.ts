/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: one line module or wide panel in its slot, its keys lit.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 */

import { type Kind, coms, LINES, type ReceiverSlot, type Coms } from '../coms';
import { MODULE_WIDTH, onPanel, intercomKeys, setFaceWidth, allLit, partlyTitles, type KeyStates } from './panel-parts';
import { WIDE_WIDTH, widePanel, widePanelExtra, WIDE } from './wide-panel';
import { others } from './receivers';
import { keyTargets } from '../keys';
import { escapeMarkup } from '../../../src/core/escape-markup';
import { panelHtml } from '../../../src/modules/insert-rack';
import { lineModulePanel, pageLamps, lineModuleExtra } from './line-panel';
import type { Frame } from '../view/frame';

// a line's face: the M7887 in the rack (LINE n; its own model no., not the console's M494: user, 2026-12-10:
// "those rack mounted ones need a unique name"), or the M7880 (five wide, everything twice the size; `PNL n`, its own
// endpoint) alone or in PANELS. Both keep the module id M494.<n> (its address, …/M494.<n>, its POP OUT, its tab);
// the M7880's keys are M7880.<n> (they work `PNL n`'s crosspoints)
/** Gives line n's module (M7887), or its wide panel (M7880). Why: the rack, MODULAR PANEL and PANELS show them. */
export function lineFace(frame: Frame, state: Coms, lineNumber: number, wide: boolean): string {
  const kind: Kind = wide ? 'PNL' : 'LINE', endpoint = `${kind}${lineNumber}`;
  setFaceWidth(wide ? WIDE_WIDTH : MODULE_WIDTH);
  const counts: Record<string, [number, number]> = {};
  const keyStates: KeyStates = {
    talk: coms.crosspoint('TALK', endpoint).on, cue: coms.crosspoint('PROGRAM', endpoint).on, party: coms.crosspoint(endpoint, 'PARTY').on,
    talk_db: coms.crosspoint('TALK', endpoint).db, cue_db: coms.crosspoint('PROGRAM', endpoint).db,
    ...Object.fromEntries(LINES.filter((other) => other !== lineNumber).flatMap((other) => [[`to_${kind}${other}`, coms.crosspoint(endpoint, `${kind}${other}`).on], [`from_${kind}${other}`, coms.crosspoint(`${kind}${other}`, endpoint).on]])),
    // TALK and LISTEN to every one: partly on while only some of the crosspoints are on (XTM (Ward-Beck XTM console) #409)
    talk_all: allLit(others(kind, lineNumber).map((other) => coms.crosspoint(endpoint, other).on), counts, 'talk_all'),
    listen_all: allLit(others(kind, lineNumber).map((other) => coms.crosspoint(other, endpoint).on), counts, 'listen_all'),
    // the keys assigned to other targets (web/keys.ts): their lamps
    ...Object.fromEntries(keyTargets(endpoint).filter((target) => target !== 'ALL').flatMap((target) => [[`to_${target}`, coms.crosspoint(endpoint, target).on], [`from_${target}`, coms.crosspoint(target, endpoint).on]])),
  };
  // the M7880 has no RECEIVERS drawer: the inputs are picked at the CUE screen and the `RX` lamp
  const out = frame.slot(wide ? '' : frame.pick(`line${lineNumber}` as ReceiverSlot, `LINE ${lineNumber} RX`) + `<div class="ir-tx" title="transmits ${escapeMarkup(state.flows[endpoint] ?? '')}">${escapeMarkup(state.flows[endpoint] ?? '')}</div>`,
    `M494.${lineNumber}`, wide ? 'M7880' : 'M7887', wide ? `Panel ${lineNumber}` : `Coms Line ${lineNumber}`,
    onPanel(intercomKeys(partlyTitles(panelHtml({ id: `${wide ? 'M7880' : 'M494'}.${lineNumber}` }, (wide ? widePanel(lineNumber) : lineModulePanel(lineNumber)), {
      ...keyStates, ...(wide ? {} : pageLamps(lineNumber, keyStates)),
    }), counts), (key) => key.startsWith('from_') || key === 'talk' || key === 'listen_all'), wide ? widePanelExtra(lineNumber) : lineModuleExtra(lineNumber)), wide ? WIDE : 1);
  setFaceWidth(MODULE_WIDTH);
  return wide ? out.replace('class="wbs-mod ir-mod coms-mod"', 'class="wbs-mod ir-mod coms-mod coms-wide"') : out;
}
