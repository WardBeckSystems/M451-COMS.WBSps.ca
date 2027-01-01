/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: what each control is on the Audio Tap, for the card at a resting pointer.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 * Acronyms: API (Application Programming Interface).
 */

import { litOf } from '../../../src/modules/partly-lit';
import type { ApiTarget } from '../../../src/app/api-hover';
import { onChain } from '../panels/turret-chain';
import { captionsApiOf } from '../../../src/app/captioner-feed';
import { coms, type ReceiverSlot, type Kind } from '../coms';
import { nice, decibelsText, BUSES } from '../names';
import { knobOf } from './knobs';
import { others, KIND_WORD } from '../panels/receivers';
import { ComsControlsView } from './controls';

/** Gives the value of a key that speaks for many crosspoints: true, false, or PARTLY when only some are on (XTM (Ward-Beck XTM console) #409). */
const litWord = (crosspoints: boolean[]): string => { const lit = litOf(crosspoints); return lit === 'partly' ? `PARTLY, ${crosspoints.filter(Boolean).length} of ${crosspoints.length}` : String(lit); };

/** What each control is on the Audio Tap, for the card at a resting pointer. Why: ComsView is made of layers, one job in each file. */
export class ComsApiView extends ComsControlsView {
  /**
   * Gives what a COMS control is on the Audio Tap, for the card that a resting pointer opens (src/app/api-hover.ts).
   * Why: each control shows its API.
   */
  protected apiOf(element: Element): ApiTarget | null {
    if (!this.element.contains(element) || onChain(element)) return null;
    const hovered = element as HTMLElement;
    const captionsTarget = captionsApiOf(hovered);
    if (captionsTarget) return captionsTarget;
    const moduleElement = hovered.closest<HTMLElement>('[data-coms]') ?? hovered.closest('.ir-slot')?.querySelector<HTMLElement>('[data-coms]');
    const module = moduleElement?.getAttribute('aria-label') ?? 'INTERCOM';
    const does = 'Ward-Beck INTERCOM: talk buses TB 1–4, lines (M7887) 1–8, panels (M7880) 1–8, turrets (M7886) 1–8, the party bus, eight IFBs and AUX 1–4, every one an MXL flow (wbs-coms-…)';
    const read = (field: string) => `/api/coms → ${field}`;
    const post = (control: string, value: string, range: string, body: Record<string, unknown>, readField: string): ApiTarget =>
      ({ module, does, control, value, range, method: 'POST', path: '/api/coms', body, read: read(readField) });
    if (hovered.matches('[data-xp]')) {
      const crosspoint = coms.crosspoint(hovered.dataset.src!, hovered.dataset.dst!);
      return post(`${nice(hovered.dataset.src!)} → ${nice(hovered.dataset.dst!)}`, crosspoint.on ? `on, ${decibelsText(crosspoint.db)} dB` : 'off', 'on: true | false · db: −60 … +10',
        { xp: { src: hovered.dataset.src, dst: hovered.dataset.dst, on: !crosspoint.on, db: crosspoint.db } }, `xp["${hovered.dataset.src}>${hovered.dataset.dst}"]`);
    }
    if (hovered.matches('select[data-coms-rx]')) {
      const slot = hovered.dataset.comsRx!;
      return post(`${slot} receiver`, coms.state.rx[slot as ReceiverSlot]?.label || 'nothing', 'any MXL flow: GET /api/racks/flows', { rx: { [slot]: (hovered as HTMLSelectElement).value || '<flow id>' } }, `rx.${slot}`);
    }
    const moduleId = hovered.dataset.irMod, key = hovered.dataset.irKey;
    if (!moduleId || !key) return null;
    const knobFound = knobOf(moduleId, key);
    if (knobFound) {
      const body = moduleId === 'M451' ? { [key]: knobFound.get() } : moduleId.startsWith('M7886.') ? { stn: { n: +moduleId.slice(6), [key]: knobFound.get() } } : moduleId.startsWith('IFB') ? { ifb: { n: +moduleId.slice(3), depth_db: knobFound.get() } }
        : { xp: { src: key === 'talk_db' ? 'TALK' : 'PROGRAM', dst: `${moduleId.startsWith('M7880.') ? 'PNL' : 'LINE'}${moduleId.split('.')[1]}`, db: knobFound.get() } };
      return post(knobFound.panelKnob.label, `${decibelsText(knobFound.get())} dB`, `${knobFound.panelKnob.minimum} … ${knobFound.panelKnob.maximum} dB`, body, moduleId === 'M451' ? key : moduleId.startsWith('M7886.') ? `stn[${+moduleId.slice(6) - 1}].${key}` : moduleId.startsWith('IFB') ? `ifb[${+moduleId.slice(3) - 1}].depth_db` : 'xp');
    }
    if (moduleId === 'M451') {
      if (key === 'to_ALL') return post('ALL', litWord(BUSES.map((bus) => coms.crosspoint('TALK', bus).on)), 'true | false: TALK to TB 1–4 and PARTY', { all: true }, 'xp["TALK>…"]');
      if (key.startsWith('to_')) { const bus = key.slice(3); return post(`TALK to ${nice(bus)}`, String(coms.crosspoint('TALK', bus).on), 'true | false', { xp: { src: 'TALK', dst: bus, on: !coms.crosspoint('TALK', bus).on } }, `xp["TALK>${bus}"]`); }
      const value = (coms.state as any)[key];
      return post(key.replace('_', ' ').toUpperCase(), String(value), 'true | false', { [key]: !value }, key);
    }
    if (moduleId.startsWith('M7886.')) {
      const turretNumber = +moduleId.slice(6), turret = coms.state.stn[turretNumber - 1]!;
      if (key === 'talkback') return post('TALKBACK', String(turret.talkback), 'momentary: true while held', { stn: { n: turretNumber, talkback: true } }, `stn[${turretNumber - 1}].talkback`);
      return post(key === 'mic_on' ? 'MIC ON' : 'MIC OFF', turret.mic ? 'mic on' : 'mic off', 'mic: true | false', { stn: { n: turretNumber, mic: key === 'mic_on' } }, `stn[${turretNumber - 1}].mic`);
    }
    if (/^(M494|M7880)\./.test(moduleId)) {
      const kind: Kind = moduleId.startsWith('M7880.') ? 'PNL' : 'LINE', panelNumber = +moduleId.split('.')[1]!, endpoint = `${kind}${panelNumber}`;
      if (key === 'talk_all' || key === 'listen_all') {
        const talking = key === 'talk_all', all = others(kind, panelNumber).every((other) => (talking ? coms.crosspoint(endpoint, other) : coms.crosspoint(other, endpoint)).on);
        return post(talking ? `TALK to every ${KIND_WORD[kind].toLowerCase()}` : `LISTEN to every ${KIND_WORD[kind].toLowerCase()}`, litWord(others(kind, panelNumber).map((other) => (talking ? coms.crosspoint(endpoint, other) : coms.crosspoint(other, endpoint)).on)), `true | false: one crosspoint per other ${KIND_WORD[kind].toLowerCase()}`, { xp: talking ? { src: endpoint, dst: `${kind}…`, on: !all } : { src: `${kind}…`, dst: endpoint, on: !all } }, talking ? `xp["${endpoint}>${kind}…"]` : `xp["${kind}…>${endpoint}"]`);
      }
      const [source, destination] = key === 'talk' ? ['TALK', endpoint] : key === 'cue' ? ['PROGRAM', endpoint] : key.startsWith('to_') ? [endpoint, key.slice(3)] : key.startsWith('from_') ? [key.slice(5), endpoint] : [endpoint, 'PARTY'];
      return post(key.startsWith('to_') ? `TALK to ${nice(key.slice(3))}` : key.startsWith('from_') ? `LISTEN to ${nice(key.slice(5))}` : key.toUpperCase(), String(coms.crosspoint(source, destination).on), 'true | false', { xp: { src: source, dst: destination, on: !coms.crosspoint(source, destination).on } }, `xp["${source}>${destination}"]`);
    }

    return null;
  }
}
