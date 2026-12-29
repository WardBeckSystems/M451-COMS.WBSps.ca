/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the MATRIX: two modules of crosspoints.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 */

import { DESTINATION_GROUPS, GROUP_START, nice, whatIs, ROUTER_NAME, routerNo, decibelsText, SOURCE_GROUPS } from '../names';
import { escapeMarkup } from '../../../src/core/escape-markup';
import { DESTINATIONS, coms, type Coms } from '../coms';
import type { Frame } from '../view/frame';

/** Gives the two MATRIX modules. Why: a whole rack together. */
export function matrixModules(frame: Frame, state: Coms): [string, string] {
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
    return `<td class="wr-td-crosspoint${groupStart}"><button type="button" class="wr-matrix-btn coms-xp${crosspoint.on ? ' connected' : ''}" data-xp data-src="${source}" data-dst="${destination}" aria-pressed="${Boolean(crosspoint.on)}" aria-label="${escapeMarkup(`${name(source)} to ${nice(destination)}`)}" title="${escapeMarkup(`${name(source)} → ${nice(destination)}${whatIs(destination)} · ${decibelsText(crosspoint.db)} dB`)}" data-db="${crosspoint.on && crosspoint.db ? decibelsText(crosspoint.db) : ''}"><span class="wr-matrix-led"></span></button></td>`;
  }).join('')}</tr>`;
  const section = (title: string) => `<tr class="coms-sect"><th colspan="${DESTINATIONS.length + 1}">${title}</th></tr>`;
  const rowsOf = (part: (typeof SOURCE_GROUPS)[number][]) => part.map(([title, sources]) => (title ? section(title) : '') + sources.map(row).join('')).join('');
  const table = (part: (typeof SOURCE_GROUPS)[number][], what: string) =>
    `<table class="coms-matrix" aria-label="${escapeMarkup(`INTERCOM crosspoints, ${what}: sources down, destinations across`)}"><thead><tr class="coms-grps"><th></th>${groups}</tr><tr><th></th>${head}</tr></thead><tbody>${rowsOf(part)}</tbody></table>`;
  const matrix = frame.slot(frame.pick('program', 'PROGRAM (CUE)') + `<div class="ir-tx${state.error ? ' ir-tx-err' : ''}" title="${escapeMarkup(state.error)}">${escapeMarkup(state.error)}</div>`,
    'MATRIX', 'M712M', 'Talk Matrix · Lines · Panels', table(SOURCE_GROUPS.slice(0, 3), 'the M451, the program, the lines and the panels'), 5, 'MATRIX Talk Crosspoints · Lines · Panels');
  // the second half: the turrets and the router; the way back to the panels on it (user, 2026-12-06: "panels button
  // should be on this panel on the right")
  const matrix2 = frame.slot('', 'MATRIX2', 'M712M', 'Talk Matrix · Turrets · Router',
    table(SOURCE_GROUPS.slice(3), 'the turrets and the router')
    + '<button type="button" class="wbs-key coms-jump-key coms-jump-mini" data-coms-jump="1" title="Back to the Panels">← PANELS</button>', 5, 'MATRIX Talk Crosspoints · Turrets · Router');
  return [matrix, matrix2];
}
