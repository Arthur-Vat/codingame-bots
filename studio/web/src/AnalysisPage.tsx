import { useEffect, useEffectEvent, useMemo, useRef, useState, type ReactNode } from 'react';
import {
  getHistoryRecordText,
  getRecordText,
  postHistoryText,
  postView,
  saveSession,
  type GameSummary,
} from './api';
import { heatShares, requestMoves, selectLines } from './analysisView';
import {
  readEngineOn,
  readHeat,
  readLines,
  writeEngineOn,
  writeHeat,
  writeLines,
  type LineCount,
} from './analysisSettings';
import {
  exportName,
  formatDate,
  lastFrame,
  type AnalysisModel,
  type AnalysisPlayer,
} from './analysis';
import { arenaRecordText } from './arena';
import { BoardSlot } from './BoardSlot';
import { downloadText, errorMessage, takesSpace, typesText } from './browser';
import {
  actionTextFor,
  emptyFrameFor,
  hasActionTexts,
  moveCellFor,
  renderers,
  resultDetailFor,
  seatNamesFor,
} from './games/registry';
import { EnginePanel } from './EnginePanel';
import { EvalBar } from './EvalBar';
import { EvalChart } from './EvalChart';
import { EndBlock, Result, Row, useKeepInView } from './GameTable';
import { boardName } from './labels';
import { lookedAt } from './lookedAt';
import { MoveText, moveTitle } from './MoveText';
import { PlayerName } from './PlayerName';
import { SeatMark } from './Marks';
import { recallFile } from './loadedFiles';
import { frameAfterTurn, timeUsed, turnOfFrame } from './play';
import { PlaybackBar } from './PlaybackBar';
import { routeHash, type AnalysisKind } from './route';
import { formatSpent } from './clock';
import { moveRows, resultText, seatMark } from './sessionView';
import { captionOf, frameOfPosition, lastPosition, positionOfFrame, timelineOf } from './timeline';
import { Toast, useToast } from './Toast';
import { Redirect, StatusPanel } from './Panels';
import { usePlayback } from './usePlayback';
import { useAnalysis } from './useAnalysis';
import { useEngine } from './useEngine';
import {
  fetchVariation,
  planPath,
  shownFrame,
  shownMoves,
  stripTokens,
  variationKey,
  withCursor,
  type Branch,
  type Plan,
  type Variation,
} from './variation';

/** One player's strip: mark, name, how it played, and the time its answers took. */
function AnalysisStrip({ model, seat }: { model: AnalysisModel; seat: number }) {
  const names = seatNamesFor(model.game);
  const player: AnalysisPlayer | undefined = model.players[seat];
  const spent = timeUsed(model, seat);
  return (
    <div className="player" data-testid={`player-${seat}`}>
      <div className="who">
        <SeatMark seat={seat} className="chip" game={model.game} />
        <PlayerName name={player?.name ?? `Player ${seat + 1}`} />
        <small>{seatMark(seat, names)}</small>
      </div>
      {player?.kind === 'bot' && (
        <span className="clock spent" title="Time the bot used">
          {formatSpent(spent)}
        </span>
      )}
    </div>
  );
}

function playerLine(player: AnalysisPlayer): string {
  return player.settings === null ? player.name : `${player.name}, ${player.settings}`;
}

function InfoCard({
  model,
  title,
  resultLine,
}: {
  model: AnalysisModel;
  title: string;
  resultLine: string;
}) {
  const names = seatNamesFor(model.game);
  return (
    <section className="panel info">
      <h3>{title}</h3>
      <dl>
        <Row term="Source" value={model.source} />
        <Row term="Date" value={formatDate(model.unixTime)} />
        <Row term="Seed" value={String(model.seed)} />
        <Row term={names[0]} value={playerLine(model.players[0])} />
        <Row term={names[1]} value={playerLine(model.players[1])} />
        <Row term="Result" value={resultLine} />
      </dl>
    </section>
  );
}

function AnalysisMoves({
  model,
  shownTurn,
  atLatest,
  headline,
  detail,
  onPick,
}: {
  model: AnalysisModel;
  shownTurn: number;
  atLatest: boolean;
  headline: string;
  detail: string;
  onPick: (turn: number) => void;
}) {
  const list = useKeepInView(shownTurn, model.turns.length, true, atLatest);
  const cell = (move: { turn: number; text: string }) => (
    <button
      type="button"
      className={move.turn === shownTurn ? 'cur' : undefined}
      aria-current={move.turn === shownTurn ? 'true' : undefined}
      title={moveTitle(model.game, move.text)}
      onClick={() => onPick(move.turn)}
    >
      <MoveText gameId={model.game} text={move.text} />
    </button>
  );
  return (
    <div className="moves" aria-label="Moves" ref={list}>
      {moveRows(model.turns).map((row) => (
        <MoveRow key={row.number} number={row.number}>
          {cell(row.moves[0])}
          {row.moves[1] === null ? <span /> : cell(row.moves[1])}
        </MoveRow>
      ))}
      <Result headline={headline} detail={detail} />
    </div>
  );
}

/** The side line on the board: its moves, the one at the cursor marked, and the way back to the game. */
function SideLine({
  model,
  variation,
  onGoto,
  onBack,
}: {
  model: AnalysisModel;
  variation: Variation;
  onGoto: (cursor: number) => void;
  onBack: () => void;
}) {
  const list = useKeepInView(variation.cursor, variation.moves.length, false, false);
  return (
    <div className="sideline" role="group" aria-label="Side line" data-testid="side-line">
      <div className="sideline-moves" ref={list}>
        {stripTokens(model, variation).map((token, at) =>
          token.kind === 'number' ? (
            <span key={at} className="n">
              {token.text}
            </span>
          ) : (
            <button
              key={at}
              type="button"
              className={token.index + 1 === variation.cursor ? 'cur' : undefined}
              aria-current={token.index + 1 === variation.cursor ? 'true' : undefined}
              onClick={() => onGoto(token.index + 1)}
            >
              {token.text}
            </button>
          ),
        )}
      </div>
      <button type="button" className="sideline-back" onClick={onBack}>
        Back to the game
      </button>
    </div>
  );
}

function MoveRow({ number, children }: { number: number; children: ReactNode }) {
  return (
    <>
      <span className="n">{number}</span>
      {children}
    </>
  );
}

/**
 * The text of the record to save or export, whatever the game came from: as the server or the page
 * has it, byte for byte (a number beyond 2^53, a seed, would change if it were parsed and written
 * again).
 */
async function recordTextOf(model: AnalysisModel): Promise<string> {
  if (model.kind === 'saved') return getHistoryRecordText(model.id);
  if (model.kind === 'session') return getRecordText(model.id);
  if (model.kind === 'arena') return arenaRecordText(model.id);
  const file = recallFile(model.id);
  if (file === null) throw new Error('This file is no longer loaded.');
  return file.text;
}

/** Where the way back leads, and what it says. */
export interface BackLink {
  hash: string;
  label: string;
}

/** What a game just played offers from the analysis board; it acts through the Play tab. */
export interface AfterActions {
  onRematch: () => void;
  onNewGame: () => void;
}

function Back({ back }: { back: BackLink }) {
  return (
    <a className="back-link" href={back.hash}>
      {back.label}
    </a>
  );
}

function AnalysisScreen({
  model,
  game,
  back,
  actions,
}: {
  model: AnalysisModel;
  /** The game's entry in the server's list (null until it is loaded): its releases and whether it has analysis. */
  game: GameSummary | null;
  back: BackLink;
  actions: AfterActions | null;
}) {
  const toast = useToast();
  const [coordinates, setCoordinates] = useState(false);
  const [engineOn, setEngineOn] = useState(readEngineOn);
  const [heatOn, setHeatOn] = useState(readHeat);
  const [lineCount, setLineCount] = useState<LineCount>(readLines);
  // The first move of the line the pointer is over.
  const [hovered, setHovered] = useState<string | null>(null);
  const [savedHere, setSavedHere] = useState(false);
  // The side line being explored (one at a time), and the ticket of the request for the frames of
  // the next one while it is on its way. An answer whose ticket is no longer the newest is dropped.
  const [variation, setVariation] = useState<Variation | null>(null);
  const [ticket, setTicket] = useState<number | null>(null);
  const newest = useRef(0);
  const flying = useRef(false);
  useEffect(
    () => () => {
      newest.current += 1;
    },
    [],
  );
  const pending = ticket !== null;
  // The board steps over the timeline's positions; the engine, the chart, the side lines and the
  // move list count the frames.
  const timeline = useMemo(() => timelineOf(model.game, model.frames), [model]);
  const last = lastPosition(timeline);
  // The board opens on the first position, or, after a game of this page, on the one looked at. In
  // a side line, or while one is asked for, the keys are the page's own.
  const start = model.kind === 'session' ? Math.min(lookedAt(model.id), last) : 0;
  const playback = usePlayback(last, start, `${model.kind}/${model.id}`, {
    active: true,
    keys: variation === null && !pending,
  });
  const cursor = playback.cursor;
  const cursorFrame = useMemo(() => frameOfPosition(timeline, cursor), [timeline, cursor]);

  // What is asked of the engine: the position on the board, the game's or the side line's.
  // The same array for as long as the position is the same (the game's cursor does not matter in a
  // side line, and a side line at its start is the game's frame it branches from), so that the
  // engine keeps its analysis, its time and its report.
  const wanted =
    variation === null ? requestMoves(model, cursorFrame) : shownMoves(model, variation);
  const position = JSON.stringify(wanted);
  const moves = useMemo(() => JSON.parse(position) as string[] | null, [position]);
  const sideLines =
    renderers[model.game] !== undefined && hasActionTexts(model.game) && moves !== null;

  const available = game?.analysis === true;
  const engine = useEngine(model, moves, available, engineOn);
  const report = engine.live.report;
  const shownLines = useMemo(() => selectLines(report, lineCount), [report, lineCount]);
  const heat = useMemo(
    () =>
      available && engineOn && heatOn
        ? heatShares(report, (text) => moveCellFor(model.game, text))
        : null,
    [available, engineOn, heatOn, report, model.game],
  );
  // A line that is no longer shown outlines nothing, whatever the pointer did.
  const highlight =
    hovered !== null && shownLines.some((line) => line.move === hovered)
      ? (moveCellFor(model.game, hovered)?.at ?? null)
      : null;
  const release = game?.releases[0];
  const engineName = release === undefined ? 'Engine' : `${release} engine`;

  const Renderer = renderers[model.game];
  const frame =
    (variation === null ? timeline.positions[cursor]?.frame : shownFrame(model, variation)) ??
    emptyFrameFor(model.game);
  const finalFrame = model.frames[lastFrame(model)];
  const detail =
    model.result.end.kind === 'finished' && finalFrame !== undefined
      ? resultDetailFor(model.game, finalFrame)
      : null;
  const text = resultText(model.result, model.players, detail, seatNamesFor(model.game));
  const endDetail = model.hiddenTurns > 0 ? `${text.detail}, not shown` : text.detail;
  const resultLine = `${text.headline}${endDetail ? `, ${endDetail}` : ''}`;

  // No move of the game is current while a side line is on the board.
  const shownTurn = variation === null ? turnOfFrame(cursorFrame, model.openingTurns) : -1;
  const saved = model.saved || savedHere;

  /** Drops the request for a side line that is on its way, if any: its answer is ignored. */
  const cancel = () => {
    newest.current += 1;
    flying.current = false;
    setTicket(null);
  };
  /** Back to the game, on a position of it: the side line is discarded. */
  const showPosition = (position: number) => {
    cancel();
    // Leaving a side line never resumes the game's playback.
    if (variation !== null && playback.playing) playback.toggle();
    setVariation(null);
    playback.goto(position);
  };
  /** The same on a frame, at the end of its turn. */
  const showFrame = (frame: number) => showPosition(positionOfFrame(timeline, frame));
  /** A cursor of the side line. */
  const showCursor = (to: number) => {
    cancel();
    if (variation !== null) setVariation(withCursor(variation, to));
  };
  /** Asks the rules for the frames of a side line; the board changes when they come. */
  const branchTo = (branch: Branch) => {
    if (flying.current) return;
    flying.current = true;
    const mine = ++newest.current;
    setTicket(mine);
    // A side line is not played along: the game's playback stops.
    if (playback.playing) playback.toggle();
    fetchVariation(model, branch, postView).then(
      (next) => {
        if (newest.current !== mine) return;
        flying.current = false;
        setTicket(null);
        setVariation(next);
      },
      (failure: unknown) => {
        if (newest.current !== mine) return;
        flying.current = false;
        setTicket(null);
        toast.show(errorMessage(failure));
      },
    );
  };
  const follow = (plan: Plan) => {
    switch (plan.kind) {
      case 'ignored':
        return;
      case 'refused':
        toast.show(plan.message);
        return;
      case 'frame':
        playback.goto(positionOfFrame(timeline, plan.frame));
        return;
      case 'cursor':
        if (variation !== null) setVariation(withCursor(variation, plan.cursor));
        return;
      case 'branch':
        branchTo(plan.branch);
        return;
    }
  };
  /** Plays moves on the board: one from a click on a cell, or a whole engine line. */
  const play = (path: string[]) => {
    if (!sideLines || pending) return;
    follow(planPath(model, { frame: cursorFrame, variation }, path));
  };

  // Keys of a side line: ← → Home End step through it, Escape leaves it; Space does nothing. The
  // game's own keys are usePlayback's, off meanwhile.
  const onKey = useEffectEvent((event: KeyboardEvent) => {
    if (typesText(event.target)) return;
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.key === 'Escape') {
      // A dialog (the setup menu) closes on Escape; the side line stays.
      if (document.querySelector('[role="dialog"]') !== null) return;
      if (variation === null && !pending) return;
      event.preventDefault();
      if (variation === null) showPosition(cursor);
      else showFrame(variation.from);
      return;
    }
    if (variation === null || pending) return;
    const action = variationKey(event.key, variation);
    if (action === undefined) return;
    if (action !== 'toggle' || !takesSpace(event.target)) event.preventDefault();
    if (action !== 'toggle') showCursor(action);
  });
  useEffect(() => {
    const down = (event: KeyboardEvent) => onKey(event);
    window.addEventListener('keydown', down);
    return () => window.removeEventListener('keydown', down);
  }, []);

  const save = async () => {
    try {
      // Any other game is saved as the text it came in (an arena game as it was published).
      const { duplicate } =
        model.kind === 'session'
          ? await saveSession(model.id)
          : await postHistoryText(await recordTextOf(model));
      setSavedHere(true);
      toast.show(duplicate ? 'Already in your history' : 'Saved to your history');
    } catch (failure) {
      toast.show(errorMessage(failure));
    }
  };
  const exportFile = async () => {
    try {
      downloadText(exportName(model), await recordTextOf(model));
    } catch (failure) {
      toast.show(errorMessage(failure));
    }
  };

  return (
    <>
      <main className="wrap game">
        <aside className="side side-left">
          <Back back={back} />
          <InfoCard model={model} title={boardName(game)} resultLine={resultLine} />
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
            {available && (
              <label className="switch">
                Heatmap of best moves
                <input
                  type="checkbox"
                  checked={heatOn}
                  disabled={!engineOn}
                  onChange={(event) => {
                    setHeatOn(event.target.checked);
                    writeHeat(event.target.checked);
                  }}
                />
              </label>
            )}
            <p className="hint">Keys: ← → step, Home/End jump, Space plays.</p>
          </section>
        </aside>

        <section className="board-col">
          <div className="board-row">
            <BoardSlot
              showCoordinates={coordinates}
              label={`${model.game} board`}
              bare={Renderer !== undefined}
            >
              {Renderer !== undefined && frame !== undefined ? (
                <Renderer
                  frame={frame}
                  interactive={sideLines && !pending}
                  onAction={(action) => {
                    const text = actionTextFor(model.game, action);
                    if (text !== null) play([text]);
                  }}
                  showCoordinates={coordinates}
                  heat={heat}
                  highlight={highlight}
                />
              ) : undefined}
            </BoardSlot>
            <EvalBar report={available && engineOn ? report : null} />
          </div>
          <PlaybackBar
            cursor={variation === null ? cursor : variation.cursor}
            last={variation === null ? last : variation.moves.length}
            caption={
              variation === null
                ? captionOf(timeline, cursor, {
                    gameId: model.game,
                    turns: model.turns,
                    openingTurns: model.openingTurns,
                  })
                : `Side line · move ${variation.cursor} of ${variation.moves.length}`
            }
            byAction={variation === null && timeline.byAction}
            playing={variation === null && playback.playing}
            canPlay={variation === null && !pending}
            speed={playback.speed}
            onGoto={variation === null ? showPosition : showCursor}
            onToggle={playback.toggle}
            onSpeed={playback.setSpeed}
          />
          {engine.chart !== null && (
            <div className="chart-row">
              <EvalChart
                values={engine.chart.values}
                side={seatNamesFor(model.game)[0]}
                cursor={variation === null ? cursorFrame : variation.from}
                onGoto={showFrame}
              />
            </div>
          )}
        </section>

        <aside className="side side-right">
          {available && (
            <EnginePanel
              name={engineName}
              on={engineOn}
              onToggle={(on) => {
                setEngineOn(on);
                writeEngineOn(on);
              }}
              live={engine.live}
              chartProblem={engine.chart?.error ?? null}
              lines={lineCount}
              onLines={(count) => {
                setLineCount(count);
                writeLines(count);
              }}
              ply={
                model.openingTurns +
                (variation === null ? cursorFrame : variation.from + variation.cursor)
              }
              onHover={setHovered}
              onPick={
                sideLines
                  ? (line) => {
                      setHovered(null);
                      play(line);
                    }
                  : null
              }
              pickDisabled={pending}
              onKeep={engine.keep}
            />
          )}
          <section className="panel table">
            <AnalysisStrip model={model} seat={1} />
            {variation !== null && (
              <SideLine
                model={model}
                variation={variation}
                onGoto={showCursor}
                onBack={() => showFrame(variation.from)}
              />
            )}
            <AnalysisMoves
              model={model}
              shownTurn={shownTurn}
              atLatest={variation === null && cursor >= last}
              headline={text.headline}
              detail={endDetail}
              onPick={(turn) => showFrame(frameAfterTurn(turn, model.openingTurns))}
            />
            <div className="controls">
              <button
                className="ctrl"
                type="button"
                disabled={saved || model.turns.length === 0}
                onClick={() => void save()}
              >
                {saved ? 'In your history' : 'Save to history'}
              </button>
              <button
                className="ctrl"
                type="button"
                disabled={model.turns.length === 0}
                onClick={() => void exportFile()}
              >
                Export file
              </button>
            </div>
            {actions !== null && (
              <EndBlock
                testId="analysis-actions"
                disabled={false}
                onRematch={actions.onRematch}
                onNewGame={actions.onNewGame}
              />
            )}
            <AnalysisStrip model={model} seat={0} />
          </section>
        </aside>
      </main>
      <Toast text={toast.text} />
    </>
  );
}

/** The game an analysis board route names, loaded; its page when the game is loaded. */
function AnalysisLoader({
  gameId,
  game,
  kind,
  id,
  back,
  actions,
}: {
  gameId: string;
  game: GameSummary | null;
  kind: AnalysisKind;
  id: string;
  back: BackLink;
  actions: AfterActions | null;
}) {
  const { model, error, playing } = useAnalysis(kind, id);
  if (model === null) {
    if (playing) {
      return (
        <StatusPanel text="This game is still being played.">
          <Back back={back} />
        </StatusPanel>
      );
    }
    return error === null ? (
      <StatusPanel text="Loading the game…" />
    ) : (
      <StatusPanel text={error} alert>
        <Back back={back} />
      </StatusPanel>
    );
  }
  // A hand-typed address with another game's id: the game belongs to its own game's page.
  if (model.game !== gameId) {
    return (
      <Redirect
        hash={routeHash({
          page: 'game',
          gameId: model.game,
          tab: 'analysis',
          board: { kind, id },
        })}
      />
    );
  }
  // A new game starts from its first frame, with its own playback.
  return (
    <AnalysisScreen
      key={`${model.kind}/${model.id}`}
      model={model}
      game={game}
      back={back}
      actions={actions}
    />
  );
}

/**
 * The analysis board of a game: a game of the history, a file or a game just played, with
 * playback, Save and Export. `back` leads to where the game came from; `actions` (Rematch and New
 * game) is given only for a game the Play tab still holds.
 */
export function AnalysisTab({
  gameId,
  game,
  board,
  back,
  actions,
}: {
  gameId: string;
  game: GameSummary | null;
  board: { kind: AnalysisKind; id: string };
  back: BackLink;
  actions: AfterActions | null;
}) {
  return (
    <AnalysisLoader
      gameId={gameId}
      game={game}
      kind={board.kind}
      id={board.id}
      back={back}
      actions={actions}
    />
  );
}
