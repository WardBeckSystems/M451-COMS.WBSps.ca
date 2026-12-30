/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the draw of the rack: which modules, in which order.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 * Acronyms: SDP (Session Description Protocol).
 */

import { tapeBusy } from '../../../src/modules/masking-tape';
import { zonesNow, names } from '../names';
import { LINES, coms } from '../coms';
import { fed, turretSdpTapes } from '../panels/turret-chain';
import { PANEL } from '../../../src/app/lower-unit-switcher';
import { SUPER_PANELS, superRack } from '../panels/super-panel';
import { escapeMarkup } from '../../../src/core/escape-markup';
import { c303Html, paintCaptions } from '../../../src/app/captioner-feed';
import { markDrawn, patchRack } from '../../../src/modules/rack-patch';
import { mountMc3, setMasterControlVenue } from '../mc3';
import { ancPanels } from '../anc-screen';
import { ancLog } from '../anc-log';
import { talkbackFace } from '../panels/talkback-panel';
import type { Frame } from './frame';
import { lineFace } from '../panels/line-face';
import { matrixModules } from '../panels/matrix-panel';
import { ifbModules } from '../panels/ifb-panel';
import { testModules } from '../panels/test-meters';
import { jumpModule, microcomModule } from '../panels/rack-extras';
import { meetingBridges } from '../../../src/modules/meeting-bridge';
import { turretStations } from '../panels/turret-stations';
import { ComsViewState } from './view-state';

/** The draw of the rack: which modules, in which order. Why: ComsView is made of layers, one job in each file. */
export class ComsRackView extends ComsViewState {
  /**
   * Draws the modules again from the state, unless a label is being written or a knob is in the hand. Why: on each
   * change of shape.
   */
  protected render(): void {
    if (tapeBusy(this.element)) return;
    if (this.dragging) return; // the knob in the hand keeps its element
    if (this.element.querySelector('.mtape-in') === document.activeElement && document.activeElement) return; // a label being written
    this.zonesDrawn = zonesNow();
    // a turret's name or tape changed: its chain shows the new ~name (fed())
    const fedNow = LINES.map((turretNumber) => `${fed(turretNumber, 2)}|${fed(turretNumber, 3)}`).join('\n');
    if (fedNow !== this.fedDrawn) { this.fedDrawn = fedNow; this.chainRacks.forEach((chainRack) => chainRack.redraw()); }
    // the turrets' tapes into the SDP of their streams, when they change (and again when the Tap comes back)
    if (coms.online) { const tapesJson = JSON.stringify(turretSdpTapes()); if (tapesJson !== this.sdpTapes) { this.sdpTapes = tapesJson; coms.tapes(JSON.parse(tapesJson)); } } else this.sdpTapes = '';
    const state = coms.state;
    const talkSide = talkbackFace(state);
    const frame: Frame = { slot: this.slot.bind(this), pick: this.pick.bind(this) };
    const lines = LINES.map((lineNumber) => lineFace(frame, state, lineNumber, PANEL === `M494.${lineNumber}`));
    const superRacks = PANEL ? [] : [...Array(SUPER_PANELS).keys()].map((superPanel) => superRack(frame, state, talkSide, superPanel));
    const supers = superRacks[0] ?? [];
    // the second super panel: a rack page of its own after the first
    const super2 = (superRacks[1] ?? []).map((html, index) => (index ? html : html.replace('data-rack-units="1"', 'data-rack-units="1" data-rack-break="page"')));
    const modular = supers.length ? lines.map((html, index) => (index ? html : html.replace('data-rack-units="1"', 'data-rack-units="1" data-rack-break="page"'))) : lines;
    // PANELS (user, 2026-12-08: "each of these panels should be on the rack to start", "then a pop out button on the
    // panel"): every M7880 racked, on tabs of their own (the footer's PANELS lists them), each with its POP OUT key
    const panels = PANEL ? [] : LINES.map((lineNumber) => {
      const out = lineFace(frame, state, lineNumber, true).replace(/<\/section><\/div>$/, `<button type="button" class="coms-popout coms-popout-face" data-coms-popout="M494.${lineNumber}" title="${escapeMarkup(`M7880 · PANEL ${lineNumber} alone in its own window, at its own address (…/M494.${lineNumber})`)}">POP OUT</button></section></div>`);
      return lineNumber === 1 ? out.replace('data-rack-units="5"', 'data-rack-units="5" data-rack-break="page"') : out;
    });
    const ifbs = ifbModules(frame, state);
    const [matrix, matrix2] = matrixModules(frame, state);
    const tests = testModules(frame);
    const mc3 = microcomModule();
    const stations = turretStations(frame, state);
    // each turret then its chain (its own element, put in after the mount)
    const turrets = stations.flatMap((html, index) => (this.chains[index] ? [html, `<div class="coms-chain" data-coms-chain="${index + 1}"></div>`, c303Html(`stn${index + 1}`, names[`STN${index + 1}`] ?? '')] : [html]));
    // the captioners of the panels and of the lines: a tab, a bucket each
    const captions = (['PNL', 'LINE'] as const).flatMap((kind) => LINES.map((lineNumber) => c303Html(`${kind.toLowerCase()}${lineNumber}`, names[`${kind}${lineNumber}`] ?? '', lineNumber === 1 ? (kind === 'PNL' ? 'page' : 'rack') : '')));
    // a lone panel at its own address: only that module
    if (PANEL && this.options.part !== 'ifb') {
      this.mount([...lines.filter((_, index) => `M494.${LINES[index]}` === PANEL), ...stations.filter((_, index) => `M7886.${LINES[index]}` === PANEL)]);
      return;
    }
    this.mount(this.options.part === 'ifb' ? ifbs : [
      // the M451, its eight key modules and the M5040R (the way to the MATRIX is on it); a panel alone: the M451 and the way
      ...(supers.length ? supers : [this.slot(this.pick('op', 'OPERATOR MIC') + this.pick('prod', 'PRODUCER MIC'), 'M451', 'M451', 'Talkback', talkSide), jumpModule(2, 'MATRIX', 'To the Talk Crosspoints', 'MATRIX<br>→')]),
      // the MATRIX a rack of its own (two halves, five wide each), its way back on its right half
      ...super2, matrix, matrix2, ...meetingBridges.map((bridge) => bridge.html()), ...tests, mc3, ...turrets, ...panels, ...modular, ...captions]);
    // the chains' own elements in their places (a new bay came with empty stand-ins)
    // patchRack keeps a chain in its place: it is marked as drawn from the stand-in's HTML (HyperText Markup Language) (rack-patch.ts markDrawn).
    this.element.querySelectorAll<HTMLElement>('.coms-chain').forEach((standIn) => {
      const chain = this.chains[+standIn.dataset.comsChain! - 1];
      if (chain && standIn !== chain) { markDrawn(chain, standIn.outerHTML); standIn.replaceWith(chain); }
    });
    const glass = this.element.querySelector<HTMLElement>('[data-mc3]');
    if (glass) mountMc3(glass);
    const venue = this.element.querySelector<HTMLSelectElement>('[data-mc3-venue]');
    if (venue && !venue.dataset.wired) {
      venue.dataset.wired = '1';
      venue.addEventListener('change', () => { void setMasterControlVenue(Number(venue.value)).then((said) => console.info(`[microcom] ${said}`)); });
    }
  }

  /**
   * Puts the modules up with patchRack (src/modules/rack-patch.ts): a module whose values changed is updated in
   * place, a changed module is swapped, the others stay.
   *
   * Why: the user asked for it (user, 2026-12-05: "every time I click a button on the intercom the intercom matrix
   * pops in and redraws itself"). A whole new bay came in without the rack's .rack-spill (the MATRIX on the next
   * tab) and showed until the rack fitted again. #43: one lamp or label changed, and before, its whole module was
   * built again.
   */
  protected mount(parts: string[]): void {
    const isIfb = this.options.part === 'ifb';
    const html = isIfb ? parts.join('') : `<div class="wbs-bay ir-bay coms-bay">${parts.join('')}</div>`;
    // The same rack as the last time (most polls): parse nothing.
    if (html === this.built && (isIfb ? this.element.firstElementChild : this.element.querySelector(':scope > .coms-bay'))) return;
    this.built = html;
    if (!patchRack(this.element, html)) return;
    this.paintTargets = null; // paint() finds its lamps and bars again.
    ancPanels.paint(this.element); // a face drawn new has a dark message screen
    ancLog.paint(this.element);
    paintCaptions(this.element);
    this.drawn = null; // Paint the lamps again.
  }
}
