/* Where the keyboard goes: the map of the turn editor, and the options of an open picker. A page
   has a picker beside the cell and a phone's row under the map; the one drawn takes the keys. */

import type { KeyboardEvent } from 'react';
import type { PickerOption } from './turn';

const PICKERS = '.iaf-picker, .picker-row';

/** The buttons of the picker on screen that can be pressed. */
function options(): HTMLButtonElement[] {
  return [...document.querySelectorAll<HTMLButtonElement>(PICKERS)]
    .filter((picker) => picker.getClientRects().length > 0)
    .flatMap((picker) => [...picker.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')]);
}

export function focusOption(): void {
  options()[0]?.focus();
}

/** Whether the focus is on a button of a picker. */
export const inPicker = (): boolean => document.activeElement?.closest(PICKERS) != null;

export function focusMap(): void {
  [...document.querySelectorAll<HTMLElement>('.iaf-map.editing')]
    .find((map) => map.getClientRects().length > 0)
    ?.focus({ preventScroll: true });
}

/** The arrows go round the picker's options; Escape closes it and returns to the map. */
export function onPickerKey(event: KeyboardEvent, close: () => void): void {
  // A press is the button's own: the map under the picker must not take it.
  if (event.key === 'Enter' || event.key === ' ') event.stopPropagation();
  const forward = event.key === 'ArrowDown' || event.key === 'ArrowRight';
  if (forward || event.key === 'ArrowUp' || event.key === 'ArrowLeft') {
    event.preventDefault();
    event.stopPropagation();
    const list = options();
    const at = list.indexOf(document.activeElement as HTMLButtonElement);
    list[(at + (forward ? 1 : -1) + list.length) % list.length]?.focus();
  } else if (event.key === 'Escape') {
    event.preventDefault();
    event.stopPropagation();
    focusMap();
    close();
  }
}

/** A picker button's accessible name. */
export function optionName(option: PickerOption, x: number, y: number): string {
  const why = option.why === undefined ? '' : `, ${option.why}`;
  return `${option.label} at ${x}, ${y}: ${option.detail}${why}`;
}
