import { expect, test, type Page } from '@playwright/test';
import { mockAnalysis } from './analysisMock';
import {
  answer,
  frame,
  gameFrames,
  gameTurns,
  mockGames,
  record,
  recordView,
  showOptions,
} from './fixtures';

// The evaluation bar of Ultimate Tic-Tac-Toe's game screen, filled by the analysis program, against
// the server's routes mocked by `mockAnalysis` (the real program runs in browser-engine.spec.ts).
// The saved game has four moves, X first.

const SAVED = 'uttt-1760000000-abcdef123456';
const REPLAY = `/#/game/uttt/analysis/saved/${SAVED}`;

async function mockSaved(page: Page, analysis = true) {
  await mockGames(page, analysis);
  await page.route(`**/api/history/${SAVED}/view`, (route) =>
    route.fulfill({ json: recordView() }),
  );
  await page.route(`**/api/history/${SAVED}`, (route) => route.fulfill({ json: record() }));
}

function session(patch: Record<string, unknown> = {}) {
  return {
    id: 'ab12',
    game: 'uttt',
    seed: 5,
    opening_plies: 0,
    seats: [
      { kind: 'human', name: 'Player 1' },
      { kind: 'human', name: 'Player 2' },
    ],
    status: 'over',
    error: null,
    to_act: [],
    opening_turns: 0,
    turns: gameTurns(),
    frames: gameFrames(),
    human_moves: [],
    result: { winner: 1, end: { kind: 'finished' } },
    progress: null,
    ...patch,
  };
}

const bar = (page: Page) => page.getByTestId('chance').filter({ visible: true });
const slot = (page: Page) => page.getByTestId('board-slot').filter({ visible: true });
const moves = (posts: { moves: string[] }[]) => posts.map((post) => post.moves.length);

test('a game has no bar and no analysis while it is played, and both once over', async ({
  page,
}) => {
  await mockGames(page, true);
  const mock = await mockAnalysis(page, { chance: () => 0.8 });
  let current = session({
    status: 'waiting_human',
    to_act: [0],
    result: null,
    turns: gameTurns(2),
    frames: gameFrames(2),
  });
  await page.route('**/api/sessions/ab12', (route) => route.fulfill({ json: current }));
  await page.goto('/#/game/uttt/ab12');
  await expect(page.getByTestId('playback-slot')).toBeAttached();
  await expect(page.locator('.game.has-chance')).toBeVisible();
  const running = await slot(page).boundingBox();
  await page.waitForTimeout(1500);
  await expect(bar(page)).toHaveCount(0);
  expect(mock.posts).toEqual([]);

  current = session();
  await expect(bar(page)).toHaveAttribute('aria-label', 'Chances of winning: X 80%, O 20%');
  // The board does not move for the bar, and each position is asked once, one at a time.
  expect(await slot(page).boundingBox()).toEqual(running);
  await expect.poll(() => mock.posts.length).toBe(5);
  expect(mock.maxLive).toBe(1);
  expect(mock.posts.every((post) => post.iterations === 50_000 && post.seed === '1')).toBe(true);
});

test('the position shown is asked first, then the others, and the bar follows it', async ({
  page,
}) => {
  await mockSaved(page);
  const mock = await mockAnalysis(page, { chance: (n) => 0.2 + n / 10 });
  mock.hold = true;
  await page.goto(REPLAY);
  await expect.poll(() => mock.posts.length).toBe(1);
  // Before the first value the bar keeps its place, empty.
  await expect(bar(page)).toHaveCount(0);
  // The position moved to is next, once the one in flight has ended.
  await page.getByRole('button', { name: 'Last move' }).click();
  await page.waitForTimeout(300);
  expect(moves(mock.posts)).toEqual([0]);
  mock.hold = false;
  await expect.poll(() => moves(mock.posts)).toEqual([0, 4, 1, 2, 3]);
  await expect(bar(page)).toHaveAttribute('aria-label', 'Chances of winning: X 60%, O 40%');
  await page.getByRole('button', { name: 'First move' }).click();
  await expect(bar(page)).toHaveAttribute('aria-label', 'Chances of winning: X 20%, O 80%');
  // Back to the history and to the game: nothing is computed again.
  await page.getByRole('link', { name: 'Back to history' }).click();
  await page.goto(REPLAY);
  await expect(bar(page)).toBeVisible();
  await page.waitForTimeout(500);
  expect(mock.posts).toHaveLength(5);
});

test('while a position is not known the bar keeps the last value', async ({ page }) => {
  await mockSaved(page);
  const mock = await mockAnalysis(page, { chance: () => 0.7 });
  await page.goto(REPLAY);
  await expect(bar(page)).toBeVisible();
  mock.hold = true;
  await page.getByRole('button', { name: 'Last move' }).click();
  await expect(bar(page)).toHaveAttribute('aria-label', 'Chances of winning: X 70%, O 30%');
});

test('the side at the foot of the board is at the foot of the bar, in its colour', async ({
  page,
}) => {
  await mockSaved(page);
  // O has won the last position: nothing of X's colour is left.
  await mockAnalysis(page, { chance: (n) => (n === 4 ? 0 : 0.5) });
  await page.goto(REPLAY);
  await page.getByRole('button', { name: 'Last move' }).click();
  await expect(bar(page)).toHaveAttribute('aria-label', 'Chances of winning: X 0%, O 100%');
  // X is at the foot (its player's strip is the lower one): its share fills from the foot.
  const strip = (seat: number) =>
    page.getByTestId(`player-${seat}`).filter({ visible: true }).boundingBox();
  expect((await strip(0))!.y).toBeGreaterThan((await strip(1))!.y);
  const box = (await bar(page).boundingBox())!;
  await expect(bar(page)).toHaveClass(/foot-0/);
  await expect(bar(page).locator('i')).toHaveCSS('background-color', 'rgb(34, 36, 40)');
  await expect(bar(page)).toHaveCSS('background-color', 'rgb(251, 251, 251)');
  await expect(bar(page).locator('i')).toHaveCSS('height', '0px');
  // Beside the cells, between the board and the panel.
  const cells = (await page.locator('.uttt-board').filter({ visible: true }).boundingBox())!;
  const panel = (await page.locator('.side-right').filter({ visible: true }).boundingBox())!;
  expect(box.x).toBeGreaterThanOrEqual(cells.x + cells.width + 4);
  expect(box.x + box.width).toBeLessThanOrEqual(panel.x - 4);
});

test('the switch turns the bar off: nothing is asked, and it stays off', async ({ page }) => {
  await mockSaved(page);
  const mock = await mockAnalysis(page);
  mock.hold = true;
  await page.goto(REPLAY);
  await expect.poll(() => mock.posts.length).toBe(1);
  await showOptions(page);
  const box = page.getByLabel('Evaluation bar after a game').filter({ visible: true });
  await expect(box).toBeChecked();
  await box.uncheck();
  await expect.poll(() => mock.deletes).toEqual(['m1']);
  await page.reload();
  await expect(page.getByTestId('playback')).toBeVisible();
  await page.waitForTimeout(500);
  await expect(bar(page)).toHaveCount(0);
  expect(mock.posts).toHaveLength(1);
});

test('leaving the game stops the analysis, and hiding the page does until it is shown again', async ({
  page,
}) => {
  await mockSaved(page);
  const mock = await mockAnalysis(page);
  mock.hold = true;
  await page.goto(REPLAY);
  await expect.poll(() => mock.posts.length).toBe(1);
  const show = (state: 'hidden' | 'visible') =>
    page.evaluate(`{
      Object.defineProperty(document, 'visibilityState', { configurable: true, value: '${state}' });
      document.dispatchEvent(new Event('visibilitychange'));
    }`);
  await show('hidden');
  await expect.poll(() => mock.deletes).toEqual(['m1']);
  await page.waitForTimeout(500);
  expect(mock.posts).toHaveLength(1);
  await show('visible');
  await expect.poll(() => mock.posts.length).toBe(2);

  await page.getByRole('link', { name: 'Back to history' }).click();
  await expect.poll(() => mock.deletes).toEqual(['m1', 'm2']);
  await page.waitForTimeout(500);
  expect(mock.posts).toHaveLength(2);
});

test('the analysis waits while bots play each other, behind the replay or on a page that was left', async ({
  page,
}) => {
  await mockSaved(page);
  const mock = await mockAnalysis(page, { chance: () => 0.8 });
  const bot = (release: string) => ({
    kind: 'bot',
    name: release,
    release,
    mode: 'realtime',
    fixed_iters: null,
  });
  const playing = session({
    seats: [bot('uttt-v010'), bot('uttt-v009')],
    status: 'bot_thinking',
    result: null,
    turns: gameTurns(2),
    frames: gameFrames(2),
  });
  let current = playing;
  await page.route('**/api/sessions/ab12', (route) => route.fulfill({ json: current }));
  for (const left of [false, true]) {
    current = playing;
    await page.goto('/#/game/uttt/ab12');
    await expect(page.getByTestId('playing')).toBeVisible();
    if (left) {
      await page.getByRole('link', { name: 'Games', exact: true }).click();
      await expect(page.getByRole('heading', { name: 'Choose a game' })).toBeVisible();
    }
    await page.goto(REPLAY);
    await expect(page.getByTestId('playback').filter({ visible: true })).toBeVisible();
    await page.waitForTimeout(1500);
    expect(mock.posts, `left: ${left}`).toEqual([]);
    if (left) break;
    await page.goto('/#/game/uttt/ab12');
  }
  // It starts by itself once the bots are done.
  current = session({ seats: playing.seats });
  await expect(bar(page)).toHaveAttribute('aria-label', 'Chances of winning: X 80%, O 20%');
});

test('a game saved before its end has no bar: it may still be going on', async ({ page }) => {
  await mockSaved(page);
  await page.route(`**/api/history/${SAVED}/view`, (route) =>
    route.fulfill({
      json: recordView({ winner: null, end: { kind: 'aborted', reason: 'unfinished' } }),
    }),
  );
  const mock = await mockAnalysis(page);
  await page.goto(REPLAY);
  await expect(page.getByTestId('playback')).toBeVisible();
  await page.waitForTimeout(700);
  await expect(bar(page)).toHaveCount(0);
  expect(mock.posts).toEqual([]);
});

test('a failed analysis stops quietly, after one more try', async ({ page }) => {
  await mockSaved(page);
  const mock = await mockAnalysis(page, { fail: true });
  await page.goto(REPLAY);
  await expect.poll(() => mock.posts.length).toBe(2);
  await page.waitForTimeout(500);
  expect(mock.posts).toHaveLength(2);
  await expect(bar(page)).toHaveCount(0);
  await expect(page.getByRole('alert')).toHaveCount(0);
});

test('a game without an analysis program has no bar', async ({ page }) => {
  await mockSaved(page, false);
  const mock = await mockAnalysis(page);
  await page.goto(REPLAY);
  await expect(page.getByTestId('playback')).toBeVisible();
  await page.waitForTimeout(500);
  await expect(bar(page)).toHaveCount(0);
  expect(mock.posts).toEqual([]);
  await showOptions(page);
  await expect(page.getByLabel('Evaluation bar after a game')).toHaveCount(0);
});

test('on a phone the bar lies under the board', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await mockGames(page, true);
  await mockAnalysis(page, { chance: () => 0.3 });
  await page.route('**/api/sessions/ab12', (route) =>
    route.fulfill({
      json: session({
        turns: [answer(0, '4 4')],
        frames: [frame(), frame([[4, 4, 0]], 0)],
        result: { winner: 0, end: { kind: 'finished' } },
      }),
    }),
  );
  await page.goto('/#/game/uttt/ab12');
  await expect(bar(page)).toBeVisible();
  const cells = (await page.locator('.uttt-board').filter({ visible: true }).boundingBox())!;
  const box = (await bar(page).boundingBox())!;
  const strip = (await page.getByTestId('player-0').filter({ visible: true }).boundingBox())!;
  expect(box.width).toBeGreaterThan(300);
  expect(box.y).toBeGreaterThanOrEqual(cells.y + cells.height + 2);
  expect(box.y + box.height).toBeLessThanOrEqual(strip.y - 1);
});
