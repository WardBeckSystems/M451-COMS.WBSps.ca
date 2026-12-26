/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * COMS rack: what a part of the rack asks of the view: a module in its slot and a receiver pick.
 *
 * Why: one job in each file (web/index.ts says what the rack is).
 */

import type { ReceiverSlot } from '../coms';

/** A module in its slot and a receiver pick, as the view gives them. Why: each panel file draws its own modules with them. */
export interface Frame {
  slot(hat: string, moduleId: string, model: string, does: string, face: string, units?: number, label?: string): string;
  pick(slot: ReceiverSlot, name: string): string;
}
