/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The TALK row: four keys, each talks to its group of intercom destinations (XTM (Ward-Beck XTM console) issue 435).
 *
 * Why: the console operator needs a few talk keys that are always at hand, in each view. The row is one part that
 * mounts itself in any host element: the footer today, the meter bridge when it exists (XTM issue 454). The Audio Tap
 * keeps the groups and does the sound (rust/src/talk_groups.rs); the row asks GET /api/coms/talk-groups each second
 * while it shows and sends POST /api/coms/talk-groups on a press.
 *
 * - A key is lit while its group talks, in each window: it lights only from the Tap's answer.
 * - A tap latches the key; a second tap lets it go. A hold talks while it is held. This is the console's one rule
 *   for talk keys (`tapOrHold`, XTM src/core/tap-or-hold.ts, XTM issue 405): it also lets a held key go when the
 *   pointer is cancelled or the page is hidden or closed, and a key that was latched before stays in.
 * - The name over a key (it ends in ":", which means "can be changed") opens the sheet of the group: its name and
 *   its destinations (talk-group-sheet.ts). The key of an empty group opens the sheet too.
 * - No microphone picked for OPERATOR: the keys do nothing and the row says `NO MIC`.
 * - No Tap, or a Tap from before the talk groups (404): no row (the host is hidden).
 */
import { tapBase } from '../../src/core/tap-base';
import { tapOrHold, type HeldKey } from '../../src/core/tap-or-hold';
import './talk-row.css';

/** One talk group, as GET /api/coms/talk-groups gives it. */
export interface TalkGroupState { number: number; name: string; destinations: string[]; talk: boolean }
/** The GET /api/coms/talk-groups reply: the OPERATOR microphone and the four groups. */
export interface TalkGroupsState { microphone: string; patched: boolean; groups: TalkGroupState[] }

/** The time between two questions while the row shows, in milliseconds. */
const AGAIN_MILLISECONDS = 1000;

/** What a press on a talk key does. */
export type PressOutcome = 'sheet' | 'no-microphone' | 'talk' | 'let-go';

/**
 * Gives what a press on the key of `group` does: the sheet for an empty group, nothing without a microphone, talk
 * for a key that is out, and let go for a key that is in (latched).
 */
export function pressOutcome(group: TalkGroupState | undefined, patched: boolean): PressOutcome {
  if (!group || group.destinations.length === 0) return 'sheet';
  if (group.talk) return 'let-go';
  return patched ? 'talk' : 'no-microphone';
}

/** Asks the Tap. Gives the state, 'older' for a Tap without talk groups (404), or null for no answer. */
async function ask(address: string): Promise<TalkGroupsState | 'older' | null> {
  try {
    const response = await fetch(`${address}/api/coms/talk-groups`, { cache: 'no-store', signal: AbortSignal.timeout(3000) });
    if (response.status === 404) return 'older';
    return response.ok ? await response.json() as TalkGroupsState : null;
  } catch { return null; }
}

/**
 * Sends a change of one group and gives the Tap's new state. It throws with the reason in words: the Tap did not
 * answer in 3 seconds, or the Tap refused ("the TAP said TALK 3 has no destination").
 */
export async function postTalkGroup(address: string, body: Record<string, unknown>): Promise<TalkGroupsState> {
  const response = await fetch(`${address}/api/coms/talk-groups`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body), signal: AbortSignal.timeout(3000) })
    .catch(() => { throw new Error('TAP did not answer'); });
  const reply = await response.json().catch(() => null);
  if (!response.ok || !reply || reply.error) throw new Error(reply?.error ? `the TAP said ${reply.error}` : `the TAP answered ${response.status}`);
  return reply as TalkGroupsState;
}

/**
 * Draws the TALK row in `host` and keeps it up to date while it shows. Gives the function that takes it out again.
 *
 * `daemonUrl`: the address of the Tap (default: the Tap of the page).
 */
export function mountTalkRow(host: HTMLElement, daemonUrl: string = tapBase().replace(/\/$/, '')): () => void {
  host.classList.add('talk-row');
  host.setAttribute('role', 'group');
  host.setAttribute('aria-label', 'Talk groups');
  host.hidden = true; // until a Tap with talk groups answers
  /* The keys are made when a Tap with talk groups first answers, never at launch: an empty host costs the launch
     nothing (the launch budget of the console, tools/perf-launch.mjs). */
  const build = (): void => { host.innerHTML = [1, 2, 3, 4].map((number) => `<span class="talk-cell"><button type="button" class="talk-name" data-talk-name="${Number(number)}" aria-haspopup="dialog"></button>`
    + `<button type="button" class="wbs-key talk-key" data-talk-key="${Number(number)}" aria-pressed="false">TALK ${Number(number)}</button></span>`).join('')
    + '<span class="talk-says" role="alert"></span>'; };
  let state: TalkGroupsState | null = null;
  let alarm = '';
  let mounted = true;
  let timer = 0;

  const paint = (): void => {
    host.hidden = !state;
    if (!state) return;
    if (!host.firstElementChild) build();
    const says = host.querySelector<HTMLElement>('.talk-says')!;
    for (const group of state?.groups ?? []) {
      const name = host.querySelector<HTMLElement>(`[data-talk-name="${Number(group.number)}"]`);
      const key = host.querySelector<HTMLElement>(`[data-talk-key="${Number(group.number)}"]`);
      if (!name || !key) continue;
      const words = `${group.name}:`;
      if (name.textContent !== words) name.textContent = words;
      name.title = group.destinations.length ? `${group.name}: ${group.destinations.join(', ')}. Push to change the group` : `${group.name} has no destination. Push to set the group`;
      key.classList.toggle('active', group.talk);
      key.setAttribute('aria-pressed', String(group.talk));
      key.classList.toggle('talk-empty', group.destinations.length === 0);
      key.setAttribute('aria-label', `Talk to ${group.name}`);
      key.title = group.destinations.length === 0 ? `${group.name} has no destination: push to set the group`
        : !state?.patched ? 'NO MIC: pick the OPERATOR microphone on the M451'
          : `Talk to ${group.name} (${group.destinations.length}) with ${state.microphone}. A tap latches; a hold talks while held`;
    }
    const words = alarm || (state && !state.patched ? 'NO MIC' : '');
    if (says.textContent !== words) says.textContent = words;
  };

  const send = (number: number, talk: boolean): Promise<void> =>
    postTalkGroup(daemonUrl, { number, talk })
      .then((reply) => { state = reply; alarm = ''; })
      .catch((error: Error) => { alarm = `${talk ? 'NOT TALKING' : 'STILL TALKING'}: ${error.message}`; })
      .finally(paint);

  const openSheet = (number: number): void => {
    const group = state?.groups.find((candidate) => candidate.number === number);
    if (!group) return;
    void import('./talk-group-sheet').then(({ openTalkGroupSheet }) => openTalkGroupSheet(host, group, (name, destinations) =>
      postTalkGroup(daemonUrl, { number, name, destinations }).then((reply) => { state = reply; alarm = ''; paint(); })));
  };

  const groupAt = (target: Element): TalkGroupState | undefined => {
    const key = target.closest<HTMLElement>('[data-talk-key]');
    return key && host.contains(key) ? state?.groups.find((candidate) => candidate.number === Number(key.dataset.talkKey)) : undefined;
  };
  /** The talk key under the console's rule: a key that can talk now, or that is in. Else null, and `onClick` acts. */
  const heldKeyAt = (target: Element): HeldKey | null => {
    const group = groupAt(target);
    const outcome = pressOutcome(group, !!state?.patched);
    if (!mounted || !group || (outcome !== 'talk' && outcome !== 'let-go')) return null;
    return { name: `coms/group/${group.number}/talk`, manner: 'tap_or_hold', lit: group.talk, turn: (on) => send(group.number, on) };
  };
  const onClick = (clickEvent: MouseEvent): void => {
    const target = clickEvent.target as HTMLElement;
    const name = target.closest<HTMLElement>('[data-talk-name]');
    if (name) { openSheet(Number(name.dataset.talkName)); return; }
    // A key that cannot talk: the key of an empty group opens its sheet; with no microphone the row says so.
    const key = target.closest<HTMLElement>('[data-talk-key]');
    if (!key) return;
    if (pressOutcome(groupAt(key), !!state?.patched) === 'sheet') openSheet(Number(key.dataset.talkKey));
    else { alarm = 'NO MIC'; paint(); }
  };

  const poll = async (): Promise<void> => {
    if (document.hidden) return;
    const reply = await ask(daemonUrl);
    // No Tap and an older Tap: no row. A latched key is the Tap's own state; it is shown again when the Tap answers.
    state = reply === 'older' ? null : reply;
    paint();
  };

  tapOrHold(host, heldKeyAt);
  host.addEventListener('click', onClick);
  // The host is hidden until the Tap answers, so the poll cannot wait for it to show: it runs while the page shows.
  void poll();
  timer = window.setInterval(() => void poll(), AGAIN_MILLISECONDS);
  return () => {
    mounted = false; // the rule's listeners stay on the host; they find no key any more
    window.clearInterval(timer);
    host.removeEventListener('click', onClick);
    host.innerHTML = '';
    host.classList.remove('talk-row');
  };
}
