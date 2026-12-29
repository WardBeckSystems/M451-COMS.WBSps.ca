/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The client of the COMS engine: the names of the matrix (the same as the Tap's SUB MODULE - COMS.WBSps.ca/rust), the state from
 * GET /api/coms, and the changes sent with POST.
 *
 * Why a separate file: the talk with the Tap is one job, apart from the drawing. index.ts, names.ts and
 * test-points.ts use it.
 *
 * The client polls four times a second while a view of it shows. A change from here shows at once and goes to the
 * Tap; the next poll gives the Tap's value.
 */

import { ShownTimer } from '../../src/modules/visible-loop';
import { tapBase } from '../../src/core/tap-base';

/** The address of the Tap. Why: the COMS engine runs in the Tap. */
const DAEMON = tapBase();

/** The numbers of the panels of each kind: eight (user, 2026-12-04: "make it 8 coms lines"). Why: the Tap's LINES. */
export const LINES = [1, 2, 3, 4, 5, 6, 7, 8] as const;
/**
 * The three kinds of panel: LINE n (the M494), `PNL n` (the M7880), `STN n` (the M7886).
 *
 * Why: each panel is its own endpoint, with its own row (its receive) and column (what it hears) (user, 2026-12-09:
 * "the intercom matrix should be much larger", "the announcer turrets and the panels and the intercoms are all
 * different panels", "8 announce turrets, then 8 panels then 8 module panels"). The Tap's SUB MODULE - COMS.WBSps.ca/rust KINDS.
 */
export const KINDS = ['LINE', 'PNL', 'STN'] as const;
/** One kind of panel. Why: the faces and the lists take a kind. */
export type Kind = typeof KINDS[number];
/** Gives the eight endpoint names of one kind (LINE1 … LINE8). Why: SOURCES and `DESTINATIONS` list each kind. */
const each = <KindName extends string>(kind: KindName) => LINES.map((number) => `${kind}${number}` as `${KindName}${typeof LINES[number]}`);
/** The sources of the matrix (the rows), in the Tap's order. Why: the matrix and the lists show them. */
export const SOURCES = ['TALK', 'PROGRAM', ...each('LINE'), ...each('PNL'), ...each('STN'), 'MXL67-1', 'MXL67-2', 'MXL67-3', 'MXL67-4', 'MXL67-5', 'MXL67-6', 'A1', 'A2', 'A3', 'A4', 'A5', 'A6', 'A7', 'A8'] as const;
/**
 * The numbers of the IFBs (user, 2026-12-08: "make 8 IFBs"), each with a RETURN ("Each `IFB` needs a return"). Why:
 * the Tap's IFBS.
 */
export const IFBS = [1, 2, 3, 4, 5, 6, 7, 8] as const;
/**
 * The destinations of the matrix (the columns): the talk buses, each panel, PARTY, the eight IFBs, the faders' `AUX`
 * 1-4 and ZONE 1-16.
 *
 * Why: the user asked for the IFBs and the `AUX` on the matrix (user, 2026-12-09: "none of those show up on the
 * matrix", "talk to the `AUX` busses from the matrix"). The Tap's SUB MODULE - COMS.WBSps.ca/rust `DESTINATIONS`.
 */
export const DESTINATIONS = ['TB1', 'TB2', 'TB3', 'TB4', ...each('LINE'), ...each('PNL'), ...each('STN'), 'PARTY',
  'IFB1', 'IFB2', 'IFB3', 'IFB4', 'IFB5', 'IFB6', 'IFB7', 'IFB8', 'AUX1', 'AUX2', 'AUX3', 'AUX4',
  // A key for each loudspeaker zone (user, 2026-12-10: "each outspeaker M495 needs a key on the intercom"): the
  // talkback of zone n.
  'ZONE1', 'ZONE2', 'ZONE3', 'ZONE4', 'ZONE5', 'ZONE6', 'ZONE7', 'ZONE8', 'ZONE9', 'ZONE10', 'ZONE11', 'ZONE12', 'ZONE13', 'ZONE14', 'ZONE15', 'ZONE16'] as const;
/** One source of the matrix. Why: typed crosspoints. */
export type Source = typeof SOURCES[number];
/** One destination of the matrix. Why: typed crosspoints. */
export type Destination = typeof DESTINATIONS[number];
/** One panel number. Why: the receiver slot names. */
type PanelNumber = typeof LINES[number];
/**
 * A receiver slot: the M451's microphones, the program, each panel's own receive (`line<n>`, `pnl<n>`, `stn<n>`), the IFB (Interruptible Foldback)
 * programs, the CUE inputs (`cue<n>`, `pnlcue<n>`) and the IFB returns (`ret<n>`). Why: the Tap's `RECEIVER_SLOTS`.
 */
export type ReceiverSlot = 'op' | 'prod' | 'program' | `line${PanelNumber}` | `pnl${PanelNumber}` | `stn${PanelNumber}` | `ifb${typeof IFBS[number]}` | `cue${PanelNumber}` | `pnlcue${PanelNumber}` | `ret${typeof IFBS[number]}`;
/** Each receiver slot, in the Tap's order. Why: the blank state has one entry for each. */
export const RECEIVER_SLOTS: ReceiverSlot[] = ['op', 'prod', 'program', ...LINES.map((number) => `line${number}` as ReceiverSlot), ...LINES.map((number) => `pnl${number}` as ReceiverSlot), ...LINES.map((number) => `stn${number}` as ReceiverSlot),
  ...IFBS.map((number) => `ifb${number}` as ReceiverSlot), ...LINES.map((number) => `cue${number}` as ReceiverSlot), ...LINES.map((number) => `pnlcue${number}` as ReceiverSlot), ...IFBS.map((number) => `ret${number}` as ReceiverSlot)];

/**
 * The types of GET /api/coms: `Xp`, Ifb, `Stn`, Receiver, HwInput, and the reply (Coms); and of the POST body: ComsPost,
 * `XpSet`, IfbSet, `StnSet`.
 *
 * Why: they come from the Rust structs of the Tap (rust/src/types.rs and body.rs → rust/schema/coms*.schema.json →
 * tools/gen-types.mjs of the XTM (Ward-Beck XTM console) → api-types.ts). A field renamed in Rust then fails the type check here (#22).
 */
export type { Xp, Ifb, Stn, Receiver, HwInput, ComsPost, XpSet, IfbSet, StnSet } from './api-types';
import type { Coms as ComsReply, ComsPost, Receiver, Xp } from './api-types';
/** The whole GET /api/coms reply, with a key for each receiver slot. Why: each face draws from it. */
export interface Coms extends Omit<ComsReply, 'rx'> { rx: Record<ReceiverSlot, Receiver> }

/**
 * Gives the state without a Tap: all off, the Tap's defaults. Why: the faces draw before the first reply and when
 * the Tap is not there.
 */
const blank = (): Coms => ({
  sources: [], dests: [], rx_slots: [...RECEIVER_SLOTS], hw_inputs: [], ifb_inputs: [], kinds: ['LINE', 'PNL', 'STN'], router: {}, ab: {},
  rx: Object.fromEntries(RECEIVER_SLOTS.map((slot) => [slot, { flow: '', label: '' }])) as Coms['rx'],
  op_talk: false, prod_talk: false, slate: false, threshold_db: -20, level_db: 0, gr_db: 0,
  xp: {}, ifb: IFBS.map((number) => { const bus = `TB${(number - 1) % 4 + 1}`; return { n: number, bus, order: [bus, ...['TB1', 'TB2', 'TB3', 'TB4', 'PARTY'].filter((otherBus) => otherBus !== bus)], open: [false, false, false, false, false], live: null, depth_db: -24, keyed: false, flow: `wbs-coms-ifb${number}`, dbfs: -120, ret: '', ret_dbfs: -120 }; }),
  stn: LINES.map((number) => ({ n: number, mic: true, talkback: false, flick: false, open: true, spk_db: 0, hs_l_db: 0, hs_r_db: 0, dim_db: -20, dimmed: false, flow: `wbs-coms-stn${number}`, dbfs: -120,
    rx: '', mic_flow: `wbs-coms-mic${number}`, chain: [], chain_live: false, program: false })),
  src_dbfs: {}, dst_dbfs: {}, flows: {}, error: '',
});

/** The client of /api/coms: it polls, keeps the state, and sends changes. Why: all COMS faces share one client. */
class ComsClient {
  /** The last state. Why: the faces read it. */
  state: Coms = blank();
  /** True while the Tap replies. Why: the faces say 'no TAP' when it does not. */
  online = false;
  /** Counts the Tap's replies. Why: a view draws its lamps and meters again only when this changes. */
  stamp = 0;
  /**
   * The listeners to a change of shape. Why: a view builds again only when something other than the meters changed.
   */
  private listeners = new Set<() => void>();
  /** The last state without the meters, as JSON (JavaScript Object Notation). Why: it tells a change of shape from a change of meters. */
  private shape = '';
  /** Polls four times a second while a view that watches shows. Why: lazy; no poll while none shows, and ten a second cost the Tap more than the lamps need (Ward-Beck-Audio-Tap#38). */
  private timer = new ShownTimer(250, () => void this.poll());
  /** True while a poll waits for its reply. Why: only one poll at a time. */
  private busy = false;

  /** Adds a listener to a change of shape. Why: the views build again on it. */
  onChange(listener: () => void): void { this.listeners.add(listener); }
  /** Calls each listener. Why: after a change of shape. */
  private emit(): void { this.listeners.forEach((listener) => listener()); }

  /** Polls while a view that watches shows (the COMS rack, the IFBs in the Monitoring rack). Why: lazy polls. */
  watch(element: Element): void { this.timer.watch(element); }

  /** Gives a crosspoint (off at 0 decibels when not set). Why: most crosspoints are not in the reply. */
  crosspoint(source: string, destination: string): Xp { return this.state.xp[`${source}>${destination}`] ?? { on: false, db: 0 }; }

  /**
   * Gets the state from the Tap. It tells the listeners when something other than the meters changed. Why: the faces
   * follow the Tap.
   */
  private async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const reply: Partial<Coms> = await (await fetch(`${DAEMON}/api/coms`, { cache: 'no-store' })).json();
      this.state = { ...blank(), ...reply };
      this.online = true;
      this.stamp++;
    } catch {
      if (this.online) { this.online = false; this.stamp++; this.shape = ''; this.emit(); }
      return;
    } finally {
      this.busy = false;
    }
    // Draw again when something other than the meters changed.
    const { src_dbfs: _sourceLevels, dst_dbfs: _destinationLevels, gr_db: _reduction, ...rest } = this.state;
    const shape = JSON.stringify({ ...rest, ifb: rest.ifb.map((ifb) => [ifb.order ?? ifb.bus, ifb.depth_db]), stn: rest.stn.map(({ dbfs: _level, flick: _flick, ...turret }) => turret) });
    if (shape !== this.shape) { this.shape = shape; this.emit(); }
  }

  /**
   * Sends a change (the body of POST /api/coms) and shows it at once. Gives null, or the reason when it cannot. Why:
   * the keys must answer at once. The body's type (ComsPost) comes from the Rust POST body (#22).
   */
  set(body: ComsPost): string | null {
    if (!this.online) return 'no TAP';
    if (body.xp) {
      const crosspointChange = body.xp;
      const name = `${crosspointChange.src}>${crosspointChange.dst}`;
      this.state.xp[name] = { ...this.crosspoint(crosspointChange.src, crosspointChange.dst), ...(crosspointChange.on !== undefined ? { on: crosspointChange.on } : {}), ...(crosspointChange.db !== undefined ? { db: crosspointChange.db } : {}) };
    }
    // Show an IFB's interrupt input on its screen at once.
    const ifbChange = body.ifb;
    if (ifbChange?.slot && ifbChange.input !== undefined) { const ifb = this.state.ifb[ifbChange.n - 1]; if (ifb) { ifb.order = [...(ifb.order ?? [])]; ifb.order[ifbChange.slot - 1] = ifbChange.input; this.shape = ''; this.emit(); } }
    // Show a turret's key or level on its face at once.
    const st = body.stn;
    if (st) { const turret = this.state.stn[st.n - 1]; if (turret) { Object.assign(turret, st); turret.open = turret.mic || turret.talkback; } }
    for (const name of ['op_talk', 'prod_talk', 'slate', 'threshold_db', 'level_db'] as const) if (name in body) (this.state as any)[name] = body[name];
    this.stamp++; // Show it at once.
    void fetch(`${DAEMON}/api/coms`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) })
      .then(async (response) => { if (response.ok) { this.state = { ...blank(), ...(await response.json()) }; this.stamp++; } })
      .catch(() => {})
      .finally(() => { this.shape = ''; void this.poll(); });
    return null;
  }

  /**
   * Sends the tapes of the turrets' flows to the Tap's transmitters: POST /api/aes67 `{tapes: {flow: {text, col}}}`.
   *
   * Why: the SDP (Session Description Protocol) of each stream carries its tape (a=x-wbs-tape), colour and all (user, 2026-12-12). `flow: ''` asks for
   * an answer without transmitters: it is not read, and all of them are about 330 kilobytes (XTM#42).
   */
  tapes(tapes: Record<string, { text: string; col: string }>): void {
    void fetch(`${DAEMON}/api/aes67`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ tapes: tapes, flow: '' }) }).catch(() => {});
  }
}

/** The one client of the COMS engine. Why: all COMS faces share it. */
export const coms = new ComsClient();
