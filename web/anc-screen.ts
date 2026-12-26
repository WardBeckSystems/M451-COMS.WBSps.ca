/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The ANC (Ancillary data) receiver of a panel: a long red dot-matrix screen that shows the last chat line (or the metadata, or the
 * caption) of an ST 2110-40 stream, and the overlay that a touch on it opens: the history, the group, and a reply.
 *
 * Why: the user asked for it (user, 2026-12-16): on the M7886 announcer turret "a read only display of a chat", a "big
 * long dot matrix" below HEADSET; on the M7880 "below the masking tape … the ANC receiver for this panel as well", "as
 * wide as the module"; "if the user touches the message a history should take over the panel as an overlay they can
 * escape from", "as well as a place to reply to the production senders and the group they are in".
 *
 * Why a separate file: the receivers are the Tap's ANC module (/api/anc/panels), not /api/coms, and the overlay is one
 * job. Used by index.ts: `ancScreen` draws the window on a face, `ancPanels.paint` writes the message, `openAnc`
 * opens the overlay.
 */
import { ShownTimer, isShown } from '../../src/modules/visible-loop';
import { tapBase } from '../../src/core/tap-base';
import { dotNameSvg } from '../../src/views/xtm/lib/dot-name';
import { escapeMarkup } from '../../src/core/escape-markup';

/** One receiver as GET /api/anc/panels gives it. */
interface Short { addr: string; src: string; src_name: string; group: string; port: number; kind: string; from: string; text: string; error: string; live: boolean }
/** One chat line of the history. */
interface Line { at: number; tc: string; sender: string; name: string; text: string; seq: number }
/** One receiver with its history (GET /api/anc/panels?panel=<id>). */
interface Long extends Short { id: string; sender: string; lines: Line[]; people: { sender: string; name: string }[]; sources: { key: string; name: string }[] }

/** Gives the words of a message: who said it, then the line. Why: the screen and its title. */
const words = (receiver?: Short): string => (!receiver || !receiver.text ? '' : receiver.from ? `${receiver.from}: ${receiver.text}` : receiver.text);

/**
 * Gives the window on a face for receiver `id` (stn1 … 8, pnl1 … 8), `columns` characters wide. It starts dark; paint()
 * writes it. Why: a message must not draw the face again.
 */
export const ancScreen = (id: string, style: string, columns: number): string =>
  `<div class="coms-screen coms-anc" data-coms-anc="${id}" data-coms-anc-cols="${columns}" role="button" tabindex="0" style="${style}" aria-label="Messages: touch for the history and a reply"></div>`;

/** The client of the receivers. Why: all faces share one poll. */
class AncPanels {
  private all: Record<string, Short> = {};
  /** Polls four times a second while a screen shows. Why: a message shows soon, and the stream sends it only on a change. */
  private timer = new ShownTimer(250, () => void this.poll());
  private busy = false;
  private roots = new Set<HTMLElement>();

  /** Polls while `seen` shows, and paints the screens under `root`. Why: the view calls it once. */
  watch(seen: Element, root: HTMLElement): void { this.roots.add(root); this.timer.watch(seen); }

  /** Gets each receiver. An older Tap without them leaves the screens dark. */
  private async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const response = await fetch(`${tapBase()}/api/anc/panels`, { cache: 'no-store' });
      this.all = response.ok ? ((await response.json()) as { panels?: Record<string, Short> }).panels ?? {} : {};
    } catch { this.all = {}; } finally { this.busy = false; }
    this.roots.forEach((root) => { if (isShown(root)) this.paint(root); });
  }

  /** Writes the message of each screen under `root` that changed. Why: after a poll, and after the face is drawn. */
  paint(root: HTMLElement): void {
    root.querySelectorAll<HTMLElement>('[data-coms-anc]').forEach((element) => {
      const receiver = this.all[element.dataset.comsAnc!], message = words(receiver);
      const key = `${message}|${receiver?.src_name || receiver?.addr || ''}|${receiver?.error ?? ''}`;
      if (element.dataset.shown === key && element.firstElementChild) return;
      element.dataset.shown = key;
      element.innerHTML = dotNameSvg(message, +element.dataset.comsAncCols!, 'red');
      element.title = `${message || 'No message'} (from ${receiver?.src_name || receiver?.addr || 'no ANC stream'}${receiver?.error ? `, ${receiver.error}` : ''}; touch: history and reply)`;
    });
  }
}
/** The one client of the receivers. */
export const ancPanels = new AncPanels();

/** Closes the open overlay, or null. Why: one at a time. */
let shut: (() => void) | null = null;

/**
 * Opens the overlay over the module of `screen`: the group (its stream and who is in it), the history, and the reply.
 * `name` is the panel's name: its replies carry it. `Esc`, BACK or a touch outside closes it.
 *
 * Why: it is an element of the page, not of the module, because a rack draws its modules again (rack-patch.ts) and the
 * words that are being typed must stay.
 */
export function openAnc(screen: HTMLElement, name: string): void {
  shut?.();
  const id = screen.dataset.comsAnc!, moduleElement = screen.closest<HTMLElement>('.wbs-mod');
  if (!moduleElement) return;
  const url = `${tapBase()}/api/anc/panels?panel=${id}`;
  const overlay = document.createElement('div');
  overlay.className = 'coms-anc-over';
  overlay.setAttribute('role', 'dialog');
  overlay.setAttribute('aria-label', `${name}: messages`);
  overlay.innerHTML = `<header><strong>${escapeMarkup(name)}</strong><label>GROUP <select class="coms-anc-src" aria-label="The ANC stream that this panel receives"></select></label><button type="button" class="wbs-key" data-anc-back>BACK</button></header>
    <div class="coms-anc-people" role="group" aria-label="Reply to"></div>
    <ol class="coms-anc-log" aria-live="polite"></ol>
    <form><input type="text" maxlength="200" autocomplete="off" placeholder="REPLY" aria-label="Reply"><button type="submit" class="wbs-key">SEND</button></form>
    <p class="coms-anc-err" role="alert"></p>`;
  document.body.append(overlay);
  const $ = <ElementType extends HTMLElement>(selector: string) => overlay.querySelector<ElementType>(selector)!;
  const log = $('.coms-anc-log'), who = $('.coms-anc-people'), sourceList = $<HTMLSelectElement>('.coms-anc-src'), input = $<HTMLInputElement>('input'), errorLine = $('.coms-anc-err');
  /** The person that the reply names ("" = the whole group). */
  let to = '';
  let drawn = '', faces = '', list = '', dead = false;

  // Over the module, where it is now.
  const place = () => {
    const now = document.contains(moduleElement) ? moduleElement : document.querySelector<HTMLElement>(`[data-coms-anc="${id}"]`)?.closest<HTMLElement>('.wbs-mod');
    const bounds = now?.getBoundingClientRect();
    if (!bounds?.width) { close(); return; }
    Object.assign(overlay.style, { left: `${bounds.left}px`, top: `${bounds.top}px`, width: `${bounds.width}px`, height: `${bounds.height}px` });
  };
  const draw = (reply: Long) => {
    const people = reply.people.filter((person) => person.sender !== reply.sender);
    if (to && !people.some((person) => person.name === to)) to = '';
    const peopleKey = JSON.stringify([people, to]);
    if (peopleKey !== faces) {
      faces = peopleKey;
      const key = (value: string, label: string) => `<button type="button" class="wbs-key${value === to ? ' active' : ''}" aria-pressed="${value === to}" data-anc-to="${escapeMarkup(value)}">${escapeMarkup(label)}</button>`;
      who.innerHTML = key('', 'THE GROUP') + people.map((person) => key(person.name, person.name)).join('');
    }
    const sourcesKey = JSON.stringify([reply.sources, reply.addr, reply.src]);
    if (sourcesKey !== list && document.activeElement !== sourceList) {
      list = sourcesKey;
      const options: [string, string][] = [['', 'NONE'], ['@own', 'THIS TAP'], ...reply.sources.map((entry): [string, string] => [entry.key, entry.name])];
      const current = reply.src || reply.addr;
      if (!options.some(([value]) => value === current)) options.push([current, reply.src_name || current]);
      sourceList.innerHTML = options.map(([value, label]) => `<option value="${escapeMarkup(value)}"${value === current ? ' selected' : ''}>${escapeMarkup(label)}</option>`).join('');
    }
    const historyKey = JSON.stringify(reply.lines.length ? reply.lines : [reply.kind, reply.text]);
    if (historyKey !== drawn) {
      const end = log.scrollTop + log.clientHeight >= log.scrollHeight - 30 || !drawn;
      drawn = historyKey;
      log.innerHTML = reply.lines.map((line) => `<li${line.sender === reply.sender ? ' class="mine"' : ''}><time>${new Date(line.at * 1000).toLocaleTimeString([], { hour12: false })}</time><b>${escapeMarkup(line.name || '?')}</b><span>${escapeMarkup(line.text)}</span></li>`).join('')
        || `<li><span>${reply.text ? escapeMarkup(reply.text) : 'No messages yet.'}</span></li>`;
      if (end) log.scrollTop = log.scrollHeight;
    }
    errorLine.textContent = reply.error;
  };
  const load = async () => {
    try {
      const response = await fetch(url, { cache: 'no-store' });
      if (dead) return;
      if (response.ok) draw(await response.json() as Long); else errorLine.textContent = 'This Tap has no ANC receivers for the panels: update it.';
    } catch { if (!dead) errorLine.textContent = 'NO TAP'; }
  };
  /** Sends a change of this receiver. Gives true when the Tap took it; else it shows the reason. */
  const post = async (body: Record<string, string>): Promise<boolean> => {
    try {
      const response = await fetch(`${tapBase()}/api/anc`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ panels: { [id]: body } }) });
      const answer = await response.json().catch(() => ({})) as { error?: string; refused?: string };
      if (response.ok && !answer.error && !answer.refused) { void load(); return true; }
      errorLine.textContent = answer.error || answer.refused || `the Tap answered ${response.status}`;
    } catch { errorLine.textContent = 'NO TAP: not sent'; }
    return false;
  };
  const key = (keyEvent: KeyboardEvent) => { if (keyEvent.key === 'Escape') { keyEvent.preventDefault(); keyEvent.stopPropagation(); close(); } };
  const out = (pointerEvent: PointerEvent) => { if (!overlay.contains(pointerEvent.target as Node)) close(); };
  const timer = window.setInterval(() => { place(); void load(); }, 500);
  function close(): void {
    if (dead) return;
    dead = true;
    clearInterval(timer);
    overlay.remove();
    removeEventListener('keydown', key, true); removeEventListener('pointerdown', out, true); removeEventListener('resize', place);
    shut = null;
  }
  shut = close;
  addEventListener('keydown', key, true); addEventListener('pointerdown', out, true); addEventListener('resize', place);
  overlay.addEventListener('click', (clickEvent) => {
    const target = clickEvent.target as HTMLElement;
    if (target.closest('[data-anc-back]')) { close(); return; }
    const chosen = target.closest<HTMLElement>('[data-anc-to]');
    if (chosen) { to = chosen.dataset.ancTo!; who.querySelectorAll<HTMLElement>('[data-anc-to]').forEach((button) => { const on = button === chosen; button.classList.toggle('active', on); button.setAttribute('aria-pressed', String(on)); }); input.focus(); }
  });
  sourceList.addEventListener('change', () => { list = ''; void post(sourceList.value === '@own' || !sourceList.value ? { addr: sourceList.value } : { src: sourceList.value }); sourceList.blur(); });
  $<HTMLFormElement>('form').addEventListener('submit', (clickEvent) => {
    clickEvent.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    // All in the group read an ANC line; a name at its start says who it is for.
    void post({ line: to ? `@${to} ${text}` : text, name }).then((ok) => { if (ok) input.value = ''; });
  });
  place();
  void load();
  input.focus({ preventScroll: true });
}
