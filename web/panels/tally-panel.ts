/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the M755 TALLY beside each turret.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 */

import type { Panel } from '../../../src/modules/insert-rack';
import { MODULE_WIDTH, numbers, box } from './panel-parts';
import { fed, fedColour } from './turret-chain';
import { escapeMarkup } from '../../../src/core/escape-markup';

/**
 * The M755 TALLY beside turret n: one big lamp (green: microphone off; RED: microphone on, on air; yellow: TALKBACK held) and
 * FLICK. Why: the user asked for a tally beside each turret.
 */
export const TALLY_PANEL: Panel = {
  width: MODULE_WIDTH, top: 128, bottom: 4,
  items: [
    { kind: 'push', key: 'flick', label: 'FLICK: blink the tally light (while held)', at: [MODULE_WIDTH / 2, 40], diameter: 15, colour: 'black' },
    { kind: 'text', at: [MODULE_WIDTH / 2, 28.5], text: 'FLICK', size: 3.4 },
  ],
};
/**
 * Gives the big lamp of the tally: microphone on lights it red (user, 2026-12-12: "`MIC` on is RED... `mic` off is green"),
 * TALKBACK yellow over it; unlit it shows green. Why: onPanel adds it.
 */
export const tallyExtra = (turretNumber: number) =>
  // its masking tape, fed by the turret (~ = inherited; user, 2026-12-12: "~Turret feeds this")
  numbers(3.2, 24, 37.4, 9.5, [fed(turretNumber, 1)], `M755.${turretNumber}`, fedColour(turretNumber, 1))
  + `<div class="coms-tally" data-ir-lamp="mic" style="${box(4.3, 118, 36.3, 54)}" title="${escapeMarkup(`TALLY: announcer ${turretNumber}'s mic (red on or on program over NDI, yellow talkback, green off)`)}"><i class="coms-tally-tb" data-ir-lamp="tb"></i></div>`;
/** The shortest flick without a Tap, in milliseconds: three blinks. Why: a short press still shows. With a Tap, the Tap keeps it. */
const FLICK_SHORTEST_MILLISECONDS = 900;
/**
 * Blinks the tally here while the FLICK key is held, three blinks at least. Why: FLICK without a Tap. With one, the
 * key goes to the Tap and paint() blinks the lamp on each console and in each window (user, 2026-12-16: "the flick is
 * local only").
 */
export function flick(lamp: HTMLElement | null, held?: Promise<void>): void {
  if (!lamp) return;
  lamp.classList.add('coms-flick');
  const startTime = performance.now();
  void (held ?? Promise.resolve()).then(() => setTimeout(() => lamp.classList.remove('coms-flick'), Math.max(0, FLICK_SHORTEST_MILLISECONDS - (performance.now() - startTime))));
}
