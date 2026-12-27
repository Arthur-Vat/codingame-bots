// The server's analysis routes, mocked: what the front end asks, and what it is told. Each analysis
// is answered done at the first read, unless the test holds or fails it.

import type { Page, Route } from '@playwright/test';

export interface AnalysisBody {
  game: string;
  moves: string[];
  iterations: number;
  report_every: number;
  seed: string;
}

export interface MockedAnalysis {
  /** Every request, in order. */
  posts: AnalysisBody[];
  /** The ids stopped with DELETE, in order. */
  deletes: string[];
  /** The most analyses that were alive at once (started, not yet stopped). */
  maxLive: number;
  /** While true, the analyses answer "running". */
  hold: boolean;
}

interface Options {
  /** X's win chance of a position with `n` moves. */
  chance?: (moves: number) => number;
  /** Every analysis is unknown to the server when read. */
  fail?: boolean;
}

export async function mockAnalysis(page: Page, options: Options = {}): Promise<MockedAnalysis> {
  const bodies = new Map<string, AnalysisBody>();
  const mock: MockedAnalysis = { posts: [], deletes: [], maxLive: 0, hold: false };
  await page.route(/\/api\/analysis(\/|$)/, async (route: Route) => {
    const request = route.request();
    const id = decodeURIComponent(new URL(request.url()).pathname.split('/')[3] ?? '');
    if (request.method() === 'POST') {
      const body = request.postDataJSON() as AnalysisBody;
      mock.posts.push(body);
      const created = `m${mock.posts.length}`;
      bodies.set(created, body);
      mock.maxLive = Math.max(mock.maxLive, bodies.size - mock.deletes.length);
      await route.fulfill({ json: { id: created } });
    } else if (request.method() === 'DELETE') {
      mock.deletes.push(id);
      await route.fulfill({ json: { deleted: true } });
    } else {
      const body = bodies.get(id);
      if (body === undefined || options.fail === true) {
        await route.fulfill({ status: 404, json: { error: 'unknown analysis' } });
        return;
      }
      if (mock.hold) {
        await route.fulfill({ json: { status: 'running', report: null, error: null } });
        return;
      }
      const x = options.chance?.(body.moves.length) ?? 0.5;
      const report = { wdl: [x, 0, 1 - x], done: true, stop: 'iterations' };
      await route.fulfill({ json: { status: 'done', report, error: null } });
    }
  });
  return mock;
}
