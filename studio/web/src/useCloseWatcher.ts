import { useEffect, useEffectEvent } from 'react';

/**
 * While `open`, the phone's back gesture (and Escape) closes this instead of leaving the page,
 * where the browser has `CloseWatcher`; nothing elsewhere.
 */
export function useCloseWatcher(open: boolean, onClose: () => void): void {
  const close = useEffectEvent(onClose);
  useEffect(() => {
    const Watcher = (globalThis as { CloseWatcher?: new () => CloseWatcherLike }).CloseWatcher;
    if (!open || Watcher === undefined) return;
    const watcher = new Watcher();
    watcher.onclose = () => close();
    return () => watcher.destroy();
  }, [open]);
}

interface CloseWatcherLike {
  onclose: (() => void) | null;
  destroy: () => void;
}
