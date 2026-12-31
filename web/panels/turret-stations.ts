/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: each turret in its slot with its TALLY.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 */

import { LINES, type ReceiverSlot, type Coms } from '../coms';
import { onPanel, intercomKeys, MODULE_WIDTH, setFaceWidth } from './panel-parts';
import { TURRET_WIDTH, TURRET_PANEL, turretExtra } from './turret-panel';
import { PANEL } from '../../../src/app/lower-unit-switcher';
import { escapeMarkup } from '../../../src/core/escape-markup';
import { panelHtml } from '../../../src/modules/insert-rack';
import { TALLY_PANEL, tallyExtra } from './tally-panel';
import type { Frame } from '../view/frame';

/** Gives each announcer turret and the TALLY beside it. Why: the turrets have a tab of their own. */
export function turretStations(frame: Frame, state: Coms): string[] {
  return LINES.map((turretNumber) => {
    const turret = state.stn[turretNumber - 1]!;
    setFaceWidth(TURRET_WIDTH);
    const out = frame.slot(PANEL ? '' : frame.pick(`stn${turretNumber}` as ReceiverSlot, `ANNOUNCER ${turretNumber} MIC`) + `<div class="ir-tx" title="hears ${escapeMarkup(turret.flow)}">${escapeMarkup(turret.flow)}</div>`,
      `M7886.${turretNumber}`, 'M7886', `Announcer ${turretNumber}`,
      onPanel(intercomKeys(panelHtml({ id: `M7886.${turretNumber}` }, TURRET_PANEL, {
        mic_on: turret.mic, mic_off: !turret.mic, talkback: turret.talkback, spk_db: turret.spk_db, hs_l_db: turret.hs_l_db, hs_r_db: turret.hs_r_db, dim_db: turret.dim_db ?? -20,
      })), turretExtra(turretNumber, state.rx[`stn${turretNumber}` as ReceiverSlot])), 4);
    setFaceWidth(MODULE_WIDTH);
    // the TALLY beside it (M755): its big lamp and FLICK
    const tally = PANEL ? '' : frame.slot('', `M755.${turretNumber}`, 'M755', `Tally ${turretNumber}`, onPanel(intercomKeys(panelHtml({ id: `M755.${turretNumber}` }, TALLY_PANEL, { flick: false })), tallyExtra(turretNumber)));
    // the stations start a tab of their own, each a rack of its own: the turret, its TALLY, then its microphone's chain
    return (out.replace('data-rack-units="4"', `data-rack-units="4" data-rack-break="${turretNumber === 1 ? 'page' : 'rack'}"`)
      .replace('class="wbs-mod ir-mod coms-mod"', 'class="wbs-mod ir-mod coms-mod coms-stn"') + tally);
  });
}
