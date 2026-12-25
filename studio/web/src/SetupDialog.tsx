import { useCallback, useEffect, useLayoutEffect, useId, useRef, useState } from 'react';
import { CloseIcon } from './Icons';
import { keepInside } from './keepInside';
import { SeatMark } from './Marks';
import { ownEntry, seatAvatars } from './games/registry';
import { DEFAULT_SEAT_NAMES, type SeatNames } from './sessionView';
import {
  DEFAULT_INCREMENT_INDEX,
  DEFAULT_MINUTES_INDEX,
  DEFAULT_THINK_INDEX,
  INCREMENTS,
  MINUTES,
  MODE_TITLES,
  THINK_MS,
  BASELINE_GROUP,
  baselineLabel,
  botThinkIndexes,
  clockSeed,
  defaultBot,
  defaultRelease,
  defaultSecondBot,
  minutesLabel,
  modesFor,
  offeredMode,
  orderReleases,
  releaseLabel,
  resolveSeed,
  thinkLabel,
  playsAtOwnSpeed,
  OWN_SPEED_NOTE,
  type Mode,
  type SetupForm,
  type Side,
} from './setup';
import { loadSetup, saveSetup } from './setupMemory';

/** For newcomers, under the bots' list: nothing more is said of their strengths. */
const OLDER_NOTE = 'Older releases play weaker.';

function sideCaption(side: Side, names: SeatNames): string {
  switch (side) {
    case 'x':
      return `You play ${names[0]} and move first`;
    case 'random':
      return 'Random side';
    case 'o':
      return `You play ${names[1]}; the bot moves first`;
  }
}

/** What the menu hands back when Start is pressed. */
export interface SetupResult {
  form: SetupForm;
  seed: number;
}

interface Props {
  /** The mode selected when the menu opens. */
  initialMode: Mode;
  /** Called with each mode the owner selects, so the page can open the menu on it next time. */
  onModeChange?: (mode: Mode) => void;
  /** The release names of the game. */
  releases: readonly string[];
  /** The names of the game's baseline bots (ADR 0040), offered after the releases. */
  baselines?: readonly string[];
  /** Whether a person can play the game; when false, only the game between bots is offered. */
  humanPlay?: boolean;
  /** The names of the two seats (the first moves first), when the game has its own. */
  seatNames?: SeatNames;
  /** The game's id, for its seat marks. */
  game?: string;
  /** Starts the game; a rejected promise shows its message in the dialog. */
  onStart: (result: SetupResult) => Promise<void>;
  onClose: () => void;
  /** A game is in progress and Start would end it: the menu says so. */
  endsRunningGame?: boolean;
}

/** The positions of a clock's two sliders. */
interface ClockIndexes {
  minutes: number;
  increment: number;
}

/** A stable empty list, so that a dialog without baseline bots does not get a new one each time. */
const NO_BASELINES: readonly string[] = [];

const DEFAULT_CLOCK: ClockIndexes = {
  minutes: DEFAULT_MINUTES_INDEX,
  increment: DEFAULT_INCREMENT_INDEX,
};

/** The bots to choose from: the releases, newest first, then the baseline bots in a group. */
function ReleaseSelect({
  id,
  value,
  releases,
  baselines,
  game,
  onChange,
}: {
  id: string;
  value: string;
  releases: readonly string[];
  baselines: readonly string[];
  game: string | undefined;
  onChange: (value: string) => void;
}) {
  const latest = defaultRelease(releases);
  return (
    <select id={id} value={value} onChange={(event) => onChange(event.target.value)}>
      {orderReleases(releases).map((name) => (
        <option key={name} value={name}>
          {releaseLabel(name, latest)}
        </option>
      ))}
      {baselines.length > 0 && (
        <optgroup label={BASELINE_GROUP}>
          {baselines.map((name) => (
            <option key={name} value={name}>
              {baselineLabel(name, game)}
            </option>
          ))}
        </optgroup>
      )}
    </select>
  );
}

function ThinkSlider({
  id,
  label,
  index,
  onChange,
}: {
  id: string;
  label: string;
  index: number;
  onChange: (index: number) => void;
}) {
  return (
    <>
      <label htmlFor={id}>
        {label} <output htmlFor={id}>{thinkLabel(THINK_MS[index] ?? 100)}</output>
      </label>
      <input
        type="range"
        id={id}
        min={0}
        max={THINK_MS.length - 1}
        value={index}
        onChange={(event) => onChange(Number(event.target.value))}
      />
    </>
  );
}

/** The modal that sets a game up. It is mounted for one opening, so its fields start afresh. */
export function SetupDialog({
  initialMode,
  onModeChange,
  releases,
  baselines = NO_BASELINES,
  humanPlay = true,
  seatNames = DEFAULT_SEAT_NAMES,
  game,
  onStart,
  onClose,
  endsRunningGame = false,
}: Props) {
  const ids = useId();
  const id = (name: string) => `${ids}-${name}`;
  const startRef = useRef<HTMLButtonElement>(null);

  // The choices the last game was started with, in this browser.
  const [kept] = useState(() => loadSetup(game ?? '', [...releases, ...baselines]));
  // What was chosen in each mode stays while the menu is open and the mode is switched.
  const [mode, setMode] = useState<Mode>(() => offeredMode(humanPlay, initialMode));
  const [release, setRelease] = useState(() => kept.release ?? defaultBot(releases, baselines));
  const [thinkIndex, setThinkIndex] = useState(kept.thinkIndex ?? DEFAULT_THINK_INDEX);
  const [xRelease, setXRelease] = useState(() => kept.xRelease ?? defaultBot(releases, baselines));
  const [oRelease, setORelease] = useState(
    () => kept.oRelease ?? defaultSecondBot(releases, baselines),
  );
  // The think time of both bots, and the two of advanced mode.
  const [botsThinkIndex, setBotsThinkIndex] = useState(kept.botsThinkIndex ?? DEFAULT_THINK_INDEX);
  const [xThinkIndex, setXThinkIndex] = useState(DEFAULT_THINK_INDEX);
  const [oThinkIndex, setOThinkIndex] = useState(DEFAULT_THINK_INDEX);
  const [perBotEdited, setPerBotEdited] = useState(false);
  // The clock of each mode that has one.
  const [friendClock, setFriendClock] = useState<ClockIndexes>(kept.friendClock ?? DEFAULT_CLOCK);
  const [computerClock, setComputerClock] = useState<ClockIndexes>(
    kept.computerClock ?? DEFAULT_CLOCK,
  );
  const [side, setSide] = useState<Side>(kept.side ?? 'x');
  const [advanced, setAdvanced] = useState(false);
  const [seedText, setSeedText] = useState(() => String(clockSeed(Date.now())));
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    startRef.current?.focus();
  }, []);

  // While the game is being created the menu stays: closing it would hide an answer.
  const close = useCallback(() => {
    if (!busy) onClose();
  }, [busy, onClose]);

  // Before the menu is painted: a key pressed as soon as it shows must count.
  useLayoutEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') close();
    };
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, [close]);

  const clockIndexes = mode === 'friend' ? friendClock : computerClock;
  const setClockIndexes = mode === 'friend' ? setFriendClock : setComputerClock;
  const minutes = MINUTES[clockIndexes.minutes] ?? 10;
  const incrementSeconds = INCREMENTS[clockIndexes.increment] ?? 0;
  const think = (index: number) => THINK_MS[index] ?? 100;

  const pickMode = (picked: Mode) => {
    setMode(picked);
    onModeChange?.(picked);
  };
  // Turning advanced mode on starts the two bots' times from the shared one, unless one of them
  // was edited already: those times are kept.
  const setAdvancedMode = (on: boolean) => {
    if (on && !perBotEdited) {
      setXThinkIndex(botsThinkIndex);
      setOThinkIndex(botsThinkIndex);
    }
    setAdvanced(on);
  };

  const start = async () => {
    let form: SetupForm;
    if (mode === 'friend') {
      form = { mode, minutes, incrementSeconds };
    } else if (mode === 'computer') {
      form = { mode, release, thinkMs: think(thinkIndex), side, minutes, incrementSeconds };
    } else {
      const [xIndex, oIndex] = botThinkIndexes(advanced, botsThinkIndex, xThinkIndex, oThinkIndex);
      form = {
        mode,
        xRelease,
        oRelease,
        xThinkMs: think(xIndex),
        oThinkMs: think(oIndex),
      };
    }
    setBusy(true);
    setError(null);
    saveSetup(game ?? '', {
      mode,
      release,
      xRelease,
      oRelease,
      thinkIndex,
      botsThinkIndex,
      friendClock,
      computerClock,
      side,
    });
    try {
      await onStart({ form, seed: resolveSeed(advanced, seedText, Date.now()) });
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : String(failure));
      setBusy(false);
    }
  };

  // A side is shown as in its strip: the game's own picture, else its mark.
  const Avatar = game === undefined ? undefined : ownEntry(seatAvatars, game);
  const picture = (seat: number) =>
    Avatar === undefined ? <SeatMark seat={seat} game={game} /> : <Avatar seat={seat} />;
  const timed = mode === 'friend' || mode === 'computer';
  // A game against or between bots needs a bot to choose.
  const noBots = mode !== 'friend' && releases.length + baselines.length === 0;

  return (
    <div
      className="modal"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) close();
      }}
    >
      <div
        className="dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={id('title')}
        onKeyDown={(event) => {
          if (event.key === 'Tab') keepInside(event);
        }}
      >
        <header>
          <h2 id={id('title')}>Game setup</h2>
          <button className="x-btn" type="button" aria-label="Close" onClick={close}>
            <CloseIcon />
          </button>
        </header>
        <div className="body">
          <div className="modes" role="group" aria-label="Mode">
            {modesFor(humanPlay).map((choice) => (
              <button
                key={choice}
                type="button"
                aria-pressed={mode === choice}
                onClick={() => pickMode(choice)}
              >
                <strong>{MODE_TITLES[choice]}</strong>
              </button>
            ))}
          </div>
          {noBots && (
            <p className="hint no-bots" role="status">
              This game has no bot yet, so no game can be started here.
            </p>
          )}
          {mode === 'computer' && !noBots && (
            <>
              <div className="pair">
                <div className="field">
                  <label htmlFor={id('release')}>Release</label>
                  <ReleaseSelect
                    id={id('release')}
                    value={release}
                    releases={releases}
                    baselines={baselines}
                    game={game}
                    onChange={setRelease}
                  />
                  {releases.length > 1 && <p className="hint">{OLDER_NOTE}</p>}
                </div>
                <div className="field">
                  <span className="flabel">Your side</span>
                  <div className="sides" role="group" aria-label="Your side">
                    <button
                      type="button"
                      aria-pressed={side === 'x'}
                      aria-label={`Play ${seatNames[0]}`}
                      onClick={() => setSide('x')}
                    >
                      {picture(0)}
                    </button>
                    <button
                      type="button"
                      className="rnd"
                      aria-pressed={side === 'random'}
                      aria-label="Random side"
                      onClick={() => setSide('random')}
                    >
                      ?
                    </button>
                    <button
                      type="button"
                      aria-pressed={side === 'o'}
                      aria-label={`Play ${seatNames[1]}`}
                      onClick={() => setSide('o')}
                    >
                      {picture(1)}
                    </button>
                  </div>
                  <div className="side-cap">{sideCaption(side, seatNames)}</div>
                </div>
              </div>
              <div className="field">
                <ThinkSlider
                  id={id('think')}
                  label="Think time"
                  index={thinkIndex}
                  onChange={setThinkIndex}
                />
                {playsAtOwnSpeed(game, release, baselines) && (
                  <p className="hint own-speed">{OWN_SPEED_NOTE}</p>
                )}
              </div>
            </>
          )}
          {mode === 'bots' && !noBots && (
            <>
              <div className="pair">
                <div className="field">
                  <label htmlFor={id('x-release')}>{seatNames[0]} (moves first)</label>
                  <ReleaseSelect
                    id={id('x-release')}
                    value={xRelease}
                    releases={releases}
                    baselines={baselines}
                    game={game}
                    onChange={setXRelease}
                  />
                </div>
                <div className="field">
                  <label htmlFor={id('o-release')}>{seatNames[1]}</label>
                  <ReleaseSelect
                    id={id('o-release')}
                    value={oRelease}
                    releases={releases}
                    baselines={baselines}
                    game={game}
                    onChange={setORelease}
                  />
                </div>
              </div>
              {releases.length > 1 && <p className="hint older">{OLDER_NOTE}</p>}
              {!advanced && (
                <div className="field">
                  <ThinkSlider
                    id={id('bots-think')}
                    label="Think time"
                    index={botsThinkIndex}
                    onChange={setBotsThinkIndex}
                  />
                </div>
              )}
            </>
          )}
          {timed && !noBots && (
            <div className="pair">
              <div className="field">
                <label htmlFor={id('minutes')}>
                  {mode === 'computer' ? 'Your minutes' : 'Minutes per side'}{' '}
                  <output htmlFor={id('minutes')}>{minutesLabel(minutes)}</output>
                </label>
                <input
                  type="range"
                  id={id('minutes')}
                  min={0}
                  max={MINUTES.length - 1}
                  value={clockIndexes.minutes}
                  onChange={(event) =>
                    setClockIndexes({ ...clockIndexes, minutes: Number(event.target.value) })
                  }
                />
              </div>
              <div className="field">
                <label htmlFor={id('increment')}>
                  Increment in seconds <output htmlFor={id('increment')}>{incrementSeconds}</output>
                </label>
                <input
                  type="range"
                  id={id('increment')}
                  min={0}
                  max={INCREMENTS.length - 1}
                  value={clockIndexes.increment}
                  onChange={(event) =>
                    setClockIndexes({ ...clockIndexes, increment: Number(event.target.value) })
                  }
                />
              </div>
            </div>
          )}
          <label className="switch" htmlFor={id('advanced')}>
            Advanced mode
            <input
              type="checkbox"
              id={id('advanced')}
              checked={advanced}
              onChange={(event) => setAdvancedMode(event.target.checked)}
            />
          </label>
          {advanced && (
            <div className="adv">
              {mode === 'bots' && !noBots && (
                <div className="pair">
                  <div className="field">
                    <ThinkSlider
                      id={id('x-think')}
                      label={`${seatNames[0]} think`}
                      index={xThinkIndex}
                      onChange={(index) => {
                        setXThinkIndex(index);
                        setPerBotEdited(true);
                      }}
                    />
                  </div>
                  <div className="field">
                    <ThinkSlider
                      id={id('o-think')}
                      label={`${seatNames[1]} think`}
                      index={oThinkIndex}
                      onChange={(index) => {
                        setOThinkIndex(index);
                        setPerBotEdited(true);
                      }}
                    />
                  </div>
                </div>
              )}
              <div className="field">
                <label htmlFor={id('seed')}>Seed</label>
                <input
                  type="text"
                  id={id('seed')}
                  inputMode="numeric"
                  value={seedText}
                  onChange={(event) => setSeedText(event.target.value)}
                />
              </div>
            </div>
          )}
          {error !== null && (
            <p className="form-error" role="alert">
              {error}
            </p>
          )}
          {endsRunningGame && (
            <p className="hint ends-game">Starting a new game ends the one in progress.</p>
          )}
        </div>
        <footer>
          <button
            ref={startRef}
            className="btn primary"
            type="button"
            disabled={busy || noBots}
            onClick={() => void start()}
          >
            {busy ? 'Starting…' : endsRunningGame ? 'End this game and start' : 'Start'}
          </button>
        </footer>
      </div>
    </div>
  );
}
