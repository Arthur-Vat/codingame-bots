import {
  useEffect,
  useRef,
  useState,
  type ComponentType,
  type ReactNode,
  type RefObject,
} from 'react';
import type { Session } from './api';
import { clockClass, formatClock, formatSpent, type ClockState } from './clock';
import { ExportIcon, FlagIcon, SaveIcon } from './Icons';
import { SeatMark } from './Marks';
import { timeUsed } from './play';
import { moveRows, resultText, seatMark, statusText } from './sessionView';
import { seatNamesFor, type SeatCardProps } from './games/registry';
import { ownResult } from './announce';
import { MoveText, moveTitle } from './MoveText';
import { PlayerName } from './PlayerName';
import { TakebackButton } from './TakebackButton';

/**
 * One player's strip: name, mark, and the clock (humans) or the time used (bots). On a wide screen
 * it is a card beside the board, which a game can draw itself (`Card`).
 */
export function PlayerStrip({
  gameId,
  session,
  seat,
  clocks,
  running,
  stats,
  avatar,
  Card = PlainCard,
  frame,
  interactive = false,
}: {
  gameId: string;
  session: Session | null;
  seat: number;
  clocks: ClockState | null;
  /** The human seat whose clock runs. */
  running: number | null;
  /** The game's figures for this seat, before the clock. */
  stats?: ReactNode;
  /** The game's picture of this seat, in place of its mark. */
  avatar?: ReactNode;
  /** The game's card, in place of the plain one, with the position it counts. */
  Card?: ComponentType<SeatCardProps>;
  frame?: unknown;
  interactive?: boolean;
}) {
  const info = session?.seats[seat];
  const name = info?.name ?? `Player ${seat + 1}`;
  const sub = info ? seatMark(seat, seatNamesFor(gameId)) : '';
  const left = clocks?.remaining[seat] ?? null;
  // The side to move is marked, so that who plays shows without the game's card.
  const toMove = session !== null && session.status !== 'over' && session.to_act.includes(seat);
  let clock;
  if (session !== null && info?.kind === 'bot') {
    const thinking = session.status === 'bot_thinking' && session.to_act.includes(seat);
    clock = (
      <span
        className={`clock spent${thinking ? ' run' : ''}`}
        title="Time the bot has used"
        data-testid={`clock-${seat}`}
      >
        {formatSpent(timeUsed(session, seat))}
      </span>
    );
  } else if (left !== null) {
    clock = (
      <span
        className={`clock ${clockClass(left, running === seat)}`.trim()}
        data-testid={`clock-${seat}`}
      >
        {formatClock(left)}
      </span>
    );
  }
  return (
    <Card
      seat={seat}
      frame={frame}
      interactive={interactive}
      className={`player seat-${seat}${toMove ? ' to-move' : ''}`}
    >
      <div className="who">
        {avatar ?? <SeatMark seat={seat} className="chip" game={gameId} />}
        <span className="id">
          <PlayerName name={name} />
          {toMove && <span className="visually-hidden">, to move</span>}
          <small>
            {sub}
            {session?.result?.winner === seat && <span className="card-only"> · winner</span>}
          </small>
        </span>
      </div>
      {stats}
      {clock}
    </Card>
  );
}

/** The card of a game that has none of its own: the strip's parts and nothing more. */
function PlainCard({ seat, className, children }: SeatCardProps) {
  return (
    <div className={className} data-testid={`player-${seat}`}>
      {children}
    </div>
  );
}

/**
 * Keeps the shown move of a move list in view; at the latest position of a finished game, shows
 * the end block under the list.
 */
export function useKeepInView(
  shownTurn: number,
  turnCount: number,
  over: boolean,
  atLatest: boolean,
  active = true,
): RefObject<HTMLDivElement | null> {
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const element = list.current;
    if (element === null) return;
    if (over && atLatest) {
      element.scrollTop = element.scrollHeight;
      return;
    }
    const current = element.querySelector<HTMLElement>('button.cur');
    if (current === null) {
      // The position before the first turn.
      if (shownTurn < 0) element.scrollTop = 0;
      return;
    }
    if (current.offsetTop < element.scrollTop) {
      element.scrollTop = current.offsetTop;
    } else if (
      current.offsetTop + current.offsetHeight >
      element.scrollTop + element.clientHeight
    ) {
      element.scrollTop = current.offsetTop + current.offsetHeight - element.clientHeight;
    }
  }, [shownTurn, turnCount, over, atLatest, active]);
  return list;
}

/** One line of an info card: a term and its value. */
export function Row({ term, value }: { term: string; value: string }) {
  return (
    <>
      <dt>{term}</dt>
      <dd>{value}</dd>
    </>
  );
}

interface MoveListProps {
  gameId: string;
  session: Session | null;
  problem: string | null;
  lost: boolean;
  /** The turn the board shows the position after, or -1. */
  shownTurn: number;
  atLatest: boolean;
  /** The game's words for how a finished game ended, if it has any. */
  detail: string | null;
  /** What to add to the words of its end, for a game that was not played here. */
  endText?: (detail: string) => string;
  /** Whether the list is on screen: a list brought back keeps the shown move in view. */
  active?: boolean;
  onPick: (turn: number) => void;
}

/** The numbered moves, each one a button that shows its position, and the end block. */
export function MoveList({
  gameId,
  session,
  problem,
  lost,
  shownTurn,
  atLatest,
  detail,
  endText = (text) => text,
  active = true,
  onPick,
}: MoveListProps) {
  const turnCount = session?.turns.length ?? 0;
  const over = session?.result != null;
  const list = useKeepInView(shownTurn, turnCount, over, atLatest, active);

  if (problem !== null && session === null) {
    return (
      <div className="moves">
        <div className="empty">{problem}</div>
      </div>
    );
  }
  if (session === null) {
    return (
      <div className="moves">
        <div className="empty">Press New game to start a game.</div>
      </div>
    );
  }
  const rows = moveRows(session.turns);
  const result = session.result
    ? resultText(session.result, session.seats, detail, seatNamesFor(gameId))
    : null;
  const cell = (move: { turn: number; text: string }) => (
    <button
      type="button"
      className={move.turn === shownTurn ? 'cur' : undefined}
      aria-current={move.turn === shownTurn ? 'true' : undefined}
      title={moveTitle(gameId, move.text)}
      onClick={() => onPick(move.turn)}
    >
      <MoveText
        gameId={gameId}
        text={move.text}
        before={session.frames[move.turn - session.opening_turns]}
      />
    </button>
  );
  const own = session.result ? ownResult(session) : null;
  return (
    <>
      <div className="moves" aria-label="Moves" ref={list}>
        {rows.length === 0 && session.status !== 'failed' && (
          <div className="empty">{statusText(session, seatNamesFor(gameId))}</div>
        )}
        {rows.map((row) => (
          <MoveRowView key={row.number} number={row.number}>
            {cell(row.moves[0])}
            {row.moves[1] === null ? <span /> : cell(row.moves[1])}
          </MoveRowView>
        ))}
        {session.status === 'failed' && (
          <div className="failed" role="alert">
            {session.error ?? 'The game failed.'}
          </div>
        )}
        {lost && (
          <div className="lost" role="status">
            Connection lost — retrying
          </div>
        )}
      </div>
      {result && (
        <Result
          headline={own === null ? result.headline : `${own} · ${result.headline}`}
          detail={endText(result.detail)}
        />
      )}
    </>
  );
}

/** How a game ended, under its move list, whatever the list's position. */
export function Result({ headline, detail }: { headline: string; detail: string }) {
  return (
    <div className="result" data-testid="result" title={`${headline} ${detail}`.trim()}>
      <b>{headline}</b> {detail !== '' && <span>{detail}</span>}
    </div>
  );
}

function MoveRowView({ number, children }: { number: number; children: ReactNode }) {
  return (
    <>
      <span className="n">{number}</span>
      {children}
    </>
  );
}

/** How long the confirmation of a resignation waits before it takes itself back. */
export const RESIGN_CONFIRM_MS = 4000;

/**
 * The resign button, in two steps: the first click asks "Confirm resign", the second resigns. The
 * question goes away after RESIGN_CONFIRM_MS, on Escape, and when the button is not usable. The
 * caller gives it a new `key` for each session, so a new game starts with the first step.
 */
function ResignButton({ disabled, onResign }: { disabled: boolean; onResign: () => void }) {
  const [asking, setAsking] = useState(false);
  // A button that cannot be used forgets the question.
  if (disabled && asking) setAsking(false);
  const sure = asking && !disabled;
  useEffect(() => {
    if (!sure) return;
    const timer = setTimeout(() => setAsking(false), RESIGN_CONFIRM_MS);
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') setAsking(false);
    };
    window.addEventListener('keydown', onKey);
    return () => {
      clearTimeout(timer);
      window.removeEventListener('keydown', onKey);
    };
  }, [sure]);
  return (
    <button
      className={`ctrl${sure ? ' danger' : ''}`}
      type="button"
      disabled={disabled}
      onClick={() => {
        if (!sure) {
          setAsking(true);
          return;
        }
        setAsking(false);
        onResign();
      }}
    >
      <FlagIcon />
      <span>{sure ? 'Confirm resign' : 'Resign'}</span>
    </button>
  );
}

interface ControlsProps {
  /** The session the buttons belong to: a resignation asked in another one is forgotten. */
  sessionId: string;
  /** Takeback, resign: shown while a game with a human is on. */
  showPlayControls: boolean;
  takebackTo: number | null;
  resignSeat: number | null;
  canSave: boolean;
  /** The finished game is in the history already. */
  saved?: boolean;
  onTakeback: () => void;
  onResign: () => void;
  onSave: () => void;
  onExport: () => void;
}

/** The row of buttons under the move list. */
export function Controls({
  sessionId,
  showPlayControls,
  takebackTo,
  resignSeat,
  canSave,
  saved = false,
  onTakeback,
  onResign,
  onSave,
  onExport,
}: ControlsProps) {
  return (
    <div className="controls">
      {showPlayControls && (
        <>
          <TakebackButton variant="panel" disabled={takebackTo === null} onTakeback={onTakeback} />
          <ResignButton key={sessionId} disabled={resignSeat === null} onResign={onResign} />
        </>
      )}
      <button className="ctrl" type="button" disabled={!canSave || saved} onClick={onSave}>
        <SaveIcon />
        <span>{saved ? 'In your history' : 'Save'}</span>
      </button>
      <button className="ctrl" type="button" disabled={!canSave} onClick={onExport}>
        <ExportIcon />
        <span>Export file</span>
      </button>
    </div>
  );
}

/**
 * What to do after a game: play again with the same settings (a game played here), choose new
 * ones, and, when `link` is given, follow it: to the analysis board, or back to the history.
 */
export function EndBlock({
  onRematch,
  swaps = false,
  onNewGame,
  link,
  disabled,
  testId = 'end-block',
}: {
  onRematch?: () => void;
  /** Whether a rematch swaps the sides (`rematchRequest`). */
  swaps?: boolean;
  onNewGame: () => void;
  link?: { hash: string; label: string; onOpen?: () => void };
  disabled: boolean;
  testId?: string;
}) {
  return (
    <div className="after" data-testid={testId}>
      {onRematch !== undefined && (
        <button className="btn" type="button" disabled={disabled} onClick={onRematch}>
          Rematch
          {swaps && <small>sides swapped</small>}
        </button>
      )}
      <button className="btn" type="button" disabled={disabled} onClick={onNewGame}>
        New game
      </button>
      {link !== undefined && (
        <a
          className={onRematch === undefined ? 'btn' : 'btn wide'}
          href={link.hash}
          onClick={link.onOpen}
        >
          {link.label}
        </a>
      )}
    </div>
  );
}
