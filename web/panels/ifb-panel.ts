/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the IFB (Interruptible Foldback) module.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 */

import { knob, screen, onPanel } from './panel-parts';
import { type Panel, type PanelItem, panelHtml } from '../../../src/modules/insert-rack';
import { ROUTER_NAME, nice, BUSES } from '../names';
import { coms, SOURCES, IFBS, type ReceiverSlot, type Coms } from '../coms';
import type { DotChoice } from '../../../src/views/xtm/lib/dot-select';
import { escapeMarkup } from '../../../src/core/escape-markup';
import type { Frame } from '../view/frame';

/** The number of inputs of an IFB's INTERRUPT ORDER. Why: the Tap's IFB_ORDER. */
export const IFB_ORDER = 5;
/** The IFB's DOWN knob: how far the program goes down. Why: IFB_PANEL. */
export const DEPTH = knob('depth_db', 'DOWN', 48, -40, 0, [[-40, '−40'], [-24, '−24'], [-12, '−12'], [0, '0']]);
/** Gives the y of interrupt input j. Why: IFB_PANEL. */
const orderHeight = (place: number) => 115 - place * 10;
/**
 * The headphone interrupt (user, 2026-12-04: "this needs 5 inputs for interrupt order … this is a gate that opens …
 * interrupt order not just interrupt from"): the INTERRUPT ORDER, five inputs, each a gate (its lamp lit while
 * open); the first open one in the order is heard. Each is a red screen; a click or a right click sets it. Then how
 * far the program goes DOWN, and the INTERRUPT lamp. Why: the IFB face.
 */
const IFB_PANEL: Panel = {
  width: 40.64, top: 128, bottom: 4,
  items: [
    { kind: 'text', at: [20.3, 124], text: 'INTERRUPT ORDER', size: 2 },
    ...Array.from({ length: IFB_ORDER }, (_, place): PanelItem[] => [
      { kind: 'text', at: [4.2, orderHeight(place) - 0.8], text: String(place + 1), size: 2.6 },
      { kind: 'led', label: `gate ${place + 1} open`, at: [9.2, orderHeight(place)], colour: 'green', meter: `open${place}` },
    ]).flat(),
    DEPTH, { kind: 'text', at: [20.3, 38.5], text: 'PROGRAM DOWN', size: 2.1 },
    // INTERRUPT is a big square lamp, like the M490's `CH ON` (user, 2026-12-04: "interrupt larger square with radius
    // button").
    { kind: 'led', label: 'interrupting', at: [20.3, 22], colour: 'amber', meter: 'keyed', size: 11, square: true }, { kind: 'text', at: [20.3, 13.5], text: 'INTERRUPT', size: 2.1 },
    // The RETURN (user, 2026-12-08: "Each IFB needs a return"): lit while the talkback of the talent comes back.
    { kind: 'led', label: 'return', at: [35.5, 22], colour: 'green', meter: 'ret' }, { kind: 'text', at: [35.5, 17.5], text: 'RET', size: 1.8 },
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
export const orderOf = (ifbNumber: number): string[] => {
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
export const orderChoices = (): DotChoice[] => {
  const all = coms.state.ifb_inputs?.length ? coms.state.ifb_inputs : [...BUSES, ...SOURCES];
  return [{ value: '', label: '- none -' }, ...all.map((input): DotChoice => ({
    value: input, label: inputName(input),
    group: BUSES.includes(input) ? 'BUSES' : input.startsWith('LINE') ? 'INTERCOM LINES' : input.startsWith('PNL') ? 'PANELS' : input.startsWith('STN') ? 'TURRETS' : input.startsWith('MXL67') ? 'ROUTER' : 'M451',
  }))];
};
/** Gives the eight IFB modules. Why: they show in the Monitoring rack. */
export function ifbModules(frame: Frame, state: Coms): string[] {
  return IFBS.map((ifbNumber) => {
    const ifb = state.ifb[ifbNumber - 1];
    return frame.slot(frame.pick(`ifb${ifbNumber}` as ReceiverSlot, `IFB ${ifbNumber} PROGRAM`) + frame.pick(`ret${ifbNumber}` as ReceiverSlot, `IFB ${ifbNumber} RETURN`) + `<div class="ir-tx" title="transmits ${escapeMarkup(ifb?.flow ?? '')}">${escapeMarkup(ifb?.flow ?? '')}</div>`,
      `IFB${ifbNumber}`, 'M7889', `Headphone IFB ${ifbNumber}`,
      onPanel(panelHtml({ id: `IFB${ifbNumber}` }, IFB_PANEL, { depth_db: ifb?.depth_db ?? -24 }), ifbOrder(ifbNumber)), 1, `IFB ${ifbNumber} Headphone Interrupt`);
  });
}
