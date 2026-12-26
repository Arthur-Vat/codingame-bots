import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FakeEngine } from './analysisFake';
import {
  cachedChances,
  CHANCE_ITERATIONS,
  chanceOf,
  chanceRequest,
  ChanceRunner,
  clearChanceCache,
  requestsOf,
  type Computed,
} from './chanceAnalysis';

beforeEach(() => {
  vi.useFakeTimers();
  clearChanceCache();
});

afterEach(() => {
  vi.useRealTimers();
});

/** Frame `i` of a game of `n` frames has `i` moves. */
const requests = (n: number) => Array.from({ length: n }, (_, i) => Array<string>(i).fill('4 4'));

/** An engine that answers each request done at its first read, with X's chance the number of moves over 10. */
function answering() {
  const engine = new FakeEngine();
  let open = 0;
  let most = 0;
  engine.onStart = (id, body) => {
    open++;
    most = Math.max(most, open);
    engine.finish(id, { wdl: [body.moves.length / 10, 0, 1 - body.moves.length / 10] });
  };
  const stop = engine.stop;
  engine.stop = async (id) => {
    open--;
    await stop(id);
  };
  return { engine, most: () => most };
}

function setup(engine: FakeEngine) {
  const seen: Computed[] = [];
  const runner = new ChanceRunner(engine, (state) => seen.push(state));
  return { runner, seen, last: () => seen[seen.length - 1]! };
}

describe('the analyses of the bar', () => {
  it('asks 50,000 iterations with seed 1 for each position', () => {
    expect(chanceRequest('uttt', ['4 4'])).toEqual({
      game: 'uttt',
      moves: ['4 4'],
      iterations: 50000,
      report_every: 50000,
      seed: '1',
    });
    expect(CHANCE_ITERATIONS).toBe(50000);
  });

  it('computes the frames in order, one analysis at a time, and fills the values', async () => {
    const { engine, most } = answering();
    const { runner, last } = setup(engine);
    runner.start('saved/g1', 'uttt', requests(4));
    expect(last().values).toEqual([null, null, null, null]);
    await vi.advanceTimersByTimeAsync(2000);
    expect(last()).toEqual({ key: 'saved/g1', values: [0, 0.1, 0.2, 0.3] });
    expect(engine.started.map((s) => s.body.moves.length)).toEqual([0, 1, 2, 3]);
    expect(engine.started.every((s) => s.body.iterations === 50000 && s.body.seed === '1')).toBe(
      true,
    );
    expect(most()).toBe(1);
    // Each analysis is freed once read.
    expect(engine.live).toEqual([]);
  });

  it('shows the values as they come', async () => {
    const { engine } = answering();
    const { runner, seen } = setup(engine);
    runner.start('k', 'uttt', requests(3));
    await vi.advanceTimersByTimeAsync(2000);
    expect(seen.map((s) => s.values.filter((v) => v !== null).length)).toEqual([0, 1, 2, 3]);
  });

  it('keeps what it computed: the same game again computes nothing', async () => {
    const { engine } = answering();
    const first = setup(engine);
    first.runner.start('saved/g1', 'uttt', requests(3));
    await vi.advanceTimersByTimeAsync(2000);
    expect(engine.started).toHaveLength(3);

    const again = setup(engine);
    again.runner.start('saved/g1', 'uttt', requests(3));
    expect(again.last().values).toEqual([0, 0.1, 0.2]);
    await vi.advanceTimersByTimeAsync(2000);
    expect(engine.started).toHaveLength(3);
    // Another game does not share it.
    const other = setup(engine);
    other.runner.start('saved/g2', 'uttt', requests(3));
    expect(other.last().values).toEqual([null, null, null]);
    other.runner.stop();
  });

  it('stops where it is, and goes on from there when started again', async () => {
    const engine = new FakeEngine();
    // Each analysis takes a while to finish.
    engine.onStart = (id, body) => {
      setTimeout(() => engine.finish(id, { wdl: [body.moves.length / 10, 0, 0] }), 300);
    };
    const { runner, last } = setup(engine);
    runner.start('k', 'uttt', requests(5));
    await vi.advanceTimersByTimeAsync(800);
    const done = last().values.filter((v) => v !== null).length;
    expect(done).toBeGreaterThan(0);
    expect(done).toBeLessThan(5);

    runner.stop();
    // What was running is stopped, and nothing more is asked.
    expect(engine.live).toEqual([]);
    const asked = engine.started.length;
    await vi.advanceTimersByTimeAsync(3000);
    expect(engine.started).toHaveLength(asked);
    expect(last().values.filter((v) => v !== null)).toHaveLength(done);
    expect(cachedChances('k', 5).filter((v) => v !== null)).toHaveLength(done);

    runner.start('k', 'uttt', requests(5));
    await vi.advanceTimersByTimeAsync(3000);
    expect(last().values.every((v) => v !== null)).toBe(true);
    // The first frames were not asked again.
    expect(engine.started.map((s) => s.body.moves.length).slice(asked)).toEqual(
      [...Array(5).keys()].slice(done),
    );
  });

  it('ignores a late answer of a run that was stopped', async () => {
    const engine = new FakeEngine();
    const { runner, last } = setup(engine);
    runner.start('k', 'uttt', requests(3));
    await vi.advanceTimersByTimeAsync(0);
    const id = engine.started[0]!.id;
    runner.stop();
    engine.finish(id, { wdl: [0.9, 0, 0.1] });
    await vi.advanceTimersByTimeAsync(1000);
    expect(last().values).toEqual([null, null, null]);
    expect(engine.stopped).toContain(id);
    expect(engine.started).toHaveLength(1);
  });

  it('stops a request that was still on its way when the run stopped', async () => {
    const engine = new FakeEngine();
    engine.hold = true;
    const { runner } = setup(engine);
    runner.start('k', 'uttt', requests(3));
    await vi.advanceTimersByTimeAsync(0);
    runner.stop();
    engine.hold = false;
    engine.release();
    await vi.advanceTimersByTimeAsync(1000);
    expect(engine.started).toHaveLength(1);
    expect(engine.live).toEqual([]);
    expect(engine.reads).toHaveLength(0);
  });

  it('tries a position that failed once more, and goes on when that works', async () => {
    const engine = new FakeEngine();
    let failed = false;
    engine.onStart = (id, body) => {
      if (body.moves.length === 1 && !failed) {
        failed = true;
        engine.set(id, { status: 'error', report: null, error: 'unknown analysis' });
      } else {
        engine.finish(id, { wdl: [0.5, 0, 0.5] });
      }
    };
    const { runner, last } = setup(engine);
    runner.start('k', 'uttt', requests(4));
    await vi.advanceTimersByTimeAsync(3000);
    expect(last()).toEqual({ key: 'k', values: [0.5, 0.5, 0.5, 0.5] });
    expect(engine.started.map((s) => s.body.moves.length)).toEqual([0, 1, 1, 2, 3]);
    expect(engine.live).toEqual([]);
  });

  it('stops quietly after a second failure of the same position, keeping the values', async () => {
    const engine = new FakeEngine();
    engine.onStart = (id, body) => {
      if (body.moves.length === 2) {
        engine.set(id, { status: 'error', report: null, error: 'move 2 is not legal' });
      } else {
        engine.finish(id, { wdl: [0.5, 0, 0.5] });
      }
    };
    const { runner, last } = setup(engine);
    runner.start('k', 'uttt', requests(5));
    await vi.advanceTimersByTimeAsync(3000);
    expect(last()).toEqual({ key: 'k', values: [0.5, 0.5, null, null, null] });
    // Frame 2 was asked twice, and nothing after it.
    expect(engine.started.map((s) => s.body.moves.length)).toEqual([0, 1, 2, 2]);
    expect(engine.live).toEqual([]);
    // Started again (the bar switched off and on), it goes on from the frame that failed.
    engine.onStart = (id) => engine.finish(id, { wdl: [0.1, 0, 0.9] });
    runner.start('k', 'uttt', requests(5));
    await vi.advanceTimersByTimeAsync(3000);
    expect(last()).toEqual({ key: 'k', values: [0.5, 0.5, 0.1, 0.1, 0.1] });
  });

  it('gives up quietly on a refused request', async () => {
    const engine = new FakeEngine();
    const start = vi.fn(async () => {
      throw new Error('too many analyses');
    });
    engine.start = start;
    const { runner, last } = setup(engine);
    runner.start('k', 'uttt', requests(3));
    await vi.advanceTimersByTimeAsync(100);
    expect(last().values).toEqual([null, null, null]);
    // Asked twice for the first position, then given up.
    expect(start).toHaveBeenCalledTimes(2);
  });

  it('waits for a running analysis, reading it until it is done', async () => {
    const engine = new FakeEngine();
    engine.onStart = (id) => engine.report(id, { iterations: 100 });
    const { runner, last } = setup(engine);
    runner.start('k', 'uttt', requests(2));
    await vi.advanceTimersByTimeAsync(500);
    expect(last().values).toEqual([null, null]);
    expect(engine.reads.length).toBeGreaterThan(2);
    engine.finish('a1', { wdl: [0.7, 0, 0.3] });
    engine.onStart = (id) => engine.finish(id, { wdl: [0.2, 0, 0.8] });
    await vi.advanceTimersByTimeAsync(500);
    expect(last().values).toEqual([0.7, 0.2]);
  });

  it('asks the frame on screen first, then the others in order', async () => {
    const { engine } = answering();
    const { runner, last } = setup(engine);
    runner.want(3);
    runner.start('k', 'uttt', requests(5));
    await vi.advanceTimersByTimeAsync(2000);
    expect(engine.started.map((s) => s.body.moves.length)).toEqual([3, 0, 1, 2, 4]);
    expect(last().values).toEqual([0, 0.1, 0.2, 0.3, 0.4]);
  });

  it('asks an unknown frame moved to next, once the analysis in flight ends', async () => {
    const engine = new FakeEngine();
    engine.onStart = (id) => engine.report(id, { iterations: 100 });
    const { runner } = setup(engine);
    runner.start('k', 'uttt', requests(6));
    await vi.advanceTimersByTimeAsync(200);
    runner.want(4);
    await vi.advanceTimersByTimeAsync(200);
    // The one in flight goes on.
    expect(engine.started.map((s) => s.body.moves.length)).toEqual([0]);
    expect(engine.stopped).toEqual([]);
    engine.onStart = (id) => engine.finish(id, { wdl: [0.5, 0, 0.5] });
    engine.finish('a1', { wdl: [0.5, 0, 0.5] });
    await vi.advanceTimersByTimeAsync(2000);
    expect(engine.started.map((s) => s.body.moves.length)).toEqual([0, 4, 1, 2, 3, 5]);
  });
});

describe('a position’s chance', () => {
  it('is the first seat’s wins, and half the draws', () => {
    expect(chanceOf([0.6, 0.1, 0.3])).toBeCloseTo(0.65);
    expect(chanceOf([1, 0, 0])).toBe(1);
    expect(chanceOf([0, 0, 1])).toBe(0);
    expect(chanceOf([0, 1, 0])).toBe(0.5);
    for (const bad of [undefined, null, [], [1, 0], [1, 0, NaN], ['1', 0, 0]]) {
      expect(chanceOf(bad), String(bad)).toBeNull();
    }
  });
});

describe('the requests of a game', () => {
  const turn = (line: string) => [{ seat: 0, lines: [line], ms: 1 }];
  const turns = ['4 4', '4 3', '3 1'].map(turn);

  it('are the turns up to each frame, openings included', () => {
    expect(requestsOf(turns, 1, 3)).toEqual([['4 4'], ['4 4', '4 3'], ['4 4', '4 3', '3 1']]);
    // A last turn that does not replay has no frame, and is not asked.
    expect(requestsOf(turns, 0, 3)).toEqual([[], ['4 4'], ['4 4', '4 3']]);
  });

  it('are none where a position cannot be asked', () => {
    expect(requestsOf(turns, 0, 0)).toBeNull();
    expect(requestsOf(turns, 0, 5)).toBeNull();
    expect(requestsOf([[...turn('1 1'), ...turn('2 2')]], 0, 2)).toBeNull();
    expect(
      requestsOf(
        Array.from({ length: 201 }, () => turn('1 1')),
        0,
        202,
      ),
    ).toBeNull();
  });
});
