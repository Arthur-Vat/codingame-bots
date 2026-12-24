import type { KeyboardEvent } from 'react';

const FOCUSABLE = 'button, input, select, textarea, a[href]';

/** Tab goes round a dialog's controls: past the last comes the first, and the other way round. */
export function keepInside(event: KeyboardEvent<HTMLElement>) {
  const controls = [...event.currentTarget.querySelectorAll<HTMLElement>(FOCUSABLE)].filter(
    (control) => !control.matches(':disabled'),
  );
  const first = controls[0];
  const last = controls[controls.length - 1];
  const at = document.activeElement;
  const past = event.shiftKey ? at === first || at === event.currentTarget : at === last;
  if (!past) return;
  event.preventDefault();
  (event.shiftKey ? last : first)?.focus();
}
