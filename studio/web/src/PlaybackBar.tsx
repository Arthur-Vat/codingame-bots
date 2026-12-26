import type { CSSProperties } from 'react';
import { SPEEDS, speedAfter, speedLabel } from './analysis';
import { BackIcon, FirstIcon, ForwardIcon, LastIcon, PauseIcon, PlayIcon } from './Icons';

interface Props {
  /** The position on the board, among `0..last`. */
  cursor: number;
  last: number;
  /** Where the board is, in words. */
  caption: string;
  /** Whether a step is one action of a turn, not a whole move. */
  byAction?: boolean;
  playing: boolean;
  /** False in a side line, where there is nothing to play along. */
  canPlay?: boolean;
  speed: number;
  onGoto: (position: number) => void;
  onToggle: () => void;
  onSpeed: (speed: number) => void;
}

/**
 * The playback under the board: the slider over the positions with its caption, then the buttons:
 * first, previous, play or pause, next, last, and the speeds.
 */
export function PlaybackBar({
  cursor,
  last,
  caption,
  byAction = false,
  playing,
  canPlay = true,
  speed,
  onGoto,
  onToggle,
  onSpeed,
}: Props) {
  const atStart = cursor <= 0;
  const atEnd = cursor >= last;
  const step = byAction ? 'action' : 'move';
  const most = Math.max(0, last);
  const filled = most === 0 ? 0 : Math.min(1, Math.max(0, cursor / most));
  return (
    <div className="playback" data-testid="playback">
      <div className="timeline">
        <div className="timeline-caption" title={caption}>
          {caption}
        </div>
        {/* The page's keys move it (usePlayback.ts). Taking hold of it pauses the playback. */}
        <input
          type="range"
          aria-label="Position in the game"
          aria-valuetext={caption}
          min={0}
          max={most}
          step={1}
          value={cursor}
          disabled={most === 0}
          style={{ '--filled': filled } as CSSProperties}
          onPointerDown={() => {
            if (playing) onToggle();
          }}
          onChange={(event) => onGoto(event.target.valueAsNumber)}
        />
      </div>
      <button type="button" aria-label="First move" disabled={atStart} onClick={() => onGoto(0)}>
        <FirstIcon />
      </button>
      <button
        type="button"
        aria-label={`Previous ${step}`}
        disabled={atStart}
        onClick={() => onGoto(cursor - 1)}
      >
        <BackIcon />
      </button>
      <button
        type="button"
        className="play"
        aria-label={playing ? 'Pause' : 'Play'}
        disabled={last < 1 || !canPlay}
        onClick={onToggle}
      >
        {playing ? <PauseIcon /> : <PlayIcon />}
      </button>
      <button
        type="button"
        aria-label={`Next ${step}`}
        disabled={atEnd}
        onClick={() => onGoto(cursor + 1)}
      >
        <ForwardIcon />
      </button>
      <button type="button" aria-label="Last move" disabled={atEnd} onClick={() => onGoto(last)}>
        <LastIcon />
      </button>
      {/* On a phone, which has no room for them all: each press takes the next one. */}
      <button
        type="button"
        className="next-speed"
        aria-label={`Speed ${speedLabel(speed)}`}
        onClick={() => onSpeed(speedAfter(speed))}
      >
        {speedLabel(speed)}
      </button>
      <div className="speed" role="group" aria-label="Speed">
        {SPEEDS.map((value) => (
          <button
            key={value}
            type="button"
            aria-pressed={speed === value}
            onClick={() => onSpeed(value)}
          >
            {speedLabel(value)}
          </button>
        ))}
      </div>
    </div>
  );
}
