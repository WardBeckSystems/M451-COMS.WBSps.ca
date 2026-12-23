/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The M5040R of the INTERCOM: one ANC (Ancillary data) receiver that shows every message of the intercom, the newest at the foot: who,
 * when, and the words.
 *
 * Why: the user asked for it (user, 2026-12-16: "with the new space … an ANC receiver for all the communications
 * happening in the intercoms"). Each turret and panel has a receiver of its own (anc-screen.ts); this one has them all.
 *
 * It subscribes to each turret and each panel (GET /api/anc/panels?panel=all): the Tap keeps one log of all sixteen
 * receivers, also while the chat room is off and after a panel gets another stream (user, 2026-12-16: "each panel to be
 * subscribed to by the M5040R … so it can always be connected"). With no message, it shows how many are connected.
 * Used by index.ts: `ancLogHtml` draws the window on the face, `ancLog.paint` writes it.
 */
import { ShownTimer, isShown } from '../../src/modules/visible-loop';
import { tapBase } from '../../src/core/tap-base';
import { dotNameSvg } from '../../src/views/xtm/lib/dot-name';

/** One line of the room. */
interface Line { at: number; name: string; text: string; seq: number; sender: string }
/** The characters of a row, and the rows that the window holds. Why: as large as a module of one unit lets them be. */
const COLUMNS = 14, ROWS = 22;

/** Cuts a text into rows of COLUMNS characters, between words (a longer word is cut). */
export function rowsOf(text: string, columns = COLUMNS): string[] {
  const out: string[] = [];
  let row = '';
  for (let word of text.split(/\s+/).filter(Boolean)) {
    if (row && row.length + 1 + word.length > columns) { out.push(row); row = ''; }
    while (word.length > columns) { out.push(word.slice(0, columns)); word = word.slice(columns); }
    row = row ? `${row} ${word}` : word;
  }
  if (row) out.push(row);
  return out;
}

/** Gives the window of the log on a face. It starts dark; paint() writes it. */
export const ancLogHtml = (style: string): string => `<div class="coms-screen coms-anclog" data-coms-anclog role="log" aria-label="Every message of the intercom" style="${style}"></div>`;

/** The client of the room's transcript. Why: both INTERCOM buckets share one poll. */
class AncLog {
  private lines: Line[] = [];
  private state = 'NO TAP';
  /** The receivers that are not connected, one a row. Why: the title of the window says which. */
  private lost = '';
  private busy = false;
  private roots = new Set<HTMLElement>();
  private timer = new ShownTimer(1000, () => void this.poll());

  /** Polls each second while `seen` shows, and writes the windows under `root`. Why: the view calls it once. */
  watch(seen: Element, root: HTMLElement): void { this.roots.add(root); this.timer.watch(seen); }

  /** Gets the transcript. */
  private async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const response = await fetch(`${tapBase()}/api/anc/panels?panel=all`, { cache: 'no-store' });
      const reply = response.ok ? (await response.json()) as { lines?: Line[]; connected?: number; of?: number; subscriptions?: { id: string; connected: boolean; error: string }[] } : null;
      this.lines = reply?.lines ?? [];
      this.state = reply ? `${reply.connected ?? 0}/${reply.of ?? 0} PANELS CONNECTED` : 'UPDATE THE TAP';
      this.lost = (reply?.subscriptions ?? []).filter((subscription) => !subscription.connected).map((subscription) => `${subscription.id.replace('stn', 'TURRET ').replace('pnl', 'PANEL ')}: ${subscription.error || 'no stream'}`).join('\n');
    } catch { this.lines = []; this.state = 'NO TAP'; this.lost = ''; } finally { this.busy = false; }
    this.roots.forEach((root) => { if (isShown(root)) this.paint(root); });
  }

  /** Writes each window under `root` whose messages changed. Why: after a poll, and after a face is drawn. */
  paint(root: HTMLElement): void {
    const wins = root.querySelectorAll<HTMLElement>('[data-coms-anclog]');
    if (!wins.length) return;
    const last = this.lines[this.lines.length - 1];
    const key = `${this.state}|${this.lost}|${last ? `${last.sender}|${last.seq}` : ''}`;
    wins.forEach((logWindow) => {
      if (logWindow.dataset.shown === key && logWindow.firstElementChild) return;
      logWindow.dataset.shown = key;
      // newest at the foot: take whole messages from the end until the window is full
      const rows: { text: string; ink: 'yellow' | 'red' }[] = [];
      for (let index = this.lines.length - 1; index >= 0 && rows.length < ROWS; index--) {
        const line = this.lines[index]!, date = new Date(line.at * 1000), clock = [date.getHours(), date.getMinutes()].map((part) => String(part).padStart(2, '0')).join(':');
        rows.unshift({ text: `${(line.name || '?').slice(0, COLUMNS - 6)} ${clock}`, ink: 'yellow' }, ...rowsOf(line.text).map((text) => ({ text, ink: 'red' as const })));
      }
      if (!rows.length) rows.push(...rowsOf(this.state).map((text) => ({ text, ink: 'red' as const })));
      const shown = rows.slice(-ROWS);
      while (shown.length < ROWS) shown.unshift({ text: '', ink: 'red' });
      logWindow.innerHTML = shown.map((row) => `<span>${dotNameSvg(row.text, COLUMNS, row.ink)}</span>`).join('');
      logWindow.title = [this.state, this.lost, ...this.lines.slice(-8).map((line) => `${line.name}: ${line.text}`)].filter(Boolean).join('\n');
    });
  }
}
/** The one client of the transcript. */
export const ancLog = new AncLog();
