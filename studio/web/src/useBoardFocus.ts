import { useEffect, useRef, type RefObject } from 'react';

/**
 * Gives the board the focus after Start and after each move, but only when it would be lost (it is
 * on the page's body, the pressed button being gone): never from another control. `moment` changes
 * with every move; `ready` is false while the page is hidden or a dialog is open.
 */
export function useBoardFocus(
  moment: string | null,
  ready: boolean,
): RefObject<HTMLElement | null> {
  const column = useRef<HTMLElement>(null);
  const due = useRef<string | null>(moment);
  const wanted = useRef(false);
  useEffect(() => {
    if (due.current !== moment) {
      due.current = moment;
      wanted.current = moment !== null;
    }
    if (!wanted.current || !ready) return;
    // After the dialog has given the focus back, if it does.
    const timer = setTimeout(() => {
      wanted.current = false;
      const active = document.activeElement;
      if (active !== null && active !== document.body && active.isConnected) return;
      // A map that takes keys is inside the board.
      const board =
        column.current?.querySelector<HTMLElement>('.board-wrap [role="application"]') ??
        column.current?.querySelector<HTMLElement>('[data-testid="board-slot"]');
      board?.focus({ preventScroll: true });
    }, 0);
    return () => clearTimeout(timer);
  }, [moment, ready]);
  return column;
}
