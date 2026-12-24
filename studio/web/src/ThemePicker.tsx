import { useEffect, useId, useRef, useState, type KeyboardEvent } from 'react';
import { createPortal } from 'react-dom';
import { setGameTheme, useGameTheme, type ThemeKind } from './gameThemes';
import { themesFor } from './games/themeChoices';
import { CheckIcon, CloseIcon, PaletteIcon } from './Icons';

const KINDS: { kind: ThemeKind; label: string }[] = [
  { kind: 'pieces', label: 'Pieces' },
  { kind: 'board', label: 'Board' },
];

/**
 * The themes of a game, behind a palette in the top bar: two galleries (pieces, board) with a
 * picture of each choice; nothing for a game that offers none. The choice is remembered in the
 * browser and changes every board of the page at once, so the gallery stays open to try several.
 */
export function ThemePicker({ gameId }: { gameId: string }) {
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const id = useId();
  if (themesFor(gameId) === undefined) return null;
  const close = () => {
    setOpen(false);
    button.current?.focus();
  };
  return (
    <>
      <button
        ref={button}
        type="button"
        className="icon-btn theme-btn"
        aria-label="Theme"
        title="Theme of the pieces and the board"
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-controls={open ? id : undefined}
        onClick={() => setOpen(!open)}
      >
        <PaletteIcon />
      </button>
      {/* Outside the top bar, whose blurred background would hold a fixed sheet inside it. */}
      {open && createPortal(<Gallery id={id} gameId={gameId} onClose={close} />, document.body)}
    </>
  );
}

/** Tab goes round the dialog's buttons: past the last comes the first, and the other way round. */
function keepInside(event: KeyboardEvent<HTMLElement>) {
  const buttons = event.currentTarget.querySelectorAll('button');
  const first = buttons[0];
  const last = buttons[buttons.length - 1];
  const at = document.activeElement;
  const past = event.shiftKey ? at === first || at === event.currentTarget : at === last;
  if (!past) return;
  event.preventDefault();
  (event.shiftKey ? last : first)?.focus();
}

function Gallery({ id, gameId, onClose }: { id: string; gameId: string; onClose: () => void }) {
  const chosen = useGameTheme(gameId);
  const offered = themesFor(gameId);
  const panel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    panel.current?.focus();
  }, []);
  if (offered === undefined) return null;
  // The pieces are shown on the chosen board's ground, as they will be.
  const ground = offered.board.options.find((option) => option.id === chosen.board)?.ground;
  return (
    <>
      <div className="theme-backdrop" aria-hidden="true" onClick={onClose} />
      <div
        ref={panel}
        id={id}
        className="theme-panel"
        role="dialog"
        aria-modal="true"
        aria-label="Theme"
        tabIndex={-1}
        onKeyDown={(event) => {
          // The page's keys (End turn, undo, the steps) do not act from here.
          event.stopPropagation();
          if (event.key === 'Escape') onClose();
          if (event.key === 'Tab') keepInside(event);
        }}
      >
        <header>
          <h2>Theme</h2>
          <button
            type="button"
            className="icon-btn"
            aria-label="Close the themes"
            onClick={onClose}
          >
            <CloseIcon />
          </button>
        </header>
        {KINDS.map(({ kind, label }) => (
          <section key={kind} role="group" aria-label={label}>
            <h3>{label}</h3>
            <div className="swatches">
              {offered[kind].options.map((option) => (
                <button
                  key={option.id}
                  type="button"
                  className="swatch"
                  aria-pressed={chosen[kind] === option.id}
                  onClick={() => setGameTheme(gameId, kind, option.id)}
                >
                  <span
                    className={`swatch-art ${kind}`}
                    style={
                      kind === 'pieces' && ground !== undefined
                        ? { backgroundImage: `url("${ground}")` }
                        : undefined
                    }
                  >
                    {option.preview.map((url, index) => (
                      <img key={index} src={url} alt="" draggable={false} />
                    ))}
                    <span className="swatch-on">
                      <CheckIcon />
                    </span>
                  </span>
                  <span className="swatch-name">{option.label}</span>
                </button>
              ))}
            </div>
          </section>
        ))}
      </div>
    </>
  );
}
