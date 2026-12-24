import { useContext, useEffect, useState, type CSSProperties } from 'react';
import { RESIGN_CONFIRM_MS } from './GameTable';
import { TakebackIcon } from './Icons';
import { TurnDraftContext } from './turnDraft';

/**
 * Take back, in the phone's bar (`bar`) or under the move list (`panel`). A game with a draft of
 * the turn (turnDraft.ts) undoes its last action first; with none to undo, a played turn is
 * removed only after "Take back turn?" is pressed, within a few seconds. The other games take
 * their turn back at once. `disabled` says there is no played turn to remove; a draft that an
 * older position hides disables the button too, until the player is back on the turn.
 */
export function TakebackButton({
  variant,
  disabled,
  onTakeback,
}: {
  variant: 'bar' | 'panel';
  disabled: boolean;
  onTakeback: () => void;
}) {
  const draft = useContext(TurnDraftContext);
  const undoes = draft?.canUndo === true;
  const off = draft?.held === true || (disabled && !undoes);
  // The button's size when it asked, which it keeps, so that its neighbours do not move.
  const [asking, setAsking] = useState<CSSProperties | null>(null);
  if ((off || undoes) && asking !== null) setAsking(null);
  const sure = asking !== null;
  useEffect(() => {
    if (!sure) return;
    const timer = setTimeout(() => setAsking(null), RESIGN_CONFIRM_MS);
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') setAsking(null);
    };
    window.addEventListener('keydown', onKey);
    return () => {
      clearTimeout(timer);
      window.removeEventListener('keydown', onKey);
    };
  }, [sure]);
  const bar = variant === 'bar';
  const text = sure ? 'Take back turn?' : bar ? 'Take back' : 'Takeback';
  const name = undoes ? draft.name : bar && !sure ? 'Take back the last turn' : undefined;
  return (
    <button
      type="button"
      className={`${bar ? 'btn takeback' : 'ctrl takeback'}${sure ? ' asking' : ''}`}
      style={asking ?? undefined}
      aria-label={name}
      disabled={off}
      onClick={(event) => {
        if (undoes) {
          draft.undo();
        } else if (draft !== null && !sure) {
          const { width, height } = event.currentTarget.getBoundingClientRect();
          setAsking(bar ? { width } : { flex: 'none', width, height });
        } else {
          setAsking(null);
          onTakeback();
        }
      }}
    >
      <TakebackIcon />
      {bar ? <small>{text}</small> : <span>{text}</span>}
    </button>
  );
}
