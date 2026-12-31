/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the lamps, bars, vanes and timer counts that follow the Audio Tap.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 * Acronyms: NDI (Network Device Interface).
 */

import { timerCount } from '../../../src/app/timer-feed';
import { screenTall } from '../panels/panel-parts';
import { coms, IFBS, LINES } from '../coms';
import { testDbfs, testOn } from '../test-points';
import { moveVane } from '../../../src/modules/insert-rack';
import { onNdi } from '../panels/line-cells';
import { IFB_ORDER } from '../panels/ifb-panel';
import { putVariable } from '../../../src/modules/visible-loop';
import { ComsRackView } from './rack-view';

/** The lamps, bars, vanes and timer counts that follow the Audio Tap. Why: ComsView is made of layers, one job in each file. */
export class ComsPaintView extends ComsRackView {
  /** Draws each turret's TIMER A and TIMER B count when it changed. Why: they run between the COMS states. */
  protected timerCounts(): void {
    this.element.querySelectorAll<HTMLElement>('[data-coms-timer]').forEach((screenElement) => {
      const row = Number(screenElement.dataset.comsTimer);
      const count = timerCount(row);
      if (screenElement.dataset.count === count) return;
      screenElement.dataset.count = count;
      const drawn = document.createElement('div');
      drawn.innerHTML = screenTall(0, 0, 0, 0, count, '', 9, 'red');
      screenElement.innerHTML = drawn.firstElementChild!.innerHTML;
    });
  }

  /**
   * Moves the vanes of the TEST VUs each frame (their own ballistics; at rest without the Tap). Why: the frame loop.
   */
  protected vanes(): void {
    this.element.querySelectorAll<HTMLElement>('[data-ir-vu^="test"]').forEach((vane) => {
      const pointIndex = +vane.dataset.irVu!.slice(4), decibels = coms.online ? testDbfs(testOn[pointIndex]!) + 18 : -30;
      const needle = vane.querySelector('.ir-vu-needle');
      if (needle) moveVane(needle, decibels);
    });
  }

  /** Paints the lamps and the bars each frame that the tab shows. Why: the meters and keys follow the Tap. */
  protected paint(): void {
    const state = coms.state, online = coms.online;
    const hot = (decibels: number | undefined) => (decibels ?? -120) > -50;
    const lamps: Record<string, Record<string, boolean>> = {
      M451: { op: state.op_talk, prod: state.prod_talk, slate: state.slate, gr: state.gr_db > 0.5 },
      ...Object.fromEntries(IFBS.map((ifbNumber) => [`IFB${ifbNumber}`, { keyed: !!state.ifb[ifbNumber - 1]?.keyed, ret: hot(state.ifb[ifbNumber - 1]?.ret_dbfs) }])),
    };
    for (const lineNumber of LINES) {
      for (const [moduleId, endpoint] of [[`M494.${lineNumber}`, `LINE${lineNumber}`], [`M7888.${lineNumber}`, `LINE${lineNumber}`], [`M7880.${lineNumber}`, `PNL${lineNumber}`]]) {
        lamps[moduleId!] = { talk: coms.crosspoint('TALK', endpoint!).on, cue: coms.crosspoint('PROGRAM', endpoint!).on, party: coms.crosspoint(endpoint!, 'PARTY').on, rx: hot(state.src_dbfs[endpoint!]), tx: hot(state.dst_dbfs[endpoint!]), ndi: onNdi(lineNumber) };
      }
      // a turret's `RX`: its microphone heard (open and talking)
      lamps[`M7886.${lineNumber}`] = { rx: hot(state.src_dbfs[`STN${lineNumber}`]) };
      // its TALLY: red while the microphone is on or its voice is on program over NDI (stn.program, NDI.WBSps.ca#4), yellow
      // while TALKBACK is held
      lamps[`M755.${lineNumber}`] = { mic: !!state.stn[lineNumber - 1]?.mic || !!state.stn[lineNumber - 1]?.program, tb: !!state.stn[lineNumber - 1]?.talkback };
    }
    for (const ifbNumber of IFBS) for (let place = 0; place < IFB_ORDER; place++) lamps[`IFB${ifbNumber}`][`open${place}`] = !!state.ifb[ifbNumber - 1]?.open?.[place];
    const targets = this.findPaintTargets();
    // a lamp is written only when it turns on or off (most sit still from poll to poll)
    for (const { element, moduleId, key } of targets.lamps) {
      const lit = online && !!lamps[moduleId]?.[key];
      if (element.classList.contains('lit') !== lit) element.classList.toggle('lit', lit);
    }
    // FLICK: the Tap says which lamps blink. The blink keeps to the wall clock, so each window blinks at the same time.
    for (const { element, turretNumber } of targets.tallies) {
      const flickOn = state.stn[turretNumber - 1]?.flick;
      if (flickOn === undefined || !online || element.classList.contains('coms-flick') === flickOn) continue;
      if (flickOn) element.style.animationDelay = `${-(Date.now() % 300)}ms`;
      element.classList.toggle('coms-flick', flickOn);
    }
    const bar = (element: HTMLElement, decibels: number | undefined) => putVariable(element, '--h', `${Math.max(0, Math.min(100, (((decibels ?? -120) + 60) / 60) * 100)).toFixed(0)}%`);
    for (const { element, key } of targets.sources) bar(element, state.src_dbfs[key]);
    for (const { element, key } of targets.destinations) bar(element, state.dst_dbfs[key]);
  }

  /** Finds the lamps and bars that paint() writes. Why: `paintTargets`. */
  protected findPaintTargets(): NonNullable<ComsPaintView['paintTargets']> {
    if (this.paintTargets && this.paintTargets.lamps.every((lamp) => lamp.element.isConnected)) return this.paintTargets;
    const lamps: { element: HTMLElement; moduleId: string; key: string }[] = [];
    // an M7880 (module id M494.<n>, wide) lights by `PNL n`: its lamps under M7880.<n>
    this.element.querySelectorAll<HTMLElement>('[data-coms]').forEach((module) => {
      const moduleId = module.classList.contains('coms-wide') ? module.dataset.coms!.replace(/^M494\./, 'M7880.') : module.dataset.coms!;
      module.querySelectorAll<HTMLElement>('[data-ir-lamp]').forEach((lampElement) => lamps.push({ element: lampElement, moduleId: lampElement.closest<HTMLElement>('[data-coms-lamps]')?.dataset.comsLamps ?? moduleId, key: lampElement.dataset.irLamp! }));
    });
    const bars = (selector: string, dataKey: 'srcBar' | 'dstBar') => Array.from(this.element.querySelectorAll<HTMLElement>(selector), (barElement) => ({ element: barElement, key: barElement.dataset[dataKey]! }));
    const tallies = Array.from(this.element.querySelectorAll<HTMLElement>('[data-coms^="M755."] .coms-tally'), (tallyElement) => ({ element: tallyElement, turretNumber: +tallyElement.closest<HTMLElement>('[data-coms]')!.dataset.coms!.slice(5) }));
    return (this.paintTargets = { tallies, lamps, sources: bars('[data-src-bar]', 'srcBar'), destinations: bars('[data-dst-bar]', 'dstBar') });
  }
}
