/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: what each knob reads and sends.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 */

import type { PanelKnob } from '../../../src/modules/insert-rack';
import { coms } from '../coms';
import { THRESHOLD, LEVEL } from '../panels/talkback-panel';
import { lineKnob } from '../panels/panel-parts';
import { TURRET_DIM } from '../panels/turret-panel';
import { DEPTH } from '../panels/ifb-panel';

/**
 * Gives a knob, its value and what a turn sends, by module and key. Why: drag, wheel and turn work on each knob the
 * same way.
 */
export function knobOf(moduleId: string, key: string): { panelKnob: PanelKnob; get: () => number; set: (value: number) => void } | null {
  const state = coms.state;
  if (moduleId === 'M451' && key === 'threshold_db') return { panelKnob: THRESHOLD, get: () => state.threshold_db, set: (value) => coms.set({ threshold_db: value }) };
  if (moduleId === 'M451' && key === 'level_db') return { panelKnob: LEVEL, get: () => state.level_db, set: (value) => coms.set({ level_db: value }) };
  const line = /^(M494|M7880|M7888)\.(\d)$/.exec(moduleId);
  if (line) {
    const destination = `${line[1] === 'M7880' ? 'PNL' : 'LINE'}${line[2]}`, source = key === 'talk_db' ? 'TALK' : 'PROGRAM';
    return { panelKnob: lineKnob(key, key === 'talk_db' ? 'TALK LEVEL' : 'CUE LEVEL', 0), get: () => coms.crosspoint(source, destination).db, set: (value) => coms.set({ xp: { src: source, dst: destination, db: value } }) };
  }
  const turretMatch = /^M7886\.(\d)$/.exec(moduleId);
  if (turretMatch && key === 'dim_db') {
    const turretNumber = +turretMatch[1]!;
    return { panelKnob: TURRET_DIM, get: () => state.stn[turretNumber - 1]?.dim_db ?? -20, set: (value) => coms.set({ stn: { n: turretNumber, dim_db: value } }) };
  }
  if (turretMatch && (key === 'spk_db' || key === 'hs_l_db' || key === 'hs_r_db')) {
    const turretNumber = +turretMatch[1]!, label = key === 'spk_db' ? 'SPEAKER LEVEL' : key === 'hs_l_db' ? 'HEADSET L' : 'HEADSET R';
    return { panelKnob: lineKnob(key, label, 0), get: () => state.stn[turretNumber - 1]?.[key] ?? 0, set: (value) => coms.set({ stn: { n: turretNumber, [key]: value } }) };
  }
  const ifbMatch = /^IFB(\d)$/.exec(moduleId);
  if (ifbMatch && key === 'depth_db') { const ifbNumber = +ifbMatch[1]; return { panelKnob: DEPTH, get: () => state.ifb[ifbNumber - 1]?.depth_db ?? -24, set: (value) => coms.set({ ifb: { n: ifbNumber, depth_db: value } }) }; }
  return null;
}
