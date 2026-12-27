/* The analysis behind the evaluation bar of a game whose frames have no chances of winning: one
   analysis per position, one at a time (ADR 0032, decision 5: 50,000 iterations, seed "1"), the
   position on screen first, then the others in order. What is computed is kept in memory for the
   game, so that returning to it computes nothing. */

import {
  getAnalysis,
  startAnalysis,
  stopAnalysis,
  type Answer,
  type AnalysisRequest,
  type AnalysisState,
} from './api';

/** The three routes of the analysis, as the page calls them (a fake one stands in for tests). */
export interface EngineApi {
  start: (body: AnalysisRequest & { game: string }) => Promise<string>;
  get: (id: string) => Promise<AnalysisState>;
  stop: (id: string) => Promise<void>;
}

export const engineApi: EngineApi = { start: startAnalysis, get: getAnalysis, stop: stopAnalysis };

/** Iterations for each position. */
export const CHANCE_ITERATIONS = 50_000;
/** How long to wait between two reads of the analysis of one position. */
export const CHANCE_POLL_MS = 80;
/** The program takes at most this many moves in a request. */
export const MAX_REQUEST_MOVES = 200;

/** The first seat's chance after each frame, from the first; null for a frame not computed yet. */
export type ChanceValues = (number | null)[];

export interface Computed {
  key: string;
  values: ChanceValues;
}

/**
 * The moves of the request for each frame: frame `i` shows the turns up to `openingTurns + i`, so
 * those turns, openings included, each as the acting answer's lines joined by "\n". Null when a
 * position cannot be asked: a turn that has not exactly one answer (the protocol is for games where
 * one seat acts at a time), or more moves than the program takes.
 */
export function requestsOf(
  turns: Answer[][],
  openingTurns: number,
  frames: number,
): string[][] | null {
  const last = openingTurns + frames - 1;
  if (frames < 1 || last > turns.length || last > MAX_REQUEST_MOVES) return null;
  const moves: string[] = [];
  for (const turn of turns.slice(0, last)) {
    const answer = turn.length === 1 ? turn[0] : undefined;
    if (answer === undefined) return null;
    moves.push(answer.lines.join('\n'));
  }
  return Array.from({ length: frames }, (_, frame) => moves.slice(0, openingTurns + frame));
}

/** The request for one position. */
export function chanceRequest(game: string, moves: string[]): AnalysisRequest & { game: string } {
  return {
    game,
    moves,
    iterations: CHANCE_ITERATIONS,
    report_every: CHANCE_ITERATIONS,
    seed: '1',
  };
}

/** The first seat's chance in a report's `[win, draw, loss]`, a draw counting half; else null. */
export function chanceOf(wdl: unknown): number | null {
  if (!Array.isArray(wdl) || wdl.length !== 3) return null;
  const [first, draw, second] = wdl as unknown[];
  if (![first, draw, second].every((n) => typeof n === 'number' && Number.isFinite(n))) return null;
  return Math.min(1, Math.max(0, (first as number) + (draw as number) / 2));
}

const CACHE_LIMIT = 40;
const cache = new Map<string, ChanceValues>();

/** Forgets every computed value (for tests). */
export function clearChanceCache(): void {
  cache.clear();
}

/** What is known of a game: `count` values. */
export function cachedChances(key: string, count: number): ChanceValues {
  const known = cache.get(key);
  if (known === undefined || known.length !== count) return Array<number | null>(count).fill(null);
  return known.slice();
}

function remember(key: string, values: ChanceValues): void {
  cache.delete(key);
  cache.set(key, values.slice());
  while (cache.size > CACHE_LIMIT) {
    const oldest = cache.keys().next();
    if (oldest.done) break;
    cache.delete(oldest.value);
  }
}

const ignore = (): void => undefined;
const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

/** Computes a game's chances in the background, one analysis at a time. */
export class ChanceRunner {
  private generation = 0;
  private id: string | null = null;
  /** The frame on screen. */
  private wanted = 0;

  private readonly api: EngineApi;
  private readonly onChange: (computed: Computed) => void;

  constructor(api: EngineApi, onChange: (computed: Computed) => void) {
    this.api = api;
    this.onChange = onChange;
  }

  /** The frame on screen: asked next when it is not known, once the analysis in flight ends. */
  want(frame: number): void {
    this.wanted = frame;
  }

  /**
   * Starts (or goes on with) the game `key`: `requests[i]` are the moves of frame `i`. What the
   * cache holds is shown at once and not computed again.
   */
  start(key: string, game: string, requests: string[][]): void {
    this.stop();
    const generation = this.generation;
    const values = cachedChances(key, requests.length);
    this.onChange({ key, values: values.slice() });
    void this.fill(generation, key, game, requests, values);
  }

  /** Stops the analysis that runs; the values stay in the cache. */
  stop(): void {
    this.generation += 1;
    const id = this.id;
    this.id = null;
    if (id !== null) this.api.stop(id).catch(ignore);
  }

  private async fill(
    generation: number,
    key: string,
    game: string,
    requests: string[][],
    values: ChanceValues,
  ): Promise<void> {
    try {
      for (;;) {
        const frame = values[this.wanted] === null ? this.wanted : values.indexOf(null);
        const moves = requests[frame];
        if (moves === undefined) return;
        const chance = await this.analyseWithRetry(generation, chanceRequest(game, moves));
        if (chance === null || generation !== this.generation) return;
        values[frame] = chance;
        remember(key, values);
        this.onChange({ key, values: values.slice() });
      }
    } catch {
      // It stops quietly: the bar says nothing of what is not known.
    }
  }

  /**
   * `analyse`, and once more when it fails (an analysis the server dropped, a network blip): a
   * second failure for the same position ends the run.
   */
  private async analyseWithRetry(
    generation: number,
    request: AnalysisRequest & { game: string },
  ): Promise<number | null> {
    try {
      return await this.analyse(generation, request);
    } catch {
      if (generation !== this.generation) return null;
      const failed = this.id;
      this.id = null;
      if (failed !== null) this.api.stop(failed).catch(ignore);
      return await this.analyse(generation, request);
    }
  }

  /** The first seat's chance in one position, or null when this run was stopped meanwhile. */
  private async analyse(
    generation: number,
    request: AnalysisRequest & { game: string },
  ): Promise<number | null> {
    const id = await this.api.start(request);
    if (generation !== this.generation) {
      this.api.stop(id).catch(ignore);
      return null;
    }
    this.id = id;
    for (;;) {
      const state = await this.api.get(id);
      if (generation !== this.generation) return null;
      if (state.status === 'error') {
        // Its slot is freed before the error is dealt with.
        this.id = null;
        this.api.stop(id).catch(ignore);
        throw new Error(state.error ?? 'The analysis failed.');
      }
      if (state.status === 'done' || state.report?.done === true) {
        this.id = null;
        this.api.stop(id).catch(ignore);
        const chance = chanceOf(state.report?.wdl);
        if (chance === null) throw new Error('The analysis gave no result.');
        return chance;
      }
      await sleep(CHANCE_POLL_MS);
      if (generation !== this.generation) return null;
    }
  }
}
