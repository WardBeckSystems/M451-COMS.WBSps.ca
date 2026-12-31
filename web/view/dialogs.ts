/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the lists, keyboards and tapes that a touch on a screen opens.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 * Acronyms: MXL (Media eXchange Layer), IFB (Interruptible Foldback), VU (Volume Unit).
 */

import { openAnc } from '../anc-screen';
import { names, setName, nice, DESTINATION_GROUPS, whatIs } from '../names';
import { dotMenuOpenFrom, closeDotMenu, type DotChoice, openDotMenu } from '../../../src/views/xtm/lib/dot-select';
import { coms, type ReceiverSlot, LINES, type Kind } from '../coms';
import { racks } from '../../../src/audio/engine/racks';
import { editTape } from '../../../src/modules/masking-tape';
import { tapes } from '../panels/panel-parts';
import { PANEL } from '../../../src/app/lower-unit-switcher';
import { type DotKeyboard, openDotKeyboard } from '../../../src/views/xtm/lib/dot-keyboard';
import { SUPER_MODULES } from '../panels/super-panel';
import { setKeyPage, pageStep, keyPage, keyTarget, setKeyTarget } from '../keys';
import { CELLS } from '../panels/line-cells';
import { orderChoices, orderOf } from '../panels/ifb-panel';
import { testChoices, testOn, setTest } from '../test-points';
import { ComsPaintView } from './paint';

/** The lists, keyboards and tapes that a touch on a screen opens. Why: ComsView is made of layers, one job in each file. */
export class ComsDialogsView extends ComsPaintView {
  /** Handles a touch on a message screen: it opens the history and the reply. Gives true when it handled the event. */
  protected messages(clickEvent: Event): boolean {
    const screenElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-anc]');
    if (!screenElement) return false;
    clickEvent.preventDefault();
    const id = screenElement.dataset.comsAnc!, panelNumber = id.slice(3);
    openAnc(screenElement, names[`${id.startsWith('stn') ? 'STN' : 'PNL'}${panelNumber}`] || `${id.startsWith('stn') ? 'TURRET' : 'PANEL'} ${panelNumber}`);
    return true;
  }

  /**
   * Handles a click on the CUE screen or the `RX` lamp: it opens the list of inputs (the sound cards first, then each
   * MXL flow) and sets the pick. Gives true when it handled the event. Why: each panel picks its inputs.
   */
  protected pickInput(clickEvent: Event): boolean {
    const screenElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-pick]');
    if (!screenElement) return false;
    clickEvent.preventDefault();
    clickEvent.stopPropagation();
    if (dotMenuOpenFrom(screenElement)) { closeDotMenu(); return true; }
    if (!coms.online) return true;
    const slot = screenElement.dataset.comsPick as ReceiverSlot, cue = /cue\d$/.test(slot);
    const current = coms.state.rx[slot]?.flow ?? '';
    const choices: DotChoice[] = [
      { value: '', label: cue ? 'PROGRAM' : '- none -' },
      // ungrouped, so it opens as the STREAM MANAGER: families, and type to filter (user, 2026-12-09: "this program
      // should be a search list with filter")
      ...(coms.state.hw_inputs ?? []).map((input): DotChoice => ({ value: input.id, label: `SOUND CARD ${input.label}` })),
      ...racks.flows.filter((flow) => !flow.id.startsWith('wbs-coms-')).map((flow): DotChoice => ({ value: flow.id, label: `${flow.label} (${flow.channels})`, title: `${flow.channels} ch · ${flow.rate / 1000} kHz` })),
    ];
    if (current && !choices.some((choice) => choice.value === current)) choices.push({ value: current, label: coms.state.rx[slot]?.label || current });
    // its title: whose input it is (`LINE 3 RX`, `PANEL 3 CUE`, `TURRET 3 MIC`)
    const [, slotKind = '', slotNumber = ''] = /^([a-z]+?)(?:cue)?(\d)$/.exec(slot.startsWith('cue') ? `line${slot.slice(3)}` : slot) ?? [];
    const who = { line: 'LINE', pnl: 'PANEL', stn: 'TURRET' }[slotKind] ?? slotKind.toUpperCase();
    openDotMenu(screenElement, choices, current, (flow) => coms.set({ rx: { [slot]: flow } }), undefined, `${who} ${slotNumber} ${cue ? 'CUE' : slotKind === 'stn' ? 'MIC' : 'RX'}`);
    return true;
  }

  /**
   * Handles a click on the tape of a strip: write, colour or draw on it in place (src/modules/masking-tape.ts).
   * Gives true when it handled the event. Why: the user labels the keys.
   */
  protected tape(clickEvent: Event): boolean {
    const tapeElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('.coms-tape[data-mtape]');
    if (!tapeElement) return false;
    clickEvent.preventDefault();
    clickEvent.stopPropagation();
    editTape(tapeElement, tapes, () => this.render(), tapeElement.closest('.coms-nums4') ? 48 : 24);
    return true;
  }

  /**
   * Handles a click on a yellow name screen: the dot keyboard names the endpoint. Gives true when it handled the
   * event. Why: yellow = a label of the user.
   */
  protected rename(clickEvent: Event): boolean {
    const screenElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-name]');
    if (!screenElement) return false;
    clickEvent.preventDefault();
    clickEvent.stopPropagation();
    const longest = screenElement.dataset.comsMax ? +screenElement.dataset.comsMax : PANEL === `M494.${screenElement.dataset.comsName!.slice(4)}` ? 16 : 10;
    // Each kind has its own names (LINE n the M494, `PNL n` the M7880, `STN n` the M7886). Control+← / → (or Control+Enter) goes
    // to the next of the same kind.
    const [, kind = 'LINE'] = /^([A-Z]+)\d+$/.exec(screenElement.dataset.comsName!) ?? [];
    const what: Record<string, string> = { LINE: 'LINE', PNL: 'M7880 PANEL', STN: 'M7886 TURRET' };
    // an M7888's group name (SP<n>.<group>): its own title, no neighbour
    const groupMatch = /^SP(2?)M(\d+)\.(\d+)$/.exec(screenElement.dataset.comsName!);
    const keyboardFor = (nameKey: string): DotKeyboard => ({ title: groupMatch ? `SUPER PANEL ${groupMatch[1] ? 2 : 1} GROUP ${+groupMatch[3]! * SUPER_MODULES + +groupMatch[2]!}` : `${what[kind] ?? kind} ${nameKey.slice(kind.length)}`, value: names[nameKey] ?? '', maximum: longest,
      // T9 offers the names on the panels first: the lines' names and what they receive
      words: [...Object.values(names), ...Object.values(coms.state.rx).map((receiver) => receiver?.label ?? '')].filter(Boolean) as string[], done: (value) => { setName(nameKey, value); this.render(); },
      neighbour: (direction) => { if (groupMatch) return null; const neighbourNumber = +nameKey.slice(kind.length) + direction; return neighbourNumber >= 1 && neighbourNumber <= LINES.length ? keyboardFor(`${kind}${neighbourNumber}`) : null; } });
    openDotKeyboard(keyboardFor(screenElement.dataset.comsName!));
    return true;
  }

  /**
   * Handles a click on a key cell's name screen of a line or panel: it opens the list of what the cell can be and
   * assigns it (web/keys.ts). Gives true when it handled the event.
   *
   * Why: any key can be given a new line, panel, turret or talk-back bus (user, 2026-12-12). It needs no TAP: the keys
   * then work the crosspoints of the assignment.
   */
  protected assign(clickEvent: Event, menu = false): boolean {
    const screenElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-assign]');
    if (!screenElement) return false;
    clickEvent.preventDefault();
    clickEvent.stopPropagation();
    if (screenElement.dataset.comsPage && !menu) {
      // the M7887's screen: a tap steps to the next page (the click after a hold opened the list does not)
      if (performance.now() < this.heldUntil) return true;
      if (dotMenuOpenFrom(screenElement)) { closeDotMenu(); return true; }
      const panel = screenElement.dataset.comsPage;
      setKeyPage(panel, pageStep(keyPage(panel), 1));
      this.render();
      return true;
    }
    if (dotMenuOpenFrom(screenElement)) { closeDotMenu(); return true; }
    const [panel = '', cellText = '0'] = screenElement.dataset.comsAssign!.split(':');
    const cellIndex = +cellText, kind: Kind = panel.startsWith('PNL') ? 'PNL' : 'LINE', panelNumber = +panel.slice(kind.length), defaultCell = CELLS[cellIndex];
    const defaultLabel = defaultCell === undefined ? 'NOTHING' : defaultCell === panelNumber ? 'PARTY + TALK' : defaultCell === 'ALL' ? 'ALL' : nice(`${kind}${defaultCell}`);
    const choices: DotChoice[] = [
      { value: '', label: `${defaultLabel} (default)` },
      { value: 'ALL', label: `ALL ${kind === 'PNL' ? 'PANELS' : 'LINES'}`, group: 'ALL' },
      ...DESTINATION_GROUPS.flatMap(([group, destinations]) => destinations.filter((destination) => destination !== panel).map((destination): DotChoice => ({ value: destination, label: nice(destination), group: group === 'TB' ? 'TALK BACK' : group, title: `${nice(destination)}${whatIs(destination)}` }))),
    ];
    openDotMenu(screenElement, choices, keyTarget(panel, cellIndex) ?? '', (target) => { setKeyTarget(panel, cellIndex, target); this.render(); }, undefined, `${kind === 'PNL' ? 'PANEL' : 'LINE'} ${panelNumber} KEY ${cellIndex + 1}`);
    return true;
  }

  /**
   * Opens the list of what a key cell can be after the pointer is held 0.5 s on the M7887's names screen.
   *
   * Why: a tap on that screen steps the page (user, 2026-12-13), so assigning a key (user, 2026-12-12) is a hold, by
   * finger as by mouse (or a right click). The screen keeps touch-action: manipulation, so a finger can still scroll
   * the rack; the browser then sends pointercancel, which drops the hold.
   */
  protected hold(pointerEvent: PointerEvent): void {
    const screenElement = (pointerEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-page]');
    if (!screenElement || pointerEvent.button > 0) return;
    const startLeft = pointerEvent.clientX, startTop = pointerEvent.clientY;
    const stop = () => { clearTimeout(timer); screenElement.removeEventListener('pointermove', move); };
    const move = (moveEvent: PointerEvent) => { if (Math.hypot(moveEvent.clientX - startLeft, moveEvent.clientY - startTop) > 8) stop(); };
    const timer = setTimeout(() => { stop(); this.heldUntil = performance.now() + 700; this.assign(pointerEvent, true); }, 500);
    screenElement.addEventListener('pointermove', move);
    for (const eventName of ['pointerup', 'pointercancel', 'pointerleave'] as const) screenElement.addEventListener(eventName, stop, { once: true });
  }

  /**
   * Handles a click or right click on an INTERRUPT ORDER screen: it opens the list of what the input can be and sets
   * the pick. Gives true when it handled the event. Why: the IFB's order.
   */
  protected order(clickEvent: Event): boolean {
    const screenElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-order]');
    if (!screenElement) return false;
    clickEvent.preventDefault();
    clickEvent.stopPropagation();
    if (dotMenuOpenFrom(screenElement)) { closeDotMenu(); return true; }
    if (!coms.online) return true;
    const [ifbNumber, place] = screenElement.dataset.comsOrder!.split(':').map(Number);
    openDotMenu(screenElement, orderChoices(), orderOf(ifbNumber)[place] ?? '', (input) => coms.set({ ifb: { n: ifbNumber, slot: place + 1, input: input } }), undefined, `IFB ${ifbNumber} interrupt ${place + 1}`);
    return true;
  }

  /**
   * Handles a click on a TEST VU's screen: it opens the list of what the VU can read. Gives true when it handled the
   * event. Why: the TEST VU picks.
   */
  protected test(clickEvent: Event): boolean {
    const screenElement = (clickEvent.target as HTMLElement).closest<HTMLElement>('[data-coms-test]');
    if (!screenElement) return false;
    clickEvent.preventDefault();
    clickEvent.stopPropagation();
    if (dotMenuOpenFrom(screenElement)) { closeDotMenu(); return true; }
    const pointIndex = +screenElement.dataset.comsTest!;
    openDotMenu(screenElement, testChoices(), testOn[pointIndex]!, (point) => { setTest(pointIndex, point); this.render(); }, undefined, `VU ${pointIndex + 1} reads`);
    return true;
  }
}
