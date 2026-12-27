import { useCallback, useEffect, useEffectEvent, useId, useMemo, useRef, useState } from 'react';
import {
  createSession,
  deleteSession,
  getSession,
  getRecordText,
  postAnswer,
  postEnd,
  postMove,
  postTakeback,
  postHistoryText,
  saveSession,
  type GameSummary,
  type Session,
  type SessionRequest,
} from './api';
import type { AfterRequest } from './afterRequest';
import { Announcer } from './Announcer';
import { endOf, exportName, formatDate, playerLine } from './analysis';
import { recordTextOf } from './recordText';
import type { Replay } from './replay';
import { noteLookedAt } from './lookedAt';
import { useBoardFocus } from './useBoardFocus';
import { BoardOverlay } from './BoardOverlay';
import { botsPlaying, unplayedView } from './botGame';
import { SeatMark } from './Marks';
import { ChanceBar } from './ChanceBar';
import { setChanceOn, useChanceOn } from './useChanceOn';
import { PlayingOverlay } from './PlayingOverlay';
import { downloadText, errorMessage, typesText } from './browser';
import { BoardSlot } from './BoardSlot';
import { clockSeed } from './setup';
import {
  emptyFrameFor,
  freeTurns,
  ownEntry,
  renderers,
  resultDetailFor,
  seatAvatars,
  seatCards,
  seatNamesFor,
  seatStats,
  turnCounters,
  chances,
} from './games/registry';
import { forgetSession, runningGame, savedNotes } from './kept';
import { StatusPanel } from './Panels';
import { RunningPanel } from './RunningPanel';
import { loadSetup } from './setupMemory';
import { useCloseWatcher } from './useCloseWatcher';
import { useRunningNote } from './useRunningNote';
import { BackIcon, ForwardIcon, OptionsIcon } from './Icons';
import { TakebackButton } from './TakebackButton';
import { Controls, EndBlock, MoveList, PlayerStrip, Row } from './GameTable';
import type { GamesState } from './hooks';
import { ServerNotice } from './HomePage';
import {
  canPlay,
  hasGameInProgress,
  controlsFor,
  cursorAfterKey,
  exportFileName,
  findMoveIndex,
  frameAfterTurn,
  rematchRequest,
  runningSeat,
  timeoutDue,
  sessionMode,
  turnOfFrame,
} from './play';
import { SetupDialog, type SetupResult } from './SetupDialog';
import { PlaybackBar } from './PlaybackBar';
import { routeHash } from './route';
import {
  bottomSeat,
  moveBeingPlayed,
  overlayFor,
  seatMark,
  sessionTitle,
  statusText,
} from './sessionView';
import {
  buildSessionRequest,
  clockLabel,
  clockOf,
  DEFAULT_MODE,
  type ClockSettings,
  type Mode,
} from './setup';
import { captionOf, frameOfPosition, lastPosition, positionOfFrame, timelineOf } from './timeline';
import { Toast, useToast } from './Toast';
import { useClocks } from './useClocks';
import { usePlayback } from './usePlayback';
import { useSession } from './useSession';

const GAME_BLURBS: Record<string, string> = {
  uttt: 'Nine small boards. Your move sends the opponent to the small board matching the cell you played. Win three small boards in a row, or the most small boards when no move is left.',
  'ice-and-fire':
    "Train and move units on a 12 by 12 map to take territory and the opponent's headquarters. Cells cut off from your headquarters are lost, and so are the units on them. Play it against a bot with clicks on the board, or watch two bots play.",
};

interface Props {
  gameId: string;
  sessionId: string | null;
  /** A finished game to show in place of a session: one of the history, an arena game or a file. */
  replay?: Replay;
  /** Whether the Play tab is the one shown. The page stays mounted while another tab is shown, so a game goes on (its clocks, its bots), but it takes no key and opens no dialog. */
  active: boolean;
  gamesState: GamesState;
  /** The clock chosen for this session, kept by the app until a later change runs it. */
  clock: ClockSettings | null;
  onStarted: (sessionId: string, clock: ClockSettings | null) => void;
  /** Rematch or New game asked on the analysis board of the session; run once, then cleared. */
  request: AfterRequest | null;
  onRequestDone: () => void;
}

function InfoCard({
  game,
  gameId,
  session,
  replay,
  move,
  clock,
  problem,
}: {
  game: GameSummary | null;
  gameId: string;
  session: Session | null;
  replay: Replay | undefined;
  /** The number of the move being played, from the real session (a game of two bots hides its moves). */
  move: number | null;
  clock: ClockSettings | null;
  problem: string | null;
}) {
  if (session === null) {
    const blurb = problem ?? ownEntry(GAME_BLURBS, gameId);
    return (
      <section className="panel info">
        <h3>{game?.name ?? gameId}</h3>
        {blurb !== undefined && <p className="hint">{blurb}</p>}
      </section>
    );
  }
  const bot = session.seats.find((seat) => seat.kind === 'bot');
  const bots = session.seats.filter((seat) => seat.kind === 'bot').length;
  return (
    <section className="panel info">
      <h3>{sessionTitle(session)}</h3>
      <dl>
        <dt>Status</dt>
        <dd>{statusText(session, seatNamesFor(gameId))}</dd>
        {session.status === 'over' && (
          <Row term="Source" value={replay?.model.source ?? 'Played here'} />
        )}
        {replay !== undefined && <Row term="Date" value={formatDate(replay.model.unixTime)} />}
        {replay !== undefined &&
          replay.model.players.map((player, index) => (
            <Row
              key={index}
              term={seatMark(index, seatNamesFor(gameId))}
              value={playerLine(player)}
            />
          ))}
        {replay === undefined &&
          bots === 2 &&
          session.seats.map((seat, index) => (
            <Row key={index} term={seatMark(index, seatNamesFor(gameId))} value={seat.name} />
          ))}
        {replay === undefined && bots === 1 && bot?.kind === 'bot' && (
          <Row term="Bot" value={bot.release} />
        )}
        {bots === 2 && move !== null && <Row term="Move" value={String(move)} />}
        {clock !== null ? (
          <Row term="Clock" value={clockLabel(clock)} />
        ) : (
          replay === undefined && bots === 0 && <Row term="Clock" value="No time limit" />
        )}
        <Row term="Seed" value={String(session.seed)} />
      </dl>
    </section>
  );
}

/** Over the board while the list of games loads, or after it failed to. */
function LoadingGame({ state }: { state: GamesState }) {
  return state.error === null ? (
    <div className="rewind" role="status">
      <strong>Loading the game…</strong>
    </div>
  ) : (
    <div className="rewind running">
      <p role="alert">The game could not be loaded: {state.error.message}</p>
      <button type="button" className="btn primary" onClick={state.retry}>
        Try again
      </button>
    </div>
  );
}

const NO_FRAMES: unknown[] = [];

/** How long to wait before reporting a timeout again after a failure. */
const TIMEOUT_RETRY_MS = 1000;

export function GamePage({
  gameId,
  sessionId,
  replay,
  active,
  gamesState,
  clock,
  onStarted,
  request,
  onRequestDone,
}: Props) {
  const live = useSession(sessionId);
  const { error, apply } = live;
  const session = replay?.session ?? live.session;
  const menuId = useId();
  // The setup menu: null while it is closed, else the mode it opened with.
  const [dialogMode, setDialogMode] = useState<Mode | null>(null);
  // The mode last chosen in the menu, which the menu opens with next.
  const [lastMode, setLastMode] = useState<Mode>(() => loadSetup(gameId).mode ?? DEFAULT_MODE);
  // The menu has opened by itself since the Play tab was last shown without a game.
  const [autoOpened, setAutoOpened] = useState(false);
  const [coordinates, setCoordinates] = useState(false);
  const chanceOn = useChanceOn();
  // The phone's menu (its button is drawn on phones only). It is open for the moment it was
  // opened in: a move, a new session, a game's end or the setup menu closes it.
  const [menuAt, setMenuAt] = useState<string | null>(null);
  // The tab of the panel right of the board, off phones: the game, or the options (the phone's
  // menu).
  const [panelTab, setPanelTab] = useState<'play' | 'options'>('play');
  // A request of ours is in flight: input and clocks wait for its answer.
  const [pending, setPending] = useState(false);
  const inFlight = useRef(false);
  // A new game is being created (Rematch, or a dialog's Start): one at a time.
  const launching = useRef(false);
  const [starting, setStarting] = useState(false);
  // After a failed timeout report, the next try waits a moment.
  const [backingOff, setBackingOff] = useState(false);
  // The session whose finished game was saved from this page (it reads "In your history").
  const [savedSession, setSavedSession] = useState<string | null>(
    replay?.model.saved === true ? replay.session.id : null,
  );
  // The position the user looks at while looking back; null follows the latest one.
  const [pinned, setPinned] = useState<{ sessionId: string | null; position: number } | null>(null);
  const toast = useToast();
  // A finished game played here goes to the history by itself: the next game takes its place.
  const finished =
    replay === undefined && session?.status === 'over' && session.turns.length > 0
      ? session.id
      : null;
  const noted = useMemo(() => finished !== null && savedNotes.load(finished) !== null, [finished]);
  const keeping = useRef<Promise<void>>(Promise.resolve());
  // The finished game that could not be saved, once the user was told.
  const warned = useRef<string | null>(null);
  const kept = useCallback((id: string) => {
    savedNotes.save(id, true);
    setSavedSession(id);
  }, []);
  useEffect(() => {
    if (finished === null || noted) return;
    // Where the browser cannot, Save stays there to be pressed, and says why.
    keeping.current = saveSession(finished).then(
      () => kept(finished),
      () => undefined,
    );
  }, [finished, noted, kept]);
  const inHistory = session?.status === 'over' && (noted || savedSession === session.id);

  const game = gamesState.games?.find((candidate) => candidate.id === gameId) ?? null;
  const gameMissing = gamesState.games !== null && game === null;
  const closeDialog = useCallback(() => setDialogMode(null), []);
  const openMenu = (mode: Mode) => {
    setMenuAt(null);
    setLastMode(mode);
    setDialogMode(mode);
  };
  // Another session in the address (Back, then Forward) closes the menus over the last one.
  const [addressed, setAddressed] = useState(sessionId);
  if (addressed !== sessionId) {
    setAddressed(sessionId);
    setMenuAt(null);
    setDialogMode(null);
  }
  // With no session in the address, the game in progress that Continue leads to, if any.
  const running = sessionId === null ? runningGame(gameId) : null;
  // A session the engine does not have any more.
  const gone = sessionId !== null && error?.status === 404 ? sessionId : null;
  useRunningNote(replay === undefined ? session : null, gone);
  // A page that is not shown opens no menu.
  if (!active && dialogMode !== null) setDialogMode(null);
  // The Play tab shown with no game opens the menu by itself, once: not again after it was closed,
  // but again the next time the tab is shown without a game. A session in the address never opens
  // it, and it waits for the game list to know the game. (Adjusted while rendering, so it runs
  // once also in strict mode.)
  if (!active || sessionId !== null || replay !== undefined) {
    if (autoOpened) setAutoOpened(false);
  } else if (game !== null && !autoOpened && running === null) {
    setAutoOpened(true);
    setDialogMode(lastMode);
  }

  // While two bots play, nothing of their game is shown (a spinner is, over the empty board); the
  // actions below keep using the real session.
  const shownSession = session === null ? null : unplayedView(session);
  const playing = session !== null && botsPlaying(session);

  const clocks = useClocks(shownSession, clock);
  const clockSeat = clock === null ? null : runningSeat(shownSession);

  // The board steps over the timeline's positions; the turns and the rules count the frames.
  const frames = shownSession?.frames ?? NO_FRAMES;
  const latestFrame = frames[frames.length - 1];
  const timeline = useMemo(() => timelineOf(gameId, frames), [gameId, frames]);
  const latest = lastPosition(timeline);
  const pinnedAt = pinned !== null && pinned.sessionId === sessionId ? pinned.position : null;
  const looked = pinnedAt === null ? latest : Math.min(pinnedAt, latest);
  // A game that is over stays here with its playback: it starts on the position that was looked at,
  // and a game between two bots, or one that was not played here, on its first one, paused.
  const over = shownSession?.status === 'over';
  const startAt =
    over && (replay !== undefined || sessionMode(shownSession) === 'bots') ? 0 : looked;
  const playback = usePlayback(latest, startAt, over ? shownSession.id : null, {
    active,
    keys: active && dialogMode === null,
  });
  const shown = over ? playback.cursor : looked;
  const atLatest = shown === latest;
  const shownTurn =
    shownSession === null
      ? -1
      : turnOfFrame(frameOfPosition(timeline, shown), shownSession.opening_turns);

  /**
   * Saves the game that a new one is about to replace if it is over and not in the history yet: the
   * one shown, or one that ended while no page showed it. Throws, once a game, when it cannot.
   */
  const keepOld = async (id: string) => {
    await keeping.current;
    if (savedNotes.load(id) !== null) return;
    const old = await getSession(id).catch(() => null);
    if (old?.status !== 'over' || old.turns.length === 0) return;
    try {
      await saveSession(id);
      kept(id);
    } catch (failure) {
      if (warned.current === id) return;
      warned.current = id;
      throw new Error(
        `The last game could not be saved (${errorMessage(failure)}). Press again to go on without it.`,
        { cause: failure },
      );
    }
  };

  const launch = async (request: SessionRequest, newClock: ClockSettings | null) => {
    if (launching.current) return;
    launching.current = true;
    setStarting(true);
    try {
      const old = sessionId ?? running?.id;
      if (old !== undefined) await keepOld(old);
      const id = await createSession(request);
      if (old !== undefined) {
        // The old game is forgotten; if the server cannot do it, it drops the session itself.
        deleteSession(old).catch(() => undefined);
        forgetSession(old);
      }
      onStarted(id, newClock);
      setDialogMode(null);
      window.location.hash = routeHash({ page: 'game', gameId, tab: 'play', sessionId: id });
    } finally {
      launching.current = false;
      setStarting(false);
    }
  };

  const start = ({ form, seed }: SetupResult) =>
    launch(buildSessionRequest(gameId, form, seed, Math.random), clockOf(form));

  /** Runs a request that answers with the session, one at a time. `onFailure` runs before the request counts as settled. */
  const run = async (job: (current: Session) => Promise<Session>, onFailure?: () => void) => {
    if (session === null || inFlight.current) return;
    inFlight.current = true;
    setPending(true);
    try {
      apply(await job(session));
    } catch (failure) {
      toast.show(errorMessage(failure));
      onFailure?.();
    } finally {
      inFlight.current = false;
      setPending(false);
    }
  };

  const playable = canPlay(shownSession, pending, atLatest, game?.free_turns === true);
  const onAction = (action: unknown) => {
    if (session === null || !playable) return;
    const index = findMoveIndex(session.human_moves, action);
    const seat = session.to_act[0];
    if (index === -1 || seat === undefined) return;
    void run((current) => postMove(current.id, seat, index));
  };

  const sendAnswer = async (seat: number, answer: string) => {
    if (session === null || !playable) return;
    await run((current) => postAnswer(current.id, seat, answer));
  };

  const controls = controlsFor(shownSession, pending);
  const takeback = () => {
    const keep = controls.takebackTo;
    if (keep === null) return;
    setPinned(null);
    void run((current) => postTakeback(current.id, keep));
  };
  const resign = () => {
    const seat = controls.resignSeat;
    if (seat === null) return;
    void run((current) => postEnd(current.id, seat, 'resign'));
  };

  const save = async () => {
    if (session === null) return;
    try {
      let duplicate: boolean;
      if (replay !== undefined) {
        // A game that was not played here is saved as the text it came in.
        ({ duplicate } = await postHistoryText(await recordTextOf(replay.model)));
        setSavedSession(session.id);
      } else {
        ({ duplicate } = await saveSession(session.id));
        // Only a game that is over is saved whole: one saved while it goes on is not "in" the history.
        if (session.status === 'over') kept(session.id);
      }
      toast.show(duplicate ? 'Already in your history' : 'Saved to your history');
    } catch (failure) {
      toast.show(errorMessage(failure));
    }
  };
  const exportFile = async () => {
    if (session === null) return;
    try {
      if (replay !== undefined) {
        downloadText(exportName(replay.model), await recordTextOf(replay.model));
        return;
      }
      downloadText(
        exportFileName(session.game, session.seed, new Date()),
        await getRecordText(session.id),
      );
    } catch (failure) {
      toast.show(errorMessage(failure));
    }
  };
  const rematch = async () => {
    if (session === null) return;
    try {
      await launch(rematchRequest(session, clockSeed(Date.now())), clock);
    } catch (failure) {
      toast.show(errorMessage(failure));
    }
  };

  // A human clock that reaches zero ends the game (it expires once, see clock.ts). The report is
  // made as soon as nothing of ours is in flight and the server is not busy, and again after a
  // failure, so a timeout is never lost.
  const timeoutSeat = timeoutDue(session, clocks?.expired ?? null, pending, backingOff);
  const reportTimeout = useEffectEvent((seat: number) => {
    void run(
      (current) => postEnd(current.id, seat, 'timeout'),
      () => {
        setBackingOff(true);
        setTimeout(() => setBackingOff(false), TIMEOUT_RETRY_MS);
      },
    );
  });
  useEffect(() => {
    if (timeoutSeat !== null) reportTimeout(timeoutSeat);
  }, [timeoutSeat]);

  // ← → Home End look back and forward, as on Lichess. Escape closes the phone's menu.
  const onKey = useEffectEvent((event: KeyboardEvent) => {
    if (event.key === 'Escape' && menuOpen) {
      setMenuAt(null);
      return;
    }
    if (!active || over || dialogMode !== null || latest < 0 || typesText(event.target)) return;
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    const next = cursorAfterKey(event.key, shown, latest);
    if (next === undefined) return;
    event.preventDefault();
    setPinned(next === null ? null : { sessionId, position: next });
  });
  useEffect(() => {
    const handler = (event: KeyboardEvent) => onKey(event);
    window.addEventListener('keydown', handler);
    return () => window.removeEventListener('keydown', handler);
  }, []);

  /** One step back or forward, as the keys ← → do: the phone has no keys. */
  const step = (key: 'ArrowLeft' | 'ArrowRight') => {
    if (over || latest < 0) return;
    const next = cursorAfterKey(key, shown, latest);
    if (next !== undefined) setPinned(next === null ? null : { sessionId, position: next });
  };

  const pickTurn = (turn: number) => {
    if (shownSession === null) return;
    const position = positionOfFrame(timeline, frameAfterTurn(turn, shownSession.opening_turns));
    if (over) {
      playback.goto(position);
      return;
    }
    setPinned(position >= latest ? null : { sessionId, position });
  };

  const bottom = bottomSeat(shownSession);
  const problem = gameMissing
    ? `The server has no game called ${gameId}.`
    : error && session === null
      ? error.message
      : null;

  const Renderer = renderers[gameId];
  const frame = timeline.positions[shown]?.frame;
  // With no frame yet (no game, or a session still compiling) the game's empty board is drawn.
  const shownFrame = frame ?? emptyFrameFor(gameId);
  const detail =
    shownSession?.result?.end.kind === 'finished' && latestFrame !== undefined
      ? resultDetailFor(gameId, latestFrame)
      : null;
  const mode = shownSession === null ? null : sessionMode(shownSession);
  const gameInProgress = hasGameInProgress(session) || running !== null;
  useCloseWatcher(active && dialogMode !== null && !starting, closeDialog);
  const loadingMoment = `${sessionId}|loading`;
  const starts =
    shownSession === null || ['compiling', 'measuring', 'rewinding'].includes(shownSession.status);
  const menuMoment = starts
    ? loadingMoment
    : `${sessionId}|${shownSession.turns.length}|${shownSession.status}`;
  // A hidden tab or the setup menu closes it, as a new moment does; a game that has just loaded
  // (after a reload, with its bots) does not.
  if (menuAt !== null && (!active || dialogMode !== null)) setMenuAt(null);
  else if (menuAt === loadingMoment && menuMoment !== loadingMoment) setMenuAt(menuMoment);
  const menuOpen = menuAt === menuMoment;
  useCloseWatcher(active && menuOpen, () => setMenuAt(null));
  // A new game, or the end of one, shows the Play tab: the turn, or the result.
  const tabMoment = `${sessionId}|${over}`;
  const [tabAt, setTabAt] = useState(tabMoment);
  if (tabAt !== tabMoment) {
    setTabAt(tabMoment);
    setPanelTab('play');
  }
  const toggleMenu = () => setMenuAt(menuOpen ? null : menuMoment);

  // Rematch or New game asked on the analysis board of this session, once the Play tab is shown
  // with the finished game. The request is cleared as it is taken; a request taken already (the
  // effect runs twice in strict mode) is not run again.
  const requested =
    request !== null &&
    active &&
    over &&
    request.gameId === gameId &&
    request.sessionId === sessionId &&
    session?.id === sessionId
      ? request
      : null;
  const handled = useRef<AfterRequest | null>(null);
  const runRequest = useEffectEvent((taken: AfterRequest) => {
    onRequestDone();
    if (taken.action === 'rematch') {
      void rematch();
    } else if (mode !== null) {
      openMenu(mode);
    }
  });
  useEffect(() => {
    if (requested === null || handled.current === requested) return;
    handled.current = requested;
    runRequest(requested);
  }, [requested]);

  const free = game?.free_turns === true ? ownEntry(freeTurns, gameId) : undefined;
  // A game whose turns are written in a panel looks after its own focus, but for the start and the
  // end.
  const boardColumn = useBoardFocus(
    session === null
      ? null
      : `${session.id}|${free === undefined ? `${session.turns.length}|${pending}` : over}`,
    active && dialogMode === null,
  );
  const humanSeat = shownSession?.to_act[0];
  const turnPanel = free === undefined ? null : <free.Panel />;
  // A game whose turns are written in a panel has End turn in the phone's bar while it runs.
  const takesTurns = free !== undefined && !over && mode !== null && mode !== 'bots';
  const Stats = ownEntry(seatStats, gameId);
  const statsOf = (seat: number) =>
    Stats === undefined || frame === undefined ? undefined : (
      <Stats frame={frame} seat={seat} interactive={playable} />
    );
  // A frame's turn is the one about to be played. The playback of a finished game shows what was
  // played: the turn of the frame before, the one its caption names.
  const countedFrame = over ? frames[Math.max(0, frameOfPosition(timeline, shown) - 1)] : frame;
  const counter =
    countedFrame === undefined ? null : (ownEntry(turnCounters, gameId)?.(countedFrame) ?? null);
  const Avatar = ownEntry(seatAvatars, gameId);
  const Card = ownEntry(seatCards, gameId);
  const picture = (seat: number) =>
    Avatar === undefined ? (
      <SeatMark seat={seat} className="chip" game={gameId} />
    ) : (
      <Avatar seat={seat} />
    );
  // How far two bots are in a game that is not shown: its turn, or its move.
  const played = session?.frames.at(-1);
  const turn = playing ? (ownEntry(turnCounters, gameId)?.(played) ?? null) : null;
  const progress =
    turn === null
      ? `Move ${session === null ? 0 : session.turns.length + 1}`
      : `Turn ${turn.replace('/', ' of ')}`;
  // Once a game is over: during one, the bar would help a player.
  const chance = ownEntry(chances, gameId);
  const strip = (seat: number) => (
    <PlayerStrip
      gameId={gameId}
      session={shownSession}
      seat={seat}
      clocks={clocks}
      running={clockSeat}
      stats={statsOf(seat)}
      avatar={Avatar === undefined ? undefined : <Avatar seat={seat} />}
      Card={Card}
      frame={frame}
      interactive={playable}
    />
  );
  const page = (
    <>
      {gamesState.error?.unreachable && (
        <div className="wrap" hidden={!active} style={{ paddingBlock: '24px 0' }}>
          <ServerNotice />
        </div>
      )}
      <main
        className={`wrap game play tab-${panelTab}${menuOpen ? ' menu-open' : ''}${session === null ? ' no-game' : ''}${over ? ' over' : ''}${takesTurns ? ' takes-turns' : ''}${chance === undefined ? '' : ' has-chance'}`}
        hidden={!active}
        data-testid={replay === undefined ? 'play-tab' : 'replay-tab'}
      >
        {replay !== undefined && <h1 className="visually-hidden">Replay</h1>}
        <section className="board-col" ref={boardColumn}>
          {strip(1 - bottom)}
          <div className="board-row">
            <BoardSlot
              showCoordinates={coordinates}
              label={`${game?.name ?? gameId} board`}
              bare={Renderer !== undefined}
              overlay={
                // Nothing of a game can be played before the list of games is there.
                gamesState.games === null && !gamesState.error?.unreachable ? (
                  <LoadingGame state={gamesState} />
                ) : shownSession === null ? (
                  running !== null && (
                    <RunningPanel
                      running={running.state}
                      href={routeHash({
                        page: 'game',
                        gameId,
                        tab: 'play',
                        sessionId: running.id,
                      })}
                      onNewGame={() => openMenu(lastMode)}
                    />
                  )
                ) : (
                  <>
                    <BoardOverlay overlay={overlayFor(shownSession)} />
                    {playing && (
                      <PlayingOverlay sides={[picture(0), picture(1)]} progress={progress} />
                    )}
                  </>
                )
              }
            >
              {Renderer !== undefined && shownFrame !== undefined ? (
                <Renderer
                  frame={shownFrame}
                  interactive={playable && frame !== undefined}
                  onAction={onAction}
                  showCoordinates={coordinates}
                  edge={
                    over && chanceOn && chance !== undefined ? (
                      <ChanceBar
                        chance={chance(shownFrame)}
                        bottom={bottom}
                        names={seatNamesFor(gameId)}
                      />
                    ) : null
                  }
                />
              ) : undefined}
            </BoardSlot>
          </div>
          {strip(bottom)}
        </section>

        <aside className="side side-right">
          {/* Off phones: the panel's two tabs. On a phone the bar's Options opens the menu. */}
          <div className="panel-tabs" role="tablist" aria-label="Panel">
            {(['play', 'options'] as const).map((tab) => (
              <button
                key={tab}
                type="button"
                role="tab"
                aria-selected={panelTab === tab}
                onClick={() => setPanelTab(tab)}
              >
                {tab === 'play' ? 'Play' : 'Options'}
              </button>
            ))}
            {/* Its room is kept, so nothing moves when the game comes. */}
            {ownEntry(turnCounters, gameId) !== undefined && (
              <span className="turn-line" role="presentation">
                {counter !== null && `Turn ${counter.replace('/', ' of ')}`}
              </span>
            )}
          </div>
          <div className="side side-left" id={menuId}>
            {/* The phone's menu holds the table's buttons too: there, the table shows none. */}
            {menuOpen && session !== null && (
              <section className="panel menu-controls" aria-label="Game">
                <Controls
                  sessionId={session.id}
                  showPlayControls={mode !== 'bots' && !over}
                  takebackTo={controls.takebackTo}
                  resignSeat={controls.resignSeat}
                  canSave={!playing && session.turns.length > 0}
                  saved={inHistory}
                  onTakeback={() => {
                    setMenuAt(null);
                    takeback();
                  }}
                  onResign={resign}
                  onSave={() => void save()}
                  onExport={() => void exportFile()}
                />
              </section>
            )}
            <InfoCard
              game={game}
              gameId={gameId}
              session={shownSession}
              replay={replay}
              move={session === null ? null : moveBeingPlayed(session)}
              clock={clock}
              problem={gameMissing ? problem : null}
            />
            <section className="panel new-game" aria-label="New game">
              <button
                className="btn primary"
                type="button"
                disabled={game === null}
                onClick={() => openMenu(lastMode)}
              >
                New game
              </button>
            </section>
            <section className="panel toggles" aria-label="Board settings">
              <span className="label">Board</span>
              <label className="switch">
                Show coordinates
                <input
                  type="checkbox"
                  checked={coordinates}
                  onChange={(event) => setCoordinates(event.target.checked)}
                />
              </label>
              {chance !== undefined && (
                <label className="switch">
                  Evaluation bar after a game
                  <input
                    type="checkbox"
                    checked={chanceOn}
                    onChange={(event) => {
                      setChanceOn(event.target.checked);
                    }}
                  />
                </label>
              )}
              <p className="hint">
                {over
                  ? 'Keys: ← → step, Home/End jump, Space plays.'
                  : 'Keys: ← → step, Home/End jump.'}
              </p>
            </section>
          </div>
          {turnPanel}
          <section className="panel table">
            <MoveList
              gameId={gameId}
              session={shownSession}
              problem={problem}
              lost={session !== null && error !== null}
              shownTurn={shownTurn}
              atLatest={atLatest}
              detail={detail}
              endText={replay && ((text) => endOf(replay.model, text))}
              active={active}
              onPick={pickTurn}
            />
            {session?.status === 'failed' && (
              <div className="failed-actions">
                <button
                  type="button"
                  className="btn primary"
                  disabled={pending}
                  onClick={() =>
                    void run((current) => postTakeback(current.id, current.turns.length))
                  }
                >
                  Try again
                </button>
                <button type="button" className="btn" onClick={() => openMenu(mode ?? lastMode)}>
                  New game
                </button>
              </div>
            )}
            {session !== null && (
              <Controls
                sessionId={session.id}
                showPlayControls={mode !== 'bots' && !over}
                takebackTo={controls.takebackTo}
                resignSeat={controls.resignSeat}
                canSave={!playing && session.turns.length > 0}
                saved={inHistory}
                onTakeback={takeback}
                onResign={resign}
                onSave={() => void save()}
                onExport={() => void exportFile()}
              />
            )}
            {over && mode !== null && (
              <EndBlock
                disabled={pending || starting}
                onRematch={replay === undefined ? () => void rematch() : undefined}
                swaps={mode === 'computer'}
                onNewGame={() => openMenu(mode)}
                link={
                  replay?.back ??
                  (game?.analysis === true
                    ? {
                        label: 'Analysis board',
                        onOpen: () => noteLookedAt(shownSession.id, playback.cursor),
                        hash: routeHash({
                          page: 'game',
                          gameId,
                          tab: 'analysis',
                          board: { kind: 'session', id: shownSession.id },
                        }),
                      }
                    : undefined)
                }
              />
            )}
          </section>
          {over ? (
            <PlaybackBar
              cursor={playback.cursor}
              last={latest}
              caption={captionOf(timeline, playback.cursor, {
                gameId,
                turns: shownSession.turns,
                openingTurns: shownSession.opening_turns,
              })}
              byAction={timeline.byAction}
              playing={playback.playing}
              speed={playback.speed}
              onGoto={playback.goto}
              onToggle={playback.toggle}
              onSpeed={playback.setSpeed}
            />
          ) : (
            <div className="playback" data-testid="playback-slot" hidden />
          )}
        </aside>
        {/* On a phone the game's turn counter sits at the right end of the top bar. */}
        {counter !== null && (
          <span className="phone-turn">
            <span className="visually-hidden">Turn </span>
            {counter}
          </span>
        )}
        {/* On a phone: the bar along the bottom of the screen, with the menu (Options), the steps back
            and forward and Takeback, each an icon over its name. End turn, or the playback of a
            finished game, is in the same bar, right of them. */}
        <div className="phone-bar">
          <button
            type="button"
            className="btn"
            aria-expanded={menuOpen}
            aria-controls={menuId}
            onClick={toggleMenu}
          >
            <OptionsIcon />
            <small>Options</small>
          </button>
          {!over && (
            <>
              <button
                type="button"
                className="btn"
                aria-label="Step back"
                disabled={latest < 1 || shown <= 0}
                onClick={() => step('ArrowLeft')}
              >
                <BackIcon />
                <small>Back</small>
              </button>
              <button
                type="button"
                className="btn"
                aria-label="Step forward"
                disabled={atLatest}
                onClick={() => step('ArrowRight')}
              >
                <ForwardIcon />
                <small>Forward</small>
              </button>
              {mode !== null && mode !== 'bots' && (
                <TakebackButton
                  variant="bar"
                  disabled={controls.takebackTo === null}
                  onTakeback={takeback}
                />
              )}
            </>
          )}
          {takesTurns && shownSession?.status === 'bot_thinking' && (
            <span className="phone-status">Thinking…</span>
          )}
        </div>
        {menuOpen && (
          <div className="menu-backdrop" aria-hidden="true" onClick={() => setMenuAt(null)} />
        )}
      </main>
      {active && replay === undefined && (
        <Announcer gameId={gameId} session={shownSession} detail={detail} />
      )}
      <Toast text={active ? toast.text : null} />
      {active && dialogMode !== null && game !== null && (
        <SetupDialog
          initialMode={dialogMode}
          onModeChange={setLastMode}
          releases={game.releases}
          baselines={game.baselines}
          humanPlay={game.human_play}
          seatNames={seatNamesFor(gameId)}
          game={gameId}
          onStart={start}
          onClose={closeDialog}
          endsRunningGame={gameInProgress}
        />
      )}
    </>
  );
  if (active && gone !== null) {
    return (
      <StatusPanel text={error?.message ?? ''} alert>
        <a
          className="btn primary"
          href={routeHash({ page: 'game', gameId, tab: 'play', sessionId: null })}
        >
          New game
        </a>
        <a
          className="back-link"
          href={routeHash({ page: 'game', gameId, tab: 'history', set: 'mine' })}
        >
          History
        </a>
      </StatusPanel>
    );
  }
  if (free === undefined) return page;
  return (
    <free.Provider
      sessionId={shownSession?.id ?? null}
      seat={shownSession?.status === 'waiting_human' && humanSeat !== undefined ? humanSeat : null}
      frame={latestFrame}
      turnKey={String(shownSession?.turns.length ?? 0)}
      editable={playable && frame !== undefined}
      keys={active && dialogMode === null}
      botThinking={shownSession?.status === 'bot_thinking'}
      onSend={sendAnswer}
    >
      {page}
    </free.Provider>
  );
}
