/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The COMS rack: the INTERCOM tab of the XTM (Ward-Beck XTM console).
 *
 * The user asked for it (user, 2026-12-04: "a whole rack called COMS … the M451, the talkback, the headphone
 * interrupt, the bus slating, the coms line, the transmit, the receiver, the party bus … like talk busses … an
 * operator `mic` … a push button that routes to all of them … these crosspoints and send levels should be adjustable …
 * 32ME, that ilk screen"). It started with four talk buses and four coms lines (2026-12-04: "make it 8 coms lines").
 * The COMS rack has the M451, eight M494s and the MATRIX. The IFBs show in the Monitoring rack (user, 2026-12-04:
 * "these belong in the monitoring section"): the same view with `part: 'ifb'`, which the host mounts there.
 *
 * The modules:
 * - M451 TALKBACK (1977): the OPERATOR and PRODUCER microphones, each heard while its TALK key is in; THRESHOLD (the 5:1
 *   compressor), LEVEL; SLATE (the 25 hertz slating oscillator); the routing keys TB 1 … 4, PARTY, ALL.
 * - M7887 LINE ×8 (its ids stay M494.<n>): a coms line: what comes back (its receiver), TALK (the M451 down the line), CUE (PROGRAM down the
 *   line), PARTY (on the party bus, which it hears minus its own voice), the TALK and CUE send levels.
 * - M7880 `PNL` ×8: the wide line panel (PANELS tabs; POP OUT at …/M494.<n>), with the keys of the M494 on its own `PNL`
 *   n.
 * - IFB (Interruptible Foldback, in the Monitoring rack): the headphone interrupt: a program receiver, the inputs that interrupt it, and how
 *   far it goes DOWN.
 * - M7886 ×8: the ANNOUNCER TURRET, `STN n` (user, 2026-12-06: "These are Announcer Turrets", "new number"; "this
 *   should be a turret as well, I would like a rack of these in the intercoms", "4 modules wide that can pop out"):
 *   the speaker grille, `MIC ON` / `OFF` (its microphone, receiver `stn<n>`, latched), TALKBACK (open while held), SPEAKER LEVEL
 *   and HEADSET L / R (what it hears: its own `STN n` mix, on `wbs-coms-stn<n>`). It has its own tab. POP OUT under its
 *   bottom screw puts it alone in a window at ward-beck.ca/M7886.<n>.
 * - CHAIN ×8: the processing of the microphone beside each turret (user, 2026-12-10: "Right beside each announcer turret I
 *   would like an `EQ` and Compressor and GATE. So turret then channel of processing for the microphone", "each turret
 *   needs this rack setup so now 8 racks"): M467.<40+n> gate → M462B.<40+n> equaliser → M466.<40+n> compressor, with its
 *   M466M meter beside it (the gate first: user, 2026-12-10). These are the insert racks' own faces and DSP (Digital Signal Processing)
 *   (src/modules/insert-rack.ts, in this bay: InsertHost). The Tap wires them (COMS rust wire_chains) and hears the
 *   microphone of `STN n` through them. The IN key of each module is its bypass. Turret n starts a rack of its own: 4 + 4
 *   modules.
 * - M755 ×8: the TALLY beside each turret (user, 2026-12-10: "the module beside the turret should be the TALLY
 *   module … a BIG LIGHT that turns on when the `mic` turns on … a FLICK button square one that flicks the tally
 *   light"; 2026-12-12: "`MIC` on is RED... `mic` off is green"): the archive's M755 1-Lamp Driver Module (1971), one
 *   big lamp, and FLICK (it blinks the lamp while held, three blinks at least). Its lamps are IS-07 tallies
 *   (NMOS-IS-07 tally.ts). It lights red also while an NDI (Network Device Interface) transmitter sends the turret's voice and the far end
 *   puts it on program (stn.program, NDI.WBSps.ca#4).
 * - C303 CAPTIONING ×24 (Captioner.WBSps.ca; user, 2026-12-16: "I would like each announcer to go through a closed
 *   caption module", "each whisper module should be independent"): the last module of each turret's bucket, after the
 *   M466M, and a bucket each for the panels and the lines. Its C304 remote is a strip on the M7886 and the M7880
 *   ("the C304 is a remote for this and should be on the terminal").
 * - MATRIX ×2: the 32ME's kind of screen, five modules wide each, a whole rack together: each source × destination.
 *   The rows go over the two (TALK · PROGRAM · LINES · PANELS, then TURRETS · ROUTER); the columns are in groups
 *   (TALK BUSES · LINES · PANELS · TURRETS · PARTY · IFB · `AUX` · ZONE). A crosspoint is lit when on, with its send
 *   level in it (click: on / off; wheel or drag: level; double-click: 0 decibels). PROGRAM's receiver is under it.
 *
 * Each panel is its own endpoint (user, 2026-12-09: "the intercom matrix should be much larger", "the announcer
 * turrets and the panels and the intercoms are all different panels", "8 announce turrets, then 8 panels then 8
 * module panels"). LINE n (M7887), `PNL n` (M7880) and `STN n` (M7886) each have their own receiver (`line<n>` / `pnl<n>` /
 * `stn<n>`, picked at its `RX` lamp), their own row and column on the MATRIX, and their own transmit. The keys of a
 * panel work its own crosspoints: the M494's to the other LINEs, the M7880's to the other PNLs. The lines and panels
 * each have their own CUE input.
 *
 * The Tap does the audio (SUB MODULE - COMS.WBSps.ca/rust → /api/coms). The talk buses, the line transmits, the party bus and the
 * IFBs are MXL (Media eXchange Layer) flows (wbs-coms-tb1 …) for the router and each receiver. Without the Tap, the modules show in colour
 * with nothing lit, and the receivers say 'no TAP'.
 *
 * Files: index.ts (the view and what it listens to), panels/ (one file for each panel: its drawing and its parts),
 * view/ (the layers of the view), coms.ts (the client of /api/coms), names.ts (the names), test-points.ts
 * (the TEST VU (Volume Unit) points), mc3.ts and mc3-socket.ts (MICROCOM III), coms.css.
 */

import { installKnobDefs, InsertRack } from '../../src/modules/insert-rack';
import { isShown, onShown, shownFrames } from '../../src/modules/visible-loop';
import { zonesNow } from './names';
import { coms, LINES } from './coms';
import { onState } from '../../src/state/statebase';
import { onPanels, PANEL, popOutPanel } from '../../src/app/lower-unit-switcher';
import { captioner, paintCaptions, pressCaptions } from '../../src/app/captioner-feed';
import { ancPanels } from './anc-screen';
import { ancLog } from './anc-log';
import { racks } from '../../src/audio/engine/racks';
import { chainFaces, onChain } from './panels/turret-chain';
import { registerApiHover } from '../../src/app/api-hover';
import { watchTimers } from '../../src/app/timer-feed';
import { ComsApiView } from './view/api-card';

export type { ComsViewOptions } from './view/view-state';

/**
 * The view of the COMS rack (or of the IFBs): it draws the modules, follows the Tap, and sends the user's changes.
 * Why: src/app.ts mounts it on the INTERCOM tab and in the Monitoring rack.
 */
export class ComsView extends ComsApiView {
  /**
   * Wires the view: lazy polls and draws while it shows, the chains of the turrets, the clicks, keys, picks, drags
   * and wheel, the API (Application Programming Interface) hover and the frame loop. Why: the host calls it once.
   */
  build(): this {
    installKnobDefs();
    // Lazy: poll and draw only while on screen. The IFBs' element is display: contents and has no box, so watch the bay
    // of its rack.
    const seen = (this.options.part === 'ifb' ? this.element.parentElement : null) ?? this.element;
    // Draw when on screen, else once when it next shows (#66: a hidden INTERCOM drew again on each poll of the racks).
    let owed = false;
    const due = () => { if (isShown(seen)) this.render(); else owed = true; };
    // On show: draw what it owes, or when it was not drawn with the current zone names. (A draw that was skipped under
    // a
    // label being written or a knob in the hand owes nothing; the zone names of the place can have come then.)
    onShown(seen, (on) => { if (on && (owed || this.zonesDrawn !== zonesNow())) { owed = false; this.render(); } });
    coms.onChange(due);
    // the tapes, names and key assignments that another window or machine wrote (the STATEBASE)
    onState((stateKey) => /^xtm\.(coms|meters)\.tape|^xtm\.coms\.(keys|names)$/.test(stateKey), due);
    onPanels(due); // a line moved out to its own window, or back
    coms.watch(seen);
    if (this.options.part !== 'ifb') { captioner.watch(seen, this.element, () => paintCaptions(this.element)); ancPanels.watch(seen, this.element); if (!PANEL) ancLog.watch(seen, this.element); }
    racks.onChange(due); // the flows the receivers offer
    addEventListener('xtm-coms-zones', due); // the place's loudspeaker zones named (the MATRIX's ZONE columns)
    racks.watch(seen);
    // The chains of the turrets (not in the IFBs of the Monitoring rack, and not in the window of a panel alone).
    if (this.options.part !== 'ifb' && !PANEL) {
      this.chains = LINES.map((turretNumber) => {
        const chain = document.createElement('div');
        chain.className = 'coms-chain';
        chain.dataset.comsChain = String(turretNumber);
        this.chainRacks[turretNumber - 1] = new InsertRack(chain, chainFaces(turretNumber), 'TR', { seen, rack: turretNumber, places: 4 }).build();
        return chain;
      });
    }
    this.render();
    this.element.addEventListener('click', (clickEvent) => {
      if (onChain(clickEvent)) return;
      // under the bottom screw (user, 2026-12-06: "click the screw to 'Get to the bottom of that'"): the line alone in
      // its own window
      const popOutLink = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-popout]');
      if (popOutLink) { clickEvent.preventDefault(); popOutPanel(popOutLink.dataset.comsPopout!, coms.online); return; }
      if (this.messages(clickEvent) || pressCaptions(clickEvent)) return;
      if (!this.tape(clickEvent) && !this.assign(clickEvent) && !this.order(clickEvent) && !this.test(clickEvent) && !this.rename(clickEvent) && !this.pickInput(clickEvent)) this.click(clickEvent); });
    this.element.addEventListener('contextmenu', (menuEvent) => {
      if (onChain(menuEvent)) return;
      // a hold on the M7887's screen opened its list already (a finger's long press also sends contextmenu)
      if ((menuEvent.target as HTMLElement).closest('[data-coms-page]') && performance.now() < this.heldUntil) { menuEvent.preventDefault(); return; }
      if (!this.assign(menuEvent, true) && !this.order(menuEvent)) this.test(menuEvent);
    });
    // TALKBACK from the keyboard: open while Space / Enter is held
    const talkbackKey = (keyEvent: KeyboardEvent, on: boolean) => {
      const button = (keyEvent.target as HTMLElement).closest<HTMLElement>('button[data-ir-key="talkback"][data-ir-mod^="M7886."]');
      if (!button || (keyEvent.key !== ' ' && keyEvent.key !== 'Enter')) return false;
      keyEvent.preventDefault();
      if (!keyEvent.repeat && coms.online) { coms.set({ stn: { n: +button.dataset.irMod!.slice(6), talkback: on } }); button.classList.toggle('active', on); }
      return true;
    };
    this.element.addEventListener('keyup', (keyEvent) => { talkbackKey(keyEvent, false); });
    this.element.addEventListener('keydown', (keyEvent) => { if (talkbackKey(keyEvent, true)) return; const bridgeScreen = (keyEvent.target as HTMLElement).closest<HTMLElement>('[data-jitsi] .bw-screen'); if (bridgeScreen && (keyEvent.key === 'Enter' || keyEvent.key === ' ')) { keyEvent.preventDefault(); bridgeScreen.click(); return; } if ((keyEvent.key === 'Enter' || keyEvent.key === ' ') && (this.messages(keyEvent) || pressCaptions(keyEvent))) return; if (!onChain(keyEvent) && (keyEvent.key === 'Enter' || keyEvent.key === ' ') && !this.assign(keyEvent) && !this.order(keyEvent) && !this.pickInput(keyEvent)) this.rename(keyEvent); });
    this.element.addEventListener('change', (changeEvent) => {
      if (onChain(changeEvent)) return;
      const select = (changeEvent.target as HTMLElement).closest<HTMLSelectElement>('select[data-coms-rx]');
      if (select) coms.set({ rx: { [select.dataset.comsRx!]: select.value } });
    });
    this.element.addEventListener('dblclick', (clickEvent) => {
      if (onChain(clickEvent)) return;
      const crosspoint = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-xp]');
      if (crosspoint) coms.set({ xp: { src: crosspoint.dataset.src!, dst: crosspoint.dataset.dst!, db: 0 } });
    });
    this.element.addEventListener('pointerdown', (pointerEvent) => { if (!onChain(pointerEvent)) { this.hold(pointerEvent); this.drag(pointerEvent); } });
    this.element.addEventListener('wheel', (wheelEvent) => { if (!onChain(wheelEvent)) this.wheel(wheelEvent); }, { passive: false });
    registerApiHover((element) => this.apiOf(element));
    // lazy: a frame loop only while on screen, and it draws only when the TAP said something new (or the rack was drawn
    // again)
    watchTimers(seen);
    shownFrames(seen, () => {
      this.vanes();
      this.timerCounts();
      if (coms.stamp === this.stamp && this.element.firstElementChild === this.drawn) return;
      this.stamp = coms.stamp;
      this.drawn = this.element.firstElementChild;
      this.paint();
    });
    return this;
  }
}
