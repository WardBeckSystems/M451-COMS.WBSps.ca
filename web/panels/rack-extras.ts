/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the modules of the rack that are not an intercom panel: a jump to another tab, and MICROCOM III.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 */

import { escapeMarkup } from '../../../src/core/escape-markup';
import { venuePickerHtml } from '../mc3';

// the IFBs: into the Monitoring rack's bay as they are (their element is display: contents)
// the last panel of the lines jumps to the MATRIX on the next tab, and the MATRIX has one back (user, 2026-12-05:
// "the last panel on the intercom should be a jump to the matrix and the matrix needs a jump back to the panels")
/** Gives a module that is one key: it turns the rack to another tab. Why: from the M451 to the MATRIX. */
export const jumpModule = (to: number, model: string, does: string, key: string) => `<div class="ir-slot coms-slot coms-jump" data-rack-units="1">
      <section class="wbs-mod ir-mod coms-mod" aria-label="${escapeMarkup(`${model} ${does}`)}" title="${escapeMarkup(does)}">
        <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>${escapeMarkup(model)}</span></div>
        <div class="wbs-mod-does">${escapeMarkup(does)}</div>
        <div class="wbs-mod-grp ir-panel-grp"><button type="button" class="wbs-key coms-jump-key" data-coms-jump="${to}" title="${escapeMarkup(does)}">${key}</button></div>
      </section></div>`;
// MICROCOM III: the assignment software's screen, four modules wide (an 80 × 25 screen is 1.6 : 1)
// (a fifth module where its row has one free: the screen as big as the 3U height allows, rack-ratio.ts)
/** Gives the MICROCOM III module. Why: the matrix's assignment software. */
export const microcomModule = (): string => `<div class="ir-slot coms-slot coms-mc3" data-rack-units="4" data-rack-grow="5">
      <section class="wbs-mod ir-mod coms-mod" data-coms="MC3" aria-label="MICROCOM III Assignment Software" title="MicroCOM III: the intercom matrix's assignment software (click the screen to type; Alt+1 … Alt+0 = F1 … F10)">
        <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>M7003</span></div>
        <div class="wbs-mod-does">MICROCOM III</div>
        <div class="wbs-mod-grp mc3-mcr" data-title="MASTER CONTROL">${venuePickerHtml()}</div>
        <div class="wbs-mod-grp ir-panel-grp mc3-face"><div class="mc3-crt"><div class="mc3-glass" data-mc3></div></div></div>
      </section></div>`;
