/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * MICROCOM III in the INTERCOM rack: the MicroCOM III Assignment Software of the Microcom-Simulator repository
 * (submodule SUB MODULE - Microcom-Simulator/, src/mc3), with its 80 × 25 screen on a face four modules wide.
 *
 * The user asked for it (user, 2026-12-05: "the Microcom software emulation … the software from the microcom 3 … I
 * would like that repository to be tied to this … AND the intercom emulator running in rust as a module behind the
 * scenes").
 *
 * Its matrix engine (150 productions × 64 ports; production n is venue n, so the panels of each place are always
 * there) runs in the Ward-Beck Audio Tap (Microcom-Simulator rust/, /api/microcom). The Tap carries the WebSocket
 * that the software expects over its HTTP (HyperText Transfer Protocol) (mc3-socket.ts). Without the Tap, the simulator's own engine runs in this
 * browser (a SharedWorker, saved in IndexedDB), so that the screen always works. The status panel of the software
 * tells which ("Matrix Engine: Ward-Beck Audio Tap" / "this browser").
 *
 * The software starts the first time the module shows. The canvas is one element, and it moves into the module each
 * time the rack is drawn again.
 *
 * Why a separate file: the MICROCOM screen and its venues are one job, apart from the COMS faces. index.ts uses it.
 */

import { App } from '../SUB MODULE - Microcom-Simulator/src/mc3/core/app';
import type { WebSocketLike } from '../SUB MODULE - Microcom-Simulator/src/mc3/core/engine';
import { CanvasRenderer } from '../SUB MODULE - Microcom-Simulator/src/mc3/canvas';
import { keyOf } from '../SUB MODULE - Microcom-Simulator/src/mc3/webkeys';
import { openEngineSocket } from '../SUB MODULE - Microcom-Simulator/src/local/socket';
import { VENUES, masterControl } from '../SUB MODULE - Microcom-Simulator/src/local/venues';
import { tapHasEngine, TapSocket } from './mc3-socket';
import { escapeMarkup } from '../../src/core/escape-markup';

/**
 * Where the matrix engine runs: in the Tap or in this browser. Why: it is asked once, when the screen first shows;
 * the software tells it on its status panel ("Matrix Engine:").
 */
let engine: 'tap' | 'browser' = 'browser';

/** The one canvas of the screen. Why: it moves from module to module and keeps its state. */
let canvas: HTMLCanvasElement | null = null;
/** The renderer of the screen on the canvas. Why: fit() sizes it. */
let renderer: CanvasRenderer | null = null;
/** True when the software runs. Why: it starts only once. */
let started = false;
/** The running software, once it starts. Why: a picked place switches its production (showVenue). */
let app: App | null = null;

/** Gives the one canvas of the page. Why: the keyboard goes to the software while the canvas has focus. */
function screenCanvas(): HTMLCanvasElement {
  if (canvas) return canvas;
  const element = document.createElement('canvas');
  element.className = 'mc3-canvas';
  element.tabIndex = 0;
  element.setAttribute('aria-label', 'MICROCOM III, 80 × 25 screen: click to type');
  canvas = element;
  return element;
}

/**
 * Starts the software on the canvas once: the production from the last visit, printing as a download, the keys and
 * paste to the software, then the engine (the Tap's or this browser's). Why: the screen starts when it first shows.
 */
function start(screen: HTMLCanvasElement): void {
  if (started) return;
  started = true;
  const production = (() => { try { return Number(localStorage.getItem('mc3.prod') ?? '1') - 1; } catch { return 0; } })();
  const software = new App({
    url: 'ws://microcom/ws',
    factory: () => (engine === 'tap' ? new TapSocket() : openEngineSocket('ws://microcom/ws') as unknown as WebSocketLike),
    server: '-',
    production: Number.isFinite(production) ? production : 0,
    host: {
      beep: () => {},
      print: (name: string, text: string) => {
        const url = URL.createObjectURL(new Blob([Uint8Array.from(text, (character) => character.charCodeAt(0) & 0xff)], { type: 'text/plain' }));
        const link = document.createElement('a');
        link.href = url; link.download = name; link.click();
        setTimeout(() => URL.revokeObjectURL(url), 5000);
        return `${name} (download)`;
      },
      quit: () => { software.runtime.screen.fill(0, 0, 24, 79, 0x07); software.runtime.screen.put(0, 0, 0x07, 'MicroCOM III terminated.'); },
    },
  });
  app = software;
  software.engine.on(() => followMasterControl());
  renderer = new CanvasRenderer(screen, software.runtime.screen);
  let lastProduction = software.workspace.current;
  software.runtime.screen.onChange(() => {
    if (software.workspace.current === lastProduction) return;
    lastProduction = software.workspace.current;
    try { localStorage.setItem('mc3.prod', String(lastProduction + 1)); } catch { /* private window */ }
  });
  // While the screen has focus, the keys go to the software, not to the XTM (Ward-Beck XTM console)'s own shortcuts.
  screen.addEventListener('keydown', (keyEvent) => {
    const pressed = keyOf(keyEvent);
    if (pressed === null) return;
    keyEvent.preventDefault();
    keyEvent.stopPropagation();
    software.runtime.push(pressed);
  });
  screen.addEventListener('paste', (pasteEvent) => {
    pasteEvent.preventDefault();
    const segmenter = new Intl.Segmenter('en', { granularity: 'grapheme' });
    for (const part of segmenter.segment((pasteEvent.clipboardData?.getData('text') ?? '').replace(/[\r\n]+/g, ''))) software.runtime.push(part.segment);
  });
  screen.addEventListener('mousedown', () => screen.focus());
  fit();
  software.runtime.start();
  void tapHasEngine().then((tap) => {
    engine = tap ? 'tap' : 'browser';
    software.context.server = tap ? 'Ward-Beck Audio Tap' : 'this browser';
    void software.run();
  });
}

/** Sizes the pixels of the screen to its glass (the canvas then fills it). Why: sharp letters at each size. */
function fit(): void {
  const element = canvas, glass = element?.parentElement;
  if (!element || !renderer || !glass) return;
  // Count the rack's CSS (Cascading Style Sheets) zoom (--rack-z), so that the letters are drawn at the size that they show.
  const zoom = (glass as HTMLElement & { currentCSSZoom?: number }).currentCSSZoom ?? 1;
  const width = glass.clientWidth * zoom, height = glass.clientHeight * zoom;
  if (!width || !height) return;
  renderer.resize(width, height);
  element.style.width = '100%';
  element.style.height = '100%';
}

/** Watches the glass that holds the screen. Why: the software starts when it first shows. */
let seen: IntersectionObserver | null = null;
/** Watches the size of the glass. Why: the screen fits again when it changes. */
let sized: ResizeObserver | null = null;
/**
 * Puts the screen into a module's glass (`[data-mc3]`). The software starts the first time it shows. Why: index.ts
 * calls it each time it draws the rack.
 */
export function mountMc3(glass: HTMLElement): void {
  const element = screenCanvas();
  if (element.parentElement === glass) return;
  const focused = document.activeElement === element;
  glass.replaceChildren(element);
  if (focused) element.focus();
  seen?.disconnect();
  seen = new IntersectionObserver((es) => { if (es.some((entry) => entry.isIntersecting)) { start(element); fit(); } });
  seen.observe(glass);
  sized?.disconnect();
  sized = new ResizeObserver(() => fit());
  sized.observe(glass);
}

/**
 * The intercom show of a place (Placements.WBSps.ca, the `intercom` of each placement; tools/intercom-shows.mjs).
 * Why: the type of that data.
 */
export interface IntercomShow {
  /** The name of the show. Why: the screen shows it. */
  show: string;
  /** "1" … "32": [mnemonic, role]. 1-24 are the key panels, 25-32 the talent on IFB (Interruptible Foldback). */
  ports: Record<string, [string, string]>;
  /** The mnemonic of a panel → the mnemonics that its talk-listen keys reach, in key order. */
  keys: Record<string, string[]>;
}

/**
 * Gives the production of a place (production n is venue n, data/venues.json), or -1. Why: a picked place goes to its
 * production.
 */
export function productionOf(rack: string, key: string): number {
  return VENUES.findIndex((venue) => venue.rack === rack && venue.key === key);
}

/**
 * Shows the production of the picked place on the screen. Each place is a production of its own, so nothing is
 * written to the engine: the screen goes there at once while it runs (when a screen of the software is open, when it
 * goes back to the main menu), and the next time it starts. Gives what it did.
 *
 * Why: the user asked for it (user, 2026-12-12: "all the panels for all the events and the turrets always defined in
 * the space").
 */
export function showVenue(rack: string, key: string): string {
  const production = productionOf(rack, key);
  if (production < 0) return `${rack}.${key}: not a production`;
  try { localStorage.setItem('mc3.prod', String(production + 1)); } catch { /* private window */ }
  app?.goProduction(production);
  return `${VENUES[production]!.name} is production ${production + 1}${app ? ' (on the screen)' : ''}`;
}

/**
 * Gives the venue that MASTER CONTROL controls: the engine's facMeta `controls` when the software has the engine's
 * snapshot. Before that, the last value that this browser saw from the engine. Why: the picker shows it, and the
 * engine is the truth (another window, a .WBS import or the Tap can change it).
 */
export function masterControlVenue(): number {
  const mc = masterControl();
  const controlled = mc === null ? undefined : app?.engine.facilityMetadata[String(mc)]?.controls;
  if (typeof controlled === 'number') return controlled;
  try { return Math.max(0, Number(localStorage.getItem('mc3.mcr') ?? '0') || 0); } catch { return 0; }
}

/** The venue that the picker last showed from the engine. Why: followMcr changes the picker only on a change. */
let shownMasterControlVenue: number | null = null;

/**
 * Sets the VENUE picker(s) to the venue `venue` that the engine says MASTER CONTROL controls, and keeps it for the next
 * visit. Only the value of the <select> changes, not the rack. Why: a pick in another window, a .WBS import or the Tap
 * shows here at once.
 */
function showMasterControlVenue(venue: number): void {
  if (venue === shownMasterControlVenue) return;
  shownMasterControlVenue = venue;
  try { localStorage.setItem('mc3.mcr', String(venue)); } catch { /* private window */ }
  document.querySelectorAll<HTMLSelectElement>('[data-mc3-venue]').forEach((picker) => {
    if (picker.value !== String(venue)) picker.value = String(venue);
  });
}

/**
 * Reads MASTER CONTROL's `controls` from the engine of the running software. Why: the software's engine client calls
 * it on each snapshot and facmeta broadcast.
 */
function followMasterControl(): void {
  const masterControlPort = masterControl();
  const controlled = masterControlPort === null ? undefined : app?.engine.facilityMetadata[String(masterControlPort)]?.controls;
  if (typeof controlled === 'number') showMasterControlVenue(controlled);
}

/**
 * Gives the VENUE picker of the module: each venue, by its rack (a <select>; the rack draws it as a dot-matrix
 * screen). Why: MASTER CONTROL picks a venue.
 */
export function venuePickerHtml(): string {
  if (masterControl() === null) return '';
  const current = masterControlVenue();
  const racks: [string, string][] = [['sports', 'SPORTS'], ['places', 'PLACES'], ['venue', 'VENUES']];
  return `<select class="mc3-venue" data-mc3-venue aria-label="MASTER CONTROL controls" title="MASTER CONTROL: the venue its panel's keys reach">${
    racks.map(([rack, label]) => `<optgroup label="${label}">${VENUES.map((venue, index) => (venue.rack === rack
      ? `<option value="${index}"${index === current ? ' selected' : ''}>${escapeMarkup(venue.name)}</option>` : '')).join('')}</optgroup>`).join('')}</select>`;
}

/**
 * Sets the venue that MASTER CONTROL controls: the extended keys of its panel go to the panels and the talent of that
 * production, through the engine that the screen uses. Gives what it did, or the reason when it cannot.
 *
 * Why: the user asked for it (user, 2026-12-12: "the operator should be able to change venues for control").
 */
export async function setMasterControlVenue(venue: number): Promise<string> {
  const tap = await tapHasEngine();
  const socket: WebSocketLike = tap ? new TapSocket() : (openEngineSocket('ws://microcom/ws') as unknown as WebSocketLike);
  return new Promise<string>((done) => {
    let over = false;
    const quit = (why: string) => {
      if (over) return;
      over = true;
      clearTimeout(timeout);
      done(why);
      try { socket.close(); } catch { /* gone */ }
    };
    const timeout = setTimeout(() => quit('no answer from the MICROCOM engine'), 8000);
    socket.onerror = () => quit('the MICROCOM engine went away');
    socket.onmessage = (event) => {
      let message: { t?: string; message?: string; facility?: number; meta?: { controls?: number } } | null = null;
      try { message = JSON.parse(String(event.data)); } catch { return; }
      if (message?.t === 'error') { quit(`MASTER CONTROL: ${message.message}`); shownMasterControlVenue = null; showMasterControlVenue(masterControlVenue()); }
      else if (message?.t === 'facmeta' && message.facility === masterControl()) {
        // The engine's reply sets the picker (also when the software has not started here).
        if (typeof message.meta?.controls === 'number') showMasterControlVenue(message.meta.controls);
        quit(`MASTER CONTROL controls ${VENUES[message.meta?.controls ?? venue]?.name ?? venue + 1}`);
      }
    };
    socket.onopen = () => socket.send(JSON.stringify({ t: 'mcrvenue', facility: venue }));
  });
}
