/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The talk keys of the COMS rack under the console's one rule (XTM (Ward-Beck XTM console) issue 405,
 * src/core/tap-or-hold.ts): a tap latches, a hold is momentary.
 *
 * - `tap_or_hold`: OPERATOR and PRODUCER talk and the `to_…` keys of the M451; `talk`, `to_…`, `from_…`, `talk_all` and
 *   `listen_all` of the line panels (M494, M7880, M7888).
 * - `hold_only`: TALKBACK of a turret (M7886). It is on only while held (user, 2026-12-12: "talkback is not latching,
 *   momentary"): a tap must not leave a microphone open.
 * - Unchanged, a click: the microphone keys ON and OFF, SLATE, PARTY, NDI (Network Device Interface), CUE, the page keys.
 *
 * An ALL key that is let go turns off only the crosspoints that this press turned on: one that was on before stays.
 *
 * Why a separate file: which key is held and what it sets is one job, apart from the clicks and drags (controls.ts).
 */

import { coms, type Kind } from '../coms';
import { BUSES } from '../names';
import { others } from '../panels/receivers';
import type { HeldKey } from '../../../src/core/tap-or-hold';

/** The screens and tapes inside a key's cell: a press on one is not a press of the key. */
const NOT_A_KEY = '[data-coms-anc], [data-coms-pick], [data-coms-name], [data-coms-assign], [data-coms-order], [data-coms-test], [data-coms-super], .coms-tape';

/** Gives a held key that turns one crosspoint on and off. */
function crosspointKey(source: string, destination: string, after: () => void): HeldKey {
  return {
    name: `coms/xp/${source}>${destination}`,
    manner: 'tap_or_hold',
    lit: coms.crosspoint(source, destination).on,
    turn: (on) => { coms.set({ xp: { src: source, dst: destination, on } }); after(); },
  };
}

/**
 * Gives a held key that turns a list of crosspoints on together (an ALL key). The key is lit when all are on. Going
 * off, it turns off the ones that its own press turned on; a lit key that is pressed turns all off.
 */
function allKey(name: string, pairs: [string, string][], after: () => void): HeldKey {
  const isOn = ([source, destination]: [string, string]) => coms.crosspoint(source, destination).on;
  let turnedOn: [string, string][] | null = null;
  return {
    name,
    manner: 'tap_or_hold',
    lit: pairs.every(isOn),
    turn: (on) => {
      const changing = on ? pairs.filter((pair) => !isOn(pair)) : turnedOn ?? pairs;
      turnedOn = on ? changing : null;
      for (const [source, destination] of changing) coms.set({ xp: { src: source, dst: destination, on } });
      after();
    },
  };
}

/** Gives the held key of an M451 key, or null. */
function consoleKey(key: string, after: () => void): HeldKey | null {
  if (key === 'op_talk' || key === 'prod_talk') return { name: `coms/${key}`, manner: 'tap_or_hold', lit: !!coms.state[key], turn: (on) => { coms.set({ [key]: on }); after(); } };
  if (key === 'to_ALL') return allKey('coms/xp/TALK>ALL', BUSES.map((bus): [string, string] => ['TALK', bus]), after);
  if (key.startsWith('to_')) return crosspointKey('TALK', key.slice(3), after);
  return null;
}

/** Gives the held key of a line panel's key (M494, M7880, M7888), or null. */
function panelKey(moduleId: string, key: string, after: () => void): HeldKey | null {
  const kind: Kind = moduleId.startsWith('M7880.') ? 'PNL' : 'LINE', endpoint = `${kind}${moduleId.split('.')[1]}`;
  if (key === 'talk') return crosspointKey('TALK', endpoint, after);
  if (key === 'talk_all' || key === 'listen_all') {
    const panelNumber = +endpoint.slice(kind.length);
    return allKey(`coms/${endpoint}/${key}`, others(kind, panelNumber).map((other): [string, string] => (key === 'talk_all' ? [endpoint, other] : [other, endpoint])), after);
  }
  if (key.startsWith('to_')) return crosspointKey(endpoint, key.slice(3), after);
  if (key.startsWith('from_')) return crosspointKey(key.slice(5), endpoint, after);
  return null;
}

/**
 * Gives the held key under `target`, or null: not a talk key, a dead key, or no TAP. `root` is the rack; `render` draws
 * it again after a change, so that the lamp follows at once.
 */
export function heldKeyAt(target: Element, root: HTMLElement, render: () => void): HeldKey | null {
  if (!coms.online || target.closest(NOT_A_KEY)) return null;
  const button = target.closest<HTMLButtonElement>('button[data-ir-mod]');
  if (!button || button.disabled) return null;
  const moduleId = button.dataset.irMod!, key = button.dataset.irKey ?? '';
  if (moduleId === 'M451') return consoleKey(key, render);
  if (moduleId.startsWith('M7886.') && key === 'talkback') {
    const turretNumber = +moduleId.slice(6);
    // The lamp is on the key itself while it is held: the rack is not drawn again for it.
    const show = (on: boolean) => [...root.querySelectorAll<HTMLElement>('button[data-ir-key="talkback"]')].find((talkback) => talkback.dataset.irMod === moduleId)?.classList.toggle('active', on);
    return { name: `coms/stn/${turretNumber}/talkback`, manner: 'hold_only', lit: false, turn: (on) => { coms.set({ stn: { n: turretNumber, talkback: on } }); show(on); } };
  }
  if (/^(M494|M7880|M7888)\./.test(moduleId)) return panelKey(moduleId, key, render);
  return null;
}
