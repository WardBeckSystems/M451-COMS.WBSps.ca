/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the keys, knobs and crosspoints: click, drag and wheel.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 * Acronyms: NDI (Network Device Interface).
 */

import { receiverScrewClick, fromT, toT } from '../../../src/modules/insert-rack';
import { stepSuperLine, superPanelOfLine, superPrefix, superGroup, SUPER_GROUPS } from '../panels/super-panel';
import { coms, type Kind } from '../coms';
import { BUSES, decibelsText } from '../names';
import { flick } from '../panels/tally-panel';
import { setKeyPage, pageStep, keyPage } from '../keys';
import { onNdi } from '../panels/line-cells';
import { others } from '../panels/receivers';
import { knobOf } from './knobs';
import { knobDragTravel, wheelTravel } from '../../../src/modules/knob-drag';
import { ComsDialogsView } from './dialogs';
import { meetingBridges, DAEMON } from '../../../src/modules/meeting-bridge';

/** The keys, knobs and crosspoints: click, drag and wheel. Why: ComsView is made of layers, one job in each file. */
export class ComsControlsView extends ComsDialogsView {
  /** Handles a click on a key, a crosspoint, a screw or a jump. Why: the keys and the matrix. */
  protected click(clickEvent: Event): void {
    if (receiverScrewClick(clickEvent)) return;
    if (meetingBridges.some((bridge) => bridge.click(clickEvent.target as HTMLElement, DAEMON, () => this.render()))) return;
    // the super panel's LINE screen: the next line is the user's
    const superScreen = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-super]');
    if (superScreen) { stepSuperLine(+(superScreen.dataset.comsSuper || 0)); this.render(); return; }
    const jump = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-jump]');
    if (jump) {
      // the INTERCOM's tab by the address (lower-unit-switcher.ts: #coms, #coms-2; the skin after the /)
      const skin = location.hash.slice(1).split('/')[1];
      const page = +jump.dataset.comsJump!;
      // the rack it is in turns its tab, top or bottom (user, 2026-12-06: "in `APK` mode, matrix and panels toggles
      // should
      // work on the top rack or bottom rack"): the switcher takes it when the view is on a rack of its own
      const pageEvent = new CustomEvent('xtm-view-page', { cancelable: true, detail: { view: 'coms', page: page - 1 } });
      if (!window.dispatchEvent(pageEvent)) return;
      location.hash = `coms${page > 1 ? `-${page}` : ''}${skin ? `/${skin}` : ''}`;
      return;
    }
    const crosspoint = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-xp]');
    if (crosspoint) { coms.set({ xp: { src: crosspoint.dataset.src!, dst: crosspoint.dataset.dst!, on: !coms.crosspoint(crosspoint.dataset.src!, crosspoint.dataset.dst!).on } }); this.render(); return; }
    const keyButton = (clickEvent.target as HTMLElement).closest<HTMLElement>('button[data-ir-mod]');
    if (!keyButton) return;
    const moduleId = keyButton.dataset.irMod!, key = keyButton.dataset.irKey!, state = coms.state;
    if (moduleId === 'M451') {
      if (key === 'op_talk' || key === 'prod_talk' || key === 'slate') coms.set({ [key]: !state[key] });
      else if (key === 'to_ALL') coms.set({ all: !BUSES.every((bus) => coms.crosspoint('TALK', bus).on) });
      else if (key.startsWith('to_')) { const destination = key.slice(3); coms.set({ xp: { src: 'TALK', dst: destination, on: !coms.crosspoint('TALK', destination).on } }); }
    } else if (moduleId.startsWith('M7886.')) {
      const turretNumber = +moduleId.slice(6);
      if (key === 'mic_on' || key === 'mic_off') coms.set({ stn: { n: turretNumber, mic: key === 'mic_on' } });
      // TALKBACK is momentary: a pointer holds it (drag()), the keyboard while Space / Enter is down (the keydown
      // below)
    } else if (moduleId.startsWith('M755.')) {
      // FLICK from the keyboard (a pointer flicks on pointerdown, drag())
      if (key === 'flick' && (clickEvent as MouseEvent).detail === 0) { const turretNumber = +moduleId.slice(5); coms.set({ stn: { n: turretNumber, flick: true } }); coms.set({ stn: { n: turretNumber, flick: false } }); }
      if (key === 'flick' && (clickEvent as MouseEvent).detail === 0 && coms.state.stn[+moduleId.slice(5) - 1]?.flick === undefined) flick(keyButton.closest('.coms-mod')?.querySelector<HTMLElement>('.coms-tally') ?? null);
      return;
    } else if (/^(M494|M7880|M7888)\./.test(moduleId)) {
      // the M494's (M7887) and M7888's keys on LINE n, the M7880's on `PNL n`
      const kind: Kind = moduleId.startsWith('M7880.') ? 'PNL' : 'LINE', endpoint = `${kind}${moduleId.split('.')[1]}`;
      // BACK / NEXT: the page of keys (no TAP needed); the M7888's two groups
      if ((key === 'page_back' || key === 'page_next') && /^M7888\.\d+\.\d+$/.test(moduleId)) { const [, lineText, moduleText] = moduleId.split('.'), keyModule = +moduleText! - 1, superPanel = superPanelOfLine(+lineText!); setKeyPage(`${superPrefix(superPanel)}${keyModule + 1}`, (superGroup(keyModule, superPanel) + 1) % SUPER_GROUPS); }
      else if (key.startsWith('none_')) { /* an empty cell: its keys do nothing until assigned */ }
      else if (key === 'page_back' || key === 'page_next') setKeyPage(endpoint, pageStep(keyPage(endpoint), key === 'page_next' ? 1 : -1));
      else if (key === 'talk') coms.set({ xp: { src: 'TALK', dst: endpoint, on: !coms.crosspoint('TALK', endpoint).on } });
      else if (key === 'cue') coms.set({ xp: { src: 'PROGRAM', dst: endpoint, on: !coms.crosspoint('PROGRAM', endpoint).on } });
      // NDI: the NDI LINE preset on or off; the Tap sets both sides (`NDI TX` n and the line's receiver `NDI RX` n)
      else if (key === 'ndi') { const lineNumber = +moduleId.split('.')[1]!; coms.set({ ndi_line: { n: lineNumber, on: !onNdi(lineNumber) } }); }
      else if (key === 'party') coms.set({ xp: { src: endpoint, dst: 'PARTY', on: !coms.crosspoint(endpoint, 'PARTY').on } });
      else if (key === 'talk_all' || key === 'listen_all') {
        // every other line, one crosspoint each: all on unless all are on already
        const panelNumber = +endpoint.slice(kind.length), pair = (other: string): [string, string] => (key === 'talk_all' ? [endpoint, other] : [other, endpoint]);
        const on = !others(kind, panelNumber).every((other) => coms.crosspoint(...pair(other)).on);
        for (const otherPanel of others(kind, panelNumber)) { const [source, destination] = pair(otherPanel); coms.set({ xp: { src: source, dst: destination, on } }); }
      }
      else if (key.startsWith('to_')) { const target = key.slice(3); coms.set({ xp: { src: endpoint, dst: target, on: !coms.crosspoint(endpoint, target).on } }); }
      else if (key.startsWith('from_')) { const source = key.slice(5); coms.set({ xp: { src: source, dst: endpoint, on: !coms.crosspoint(source, endpoint).on } }); }
    }
    this.render();
  }

  /** Changes the level of a crosspoint by `change` decibels (and sets it on). Why: the wheel on the matrix. */
  protected nudge(crosspoint: HTMLElement, change: number): void {
    const current = coms.crosspoint(crosspoint.dataset.src!, crosspoint.dataset.dst!);
    const decibels = Math.max(-60, Math.min(10, Math.round((current.db + change) * 2) / 2));
    coms.set({ xp: { src: crosspoint.dataset.src!, dst: crosspoint.dataset.dst!, db: decibels, on: true } });
    crosspoint.dataset.db = decibels ? decibelsText(decibels) : '';
    crosspoint.classList.add('connected');
  }

  /** Turns a knob to `position` (0 … 1) and sends the value in 0.5 decibel steps. Why: drag and wheel on a knob. */
  protected turn(knob: HTMLElement, position: number): void {
    const control = knobOf(knob.dataset.irMod!, knob.dataset.irKey!);
    if (!control) return;
    const value = Math.round(fromT(control.panelKnob, Math.max(0, Math.min(1, position))) * 2) / 2;
    if (value === control.get()) return;
    control.set(value);
    knob.querySelectorAll('.ir-rot').forEach((rotor) => rotor.setAttribute('transform', `rotate(${(-150 + 300 * toT(control.panelKnob, value)).toFixed(1)})`));
    knob.title = `${control.panelKnob.label} ${decibelsText(value)} dB`;
  }

  /**
   * Handles a pointer down: FLICK, TALKBACK and other held keys, and the drag of a knob or of a crosspoint's level.
   * Why: the keys that are held and the knobs.
   */
  protected drag(pointerEvent: PointerEvent): void {
    // a TALLY's FLICK: the lamp blinks while held, on each console (without a TAP, or with an older one, only here)
    const flickKey = (pointerEvent.target as HTMLElement).closest<HTMLElement>('button[data-ir-key="flick"][data-ir-mod^="M755."]');
    if (flickKey) {
      flickKey.classList.add('active');
      flickKey.setPointerCapture(pointerEvent.pointerId);
      if (coms.online && coms.state.stn[+flickKey.dataset.irMod!.slice(5) - 1]?.flick !== undefined) {
        const turretNumber = +flickKey.dataset.irMod!.slice(5);
        coms.set({ stn: { n: turretNumber, flick: true } });
        const up = () => { flickKey.classList.remove('active'); coms.set({ stn: { n: turretNumber, flick: false } }); };
        flickKey.addEventListener('pointerup', up, { once: true });
        flickKey.addEventListener('pointercancel', up, { once: true });
        return;
      }
      flick(flickKey.closest('.coms-mod')?.querySelector<HTMLElement>('.coms-tally') ?? null, new Promise((done) => {
        const up = () => { flickKey.classList.remove('active'); done(); };
        flickKey.addEventListener('pointerup', up, { once: true });
        flickKey.addEventListener('pointercancel', up, { once: true });
      }));
      return;
    }
    if (!coms.online) return;
    // a station's TALKBACK is momentary (user, 2026-12-12: "talkback is not latching, momentary"; it latched from
    // 2026-12-10): open while held, shut when let go
    const talkbackButton = (pointerEvent.target as HTMLElement).closest<HTMLElement>('button[data-ir-key="talkback"][data-ir-mod^="M7886."]');
    if (talkbackButton) {
      const turretNumber = +talkbackButton.dataset.irMod!.slice(6);
      talkbackButton.setPointerCapture(pointerEvent.pointerId);
      coms.set({ stn: { n: turretNumber, talkback: true } });
      talkbackButton.classList.add('active');
      const up = () => { coms.set({ stn: { n: turretNumber, talkback: false } }); talkbackButton.classList.remove('active'); };
      talkbackButton.addEventListener('pointerup', up, { once: true });
      talkbackButton.addEventListener('pointercancel', up, { once: true });
      return;
    }
    const crosspoint = (pointerEvent.target as HTMLElement).closest<HTMLElement>('[data-xp]');
    const knob = (pointerEvent.target as HTMLElement).closest<HTMLElement>('.ir-knob[data-ir-mod]');
    const control = !crosspoint && knob ? knobOf(knob.dataset.irMod!, knob.dataset.irKey!) : null;
    if (knob && control) {
      // The drag law (src/modules/knob-drag.ts): up / down, 200 pixels for the sweep; a tap changes nothing.
      knobDragTravel(pointerEvent, knob, control.panelKnob, toT(control.panelKnob, control.get()), (position) => { this.dragging = true; this.turn(knob, position); }, (moved) => { this.dragging = false; if (moved) this.render(); });
      return;
    }
    const target = crosspoint;
    if (!target) return;
    const startTop = pointerEvent.clientY;
    let moved = false;
    const start = coms.crosspoint(crosspoint!.dataset.src!, crosspoint!.dataset.dst!).db;
    let last = start;
    const move = (moveEvent: PointerEvent) => {
      if (!moved && Math.abs(startTop - moveEvent.clientY) < 3) return;
      if (!moved) { moved = true; this.dragging = true; target.setPointerCapture(pointerEvent.pointerId); }
      const level = start + (startTop - moveEvent.clientY) / 4; if (Math.abs(level - last) >= 0.5) { this.nudge(crosspoint!, level - coms.crosspoint(crosspoint!.dataset.src!, crosspoint!.dataset.dst!).db); last = level; }
    };
    const up = () => {
      target.removeEventListener('pointermove', move);
      if (moved) {
        // a drag is not a click: swallow the click that follows it
        target.addEventListener('click', (clickEvent) => clickEvent.stopPropagation(), { once: true, capture: true });
        this.dragging = false;
        this.render();
      }
    };
    target.addEventListener('pointermove', move);
    target.addEventListener('pointerup', up, { once: true });
    target.addEventListener('pointercancel', up, { once: true });
  }

  /** Handles the wheel on a knob or a crosspoint. Why: a fine change of level. */
  protected wheel(wheelEvent: WheelEvent): void {
    if (!coms.online) return;
    const crosspoint = (wheelEvent.target as HTMLElement).closest<HTMLElement>('[data-xp]');
    const knob = (wheelEvent.target as HTMLElement).closest<HTMLElement>('.ir-knob[data-ir-mod]');
    if (!crosspoint && !knob) return;
    wheelEvent.preventDefault();
    if (crosspoint) { this.nudge(crosspoint, wheelEvent.deltaY < 0 ? 1 : -1); return; }
    const control = knobOf(knob!.dataset.irMod!, knob!.dataset.irKey!);
    const step = control ? wheelTravel(wheelEvent, control.panelKnob) : 0;
    if (control && step) this.turn(knob!, toT(control.panelKnob, control.get()) + step);
  }
}
