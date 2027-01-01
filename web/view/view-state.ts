/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the state that every part of the view shares, one module in its slot and one receiver pick.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 * Acronyms: HTML (HyperText Markup Language), IFB (Interruptible Foldback).
 */

import { InsertRack, receiverSlotOpen, receiverScrew } from '../../../src/modules/insert-rack';
import { type ReceiverSlot, coms } from '../coms';
import { flowOptions, heldOption } from '../../../src/modules/flow-options';
import { racks } from '../../../src/audio/engine/racks';
import { escapeMarkup } from '../../../src/core/escape-markup';
import { PANEL, panelOut, panelUrl } from '../../../src/app/lower-unit-switcher';

/**
 * The modules that a view draws: the COMS rack (M451, lines, MATRIX), or the IFBs (in the Monitoring rack). Why: one
 * view serves both racks.
 */
export interface ComsViewOptions { part?: 'coms' | 'ifb' }

/** The state that every part of the view shares, one module in its slot and one receiver pick. Why: ComsView is made of layers, one job in each file. */
export class ComsViewState {
  /** True while a knob or a level is in the hand. Why: render() does not replace that element. */
  protected dragging = false;

  /** The client's reply count that the lamps last drew from. Why: paint() runs only when it changes. */
  protected stamp = -1;

  /** The rack element that the lamps last drew on. Why: paint() runs again after the rack is drawn again. */
  protected drawn: Element | null = null;

  /**
   * The microphone chain of each turret: its own element (display: contents), kept across draws, with its rack driving it.
   * Why: the chains keep their state.
   */
  protected chains: HTMLElement[] = [];

  /** The rack of each chain. Why: it draws again when the names fed down from its turret change (fed()). */
  protected chainRacks: InsertRack[] = [];

  /** The names fed down the chains when they last drew. Why: redraw the chains only when these change. */
  protected fedDrawn = '';

  /** The tapes last sent to the Tap for the SDPs. Why: send only on a change. */
  protected sdpTapes = '';

  /** Makes the view on an element. Why: build() then draws it. */
  constructor(protected element: HTMLElement, protected options: ComsViewOptions = {}) {}

  /** The zone names of the last draw (zonesNow). Why: the view draws again when they change. */
  protected zonesDrawn: string | null = null;

  /** Until when a click on a paged screen is the end of a hold (it opened the list) and not a tap. Why: hold(). */
  protected heldUntil = 0;

  /** The HTML of the rack at the last mount. Why: mount() does nothing when it is the same. */
  protected built = '';

  /**
   * The lamps and bars that paint() writes, found once for each mount (not ten times a second), and cleared when a
   * module is swapped. Why: speed.
   */
  protected paintTargets: { tallies: { element: HTMLElement; turretNumber: number }[]; lamps: { element: HTMLElement; moduleId: string; key: string }[]; sources: { element: HTMLElement; key: string }[]; destinations: { element: HTMLElement; key: string }[] } | null = null;

  /**
   * Gives the receiver pick of a slot: a <select> of the flows (not the COMS outputs), with a lost flow kept. Why:
   * each receiver drawer.
   */
  protected pick(slot: ReceiverSlot, name: string): string {
    const current = coms.state.rx[slot]?.flow ?? '', currentLabel = coms.state.rx[slot]?.label ?? '';
    const { attribute: attributes, options: optionsHtml } = flowOptions('coms', (flow) => flow.id.startsWith('wbs-coms-'), current, { title: (flow) => `${flow.domain} · ${flow.channels} ch · ${flow.rate / 1000} kHz` });
    // a source that is not in the list stays picked: its name and GONE, never its id (src/modules/flow-options.ts, XTM (Ward-Beck XTM console) issue 444)
    const lost = heldOption('coms', current, currentLabel, slot.startsWith('ifb') ? 16 : 11, slot.startsWith('ifb') ? 2 : 1).option;
    return `<select class="ir-rx-pick"${attributes} data-coms-rx="${slot}"${slot.startsWith('ifb') ? ' data-dm-rows="2"' : ''} aria-label="${escapeMarkup(`${name} receives`)}"${coms.online ? '' : ' disabled title="Start the Ward-Beck Audio Tap: it runs the INTERCOM"'}><option value="">${coms.online ? `${name} —` : 'no TAP'}</option>${lost}${optionsHtml}</select>`;
  }

  /**
   * Gives one module in its slot: the receivers in the bottom screw's drawer (or, for an IFB in the Monitoring rack,
   * on its face), the face, POP OUT and MOVED. `label` is its stored name when the number on the face is newer: the
   * tallies (IS-07, LOGIC) are kept under the aria-label (ifb/IFB 1 Headphone Interrup/KEYED). Why: each module of
   * the rack.
   */
  protected slot(hat: string, moduleId: string, model: string, does: string, face: string, units = 1, label = `${model} ${does}`): string {
    // without the TAP: drawn in colour all the same, nothing lit (user, 2026-12-04); the receivers say 'no TAP'
    const dim = coms.online ? '' : ' ir-idle';
    // in the Monitoring rack an IFB is a module like the M475As beside it: its program receiver on its face, at the top
    if (this.options.part === 'ifb') {
      return `<section class="wbs-mod ir-mod coms-mod coms-ifb" data-coms="${moduleId}" aria-label="${escapeMarkup(label)}" title="${escapeMarkup(`${model} ${label}`)}">
        <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>${escapeMarkup(model)}</span></div>
        <div class="wbs-mod-does">${escapeMarkup(does)}</div>
        <div class="wbs-mod-grp ir-rx coms-rx">${hat}</div>
        <div class="wbs-mod-grp ir-panel-grp${dim}">${face}</div>
      </section>`;
    }
    // the receivers hidden in the module's bottom screw, as on the insert racks (src/modules/insert-rack.ts)
    // no receivers (the TEST VUs): no drawer, no screw to open one
    return `<div class="ir-slot coms-slot${hat ? receiverSlotOpen(`coms.${moduleId}`) : ''}" data-rack-units="${units}">${hat ? `
      <div class="wbs-mod-grp ir-rx coms-rx" data-title="RECEIVERS">${hat}${(model === 'M7887' || model === 'M7886') && !PANEL ? `
        <button type="button" class="coms-popout" data-coms-popout="${moduleId}" title="${escapeMarkup(`${moduleId} alone in its own window, at its own address (…/${moduleId})`)}">POP OUT</button>` : ''}</div>${receiverScrew(`coms.${moduleId}`, coms.online ? `${model} receivers` : 'needs the Ward-Beck Audio Tap')}` : ''}
      <section class="wbs-mod ir-mod coms-mod" data-coms="${moduleId}" aria-label="${escapeMarkup(label)}" title="${escapeMarkup(does)}">
        <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>${escapeMarkup(model)}</span></div>
        <div class="wbs-mod-does">${escapeMarkup(does)}</div>
        <div class="wbs-mod-grp ir-panel-grp${dim}">${face}</div>${!PANEL && panelOut(moduleId) ? `
        <a class="coms-moved" href="${escapeMarkup(panelUrl(moduleId, coms.online))}" data-coms-popout="${moduleId}" title="${escapeMarkup(`${moduleId} is out in its own window: bring it forward`)}"><b>MOVED</b><span>${escapeMarkup(panelUrl(moduleId, coms.online).replace(/^https?:\/\//, ''))}</span></a>` : ''}
      </section></div>`;
  }
}
