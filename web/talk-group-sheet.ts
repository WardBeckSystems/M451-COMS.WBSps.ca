/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The sheet of one talk group: its name and its destinations, with SAVE and CANCEL (XTM (Ward-Beck XTM console)
 * issue 435).
 *
 * Why: a group is set with a sheet, not by holding its key: a hold on a talk key talks. The sheet lists each
 * destination of the intercom matrix by family (talk buses, lines, panels, turrets, party, IFBs (Interruptible
 * Foldbacks), auxiliary buses, zones). SAVE sends the group to the Tap; a refusal stays on the sheet in the Tap's
 * words and nothing closes. CANCEL and Escape change nothing.
 *
 * The names are fixed here, as the Tap has them (rust/src/lib.rs DESTINATIONS): the sheet must work in the footer
 * before the intercom view is loaded.
 */
import type { TalkGroupState } from './talk-row';

/** Gives the names `PREFIX1 … PREFIXcount`. */
const numbered = (prefix: string, count: number): string[] => Array.from({ length: count }, (_, index) => `${prefix}${index + 1}`);

/** The destinations of the matrix by family, in the Tap's order: the words of the family, then its members. */
export const DESTINATION_FAMILIES: readonly (readonly [string, readonly string[]])[] = [
  ['TALK BUSES', numbered('TB', 4)], ['LINES', numbered('LINE', 8)], ['PANELS', numbered('PNL', 8)], ['TURRETS', numbered('STN', 8)],
  ['PARTY', ['PARTY']], ['IFB', numbered('IFB', 8)], ['AUX', numbered('AUX', 4)], ['ZONES', numbered('ZONE', 16)],
];

/** Gives a destination as the sheet shows it: `TB1` → `TB 1`. */
export const destinationWords = (destination: string): string => destination.replace(/^([A-Z]+)(\d+)$/, '$1 $2');

/** The longest name of a group, as the Tap takes it (talk_groups.rs NAME_LENGTH). */
const NAME_LENGTH = 12;

/**
 * Opens the sheet of `group` inside `owner`'s document. `save(name, destinations)` sends the group to the Tap; when
 * it throws, its words show on the sheet and the sheet stays open. Gives the dialog element.
 */
export function openTalkGroupSheet(owner: HTMLElement, group: TalkGroupState, save: (name: string, destinations: string[]) => Promise<void>): HTMLDialogElement {
  owner.ownerDocument.querySelector('dialog.talk-sheet')?.remove();
  const sheet = owner.ownerDocument.createElement('dialog');
  sheet.className = 'talk-sheet';
  sheet.setAttribute('aria-label', `Talk group ${group.number}`);
  const form = owner.ownerDocument.createElement('form');
  form.method = 'dialog';
  const heading = owner.ownerDocument.createElement('h2');
  heading.textContent = `TALK GROUP ${group.number}`;
  const nameLabel = owner.ownerDocument.createElement('label');
  nameLabel.className = 'talk-sheet-name';
  nameLabel.textContent = 'NAME ';
  const nameBox = owner.ownerDocument.createElement('input');
  nameBox.type = 'text';
  nameBox.maxLength = NAME_LENGTH;
  nameBox.value = group.name;
  nameBox.autocomplete = 'off';
  nameLabel.append(nameBox);
  form.append(heading, nameLabel);
  for (const [family, members] of DESTINATION_FAMILIES) {
    const set = owner.ownerDocument.createElement('fieldset');
    const legend = owner.ownerDocument.createElement('legend');
    legend.textContent = family;
    set.append(legend);
    for (const destination of members) {
      const label = owner.ownerDocument.createElement('label');
      const box = owner.ownerDocument.createElement('input');
      box.type = 'checkbox';
      box.value = destination;
      box.checked = group.destinations.includes(destination);
      label.append(box, ` ${destinationWords(destination)}`);
      set.append(label);
    }
    form.append(set);
  }
  const says = owner.ownerDocument.createElement('p');
  says.className = 'talk-sheet-says';
  says.setAttribute('role', 'alert');
  const keys = owner.ownerDocument.createElement('div');
  keys.className = 'talk-sheet-keys';
  const saveKey = owner.ownerDocument.createElement('button');
  saveKey.type = 'submit';
  saveKey.className = 'wbs-key';
  saveKey.textContent = 'SAVE';
  const cancelKey = owner.ownerDocument.createElement('button');
  cancelKey.type = 'button';
  cancelKey.className = 'wbs-key';
  cancelKey.textContent = 'CANCEL';
  keys.append(saveKey, cancelKey);
  form.append(says, keys);
  sheet.append(form);
  const close = (): void => { if (sheet.open && typeof sheet.close === 'function') sheet.close(); sheet.remove(); };
  cancelKey.addEventListener('click', close);
  sheet.addEventListener('cancel', () => sheet.remove()); // Escape
  form.addEventListener('submit', (submitEvent) => {
    submitEvent.preventDefault();
    const destinations = [...form.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')].filter((box) => box.checked).map((box) => box.value);
    saveKey.disabled = true;
    save(nameBox.value.trim(), destinations).then(close).catch((error: Error) => { says.textContent = `NOT SAVED: ${error.message}`; saveKey.disabled = false; });
  });
  owner.ownerDocument.body.append(sheet);
  if (typeof sheet.showModal === 'function') sheet.showModal(); else sheet.setAttribute('open', '');
  nameBox.focus();
  return sheet;
}
