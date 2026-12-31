/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: the microphone chain of each turret and the tapes fed down it.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 */

import { tapeStore, type TapeStore, maskingTape } from '../../../src/modules/masking-tape';
import { tapes } from './panel-parts';
import { LINES, coms } from '../coms';
import { names } from '../names';
import type { InsertFace } from '../../../src/modules/insert-rack';
import { inRowHeight, M467, M462B, M466, makeCompressorMeterFace } from '../../../src/modules/insert-faces';

/** The meters' tapes (Compressor.WBSps.ca M466M: xtm.meters). Why: an M466M keeps the tape it already has. */
const meterTapes = tapeStore('xtm.meters');
/**
 * The tapes down a turret's rack, in the order of the signal: the turret, its M755 TALLY, the M462B equaliser, the M466M
 * meter (the M467 and M466 have no room for one). Why: fed().
 */
const turretTapes = (turretNumber: number): [TapeStore, string][] => [
  [tapes, `STN${turretNumber}.tape.0`], [tapes, `M755.${turretNumber}.0`], [tapes, `M462B.${40 + turretNumber}.tape`], [meterTapes, `M466M.${40 + turretNumber}`],
];
/**
 * Gives what the tape at place `at` of turret n's rack says when nothing is written on it: the nearest written tape
 * above it in the signal (else the turret's name), with ~ before it.
 *
 * Why: the user asked for it (user, 2026-12-12: "the signal should flow from the announcer turret.... and trickle
 * downward", "preceded with ~", "~Turret feeds this and this ~ then inherits it"). A name written on the turret
 * shows on every module of its rack; a module with its own writing feeds the ones below it.
 */
/**
 * Gives the colour that the tape at place `at` of turret n's rack inherits: the colour of the nearest coloured tape
 * above it in the signal (undefined: plain masking tape).
 *
 * Why: the label is a coloured label that travels (user, 2026-12-12: "clearly making it a colours label that
 * transfers").
 */
export const fedColour = (turretNumber: number, at: number): string | undefined => {
  let colour: string | undefined;
  for (const [store, id] of turretTapes(turretNumber).slice(0, at)) if (store.colours[id]) colour = store.colours[id];
  return colour;
};
/**
 * Gives the tape of each turret for the Tap's transmitters: its voice (wbs-coms-mic<n>) and what it hears
 * (`wbs-coms-stn<n>`) carry the turret's tape (text and colour) in their SDP (Session Description Protocol) (`a=x-wbs-tape`).
 *
 * Why: the label travels with the stream (user, 2026-12-12: "the masking tape of the SDP should also travel").
 */
export const turretSdpTapes = (): Record<string, Record<'text' | 'col', string>> => Object.fromEntries(LINES.flatMap((turretNumber) => {
  const turret = coms.state.stn[turretNumber - 1];
  const text = fed(turretNumber, 1).slice(1), colour = fedColour(turretNumber, 1) ?? '';
  return [turret?.mic_flow ?? `wbs-coms-mic${turretNumber}`, turret?.flow ?? `wbs-coms-stn${turretNumber}`].map((flow) => [flow, { text, col: colour }]);
}));
export const fed = (turretNumber: number, at: number): string => {
  let text = names[`STN${turretNumber}`] || `TURRET ${turretNumber}`;
  for (const [store, id] of turretTapes(turretNumber).slice(0, at)) if (store.text[id]) text = store.text[id]!;
  return `~${text.replace(/^~+/, '')}`;
};
/**
 * Gives an insert face with the masking tape of turret n's rack in the gap above its IN row (as on the console's
 * equalisers). Why: the equaliser of the chain shows who it is for.
 */
const turretTaped = (face: InsertFace, turretNumber: number, at: number): InsertFace => {
  const facePanel = face.panel!, [store, id] = turretTapes(turretNumber)[at]!;
  return {
    ...face, tapes: store, tapeMaximum: 16,
    panel: { ...facePanel, items: [...facePanel.items, { kind: 'html', key: 'tape', at: [facePanel.width / 2, inRowHeight(facePanel) + 9], width: facePanel.width - 8 }] },
    html: (values) => ({ ...(face.html?.(values) ?? {}), tape: maskingTape(store, id, fed(turretNumber, at), { className: 'ir-tape', colour: fedColour(turretNumber, at) }) }),
  };
};
/**
 * Gives the microphone chain of turret n (the Tap's COMS chain_module): gate, equaliser, compressor and its meter; ids M467.<40+n>
 * … Why: each turret's InsertRack.
 */
export const chainFaces = (turretNumber: number): InsertFace[] => [
  { ...M467, id: `M467.${40 + turretNumber}` }, turretTaped({ ...M462B, id: `M462B.${40 + turretNumber}` }, turretNumber, 2), { ...M466, id: `M466.${40 + turretNumber}` },
  makeCompressorMeterFace(`M466.${40 + turretNumber}`, { store: meterTapes, id: `M466M.${40 + turretNumber}`, fallback: () => fed(turretNumber, 3), colour: () => fedColour(turretNumber, 3) }),
];
/** Tells if an event is on a turret's chain. Why: its own rack (InsertRack) handles it, not the INTERCOM. */
export const onChain = (eventOrElement: Event | Element): boolean => !!((eventOrElement instanceof Element ? eventOrElement : eventOrElement.target) as Element | null)?.closest?.('.coms-chain');
