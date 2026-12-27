import { expect, test, type Page } from '@playwright/test';
import { answer, frame, mockGames, recordView } from './fixtures';

// Reading a game: the result and the turn in view, Resign, focus and announcements, titles, the
// board after a game, finished games on a phone and saved games as cards. The API is mocked.

const human = (name: string) => ({ kind: 'human', name });
const bot = (name: string) => ({
  kind: 'bot',
  name,
  release: name,
  mode: 'fixed',
  fixed_iters: 100,
});

const playable = [
  [0, 0],
  [4, 4],
  [8, 8],
] as [number, number][];
const open = () => ({ ...frame(), playable });
const moves = playable.map(([row, col]) => ({ action: { row, col }, lines: [`${row} ${col}`] }));

function session(patch: Record<string, unknown> = {}) {
  return {
    id: 'ab12',
    game: 'uttt',
    seed: 5,
    opening_plies: 0,
    seats: [human('Player 1'), human('Player 2')],
    status: 'waiting_human',
    error: null,
    to_act: [0],
    opening_turns: 0,
    turns: [],
    frames: [open()],
    human_moves: moves,
    result: null,
    progress: null,
    ...patch,
  };
}

const turnsOf = (count: number) =>
  Array.from({ length: count }, (_, i) => answer(i % 2, `${i % 9} ${(i * 2) % 9}`));
const framesOf = (count: number) => Array.from({ length: count + 1 }, () => open());

const over = (patch: Record<string, unknown> = {}, count = 60) =>
  session({
    status: 'over',
    to_act: [],
    human_moves: [],
    turns: turnsOf(count),
    frames: framesOf(count),
    result: { winner: 1, end: { kind: 'finished' } },
    ...patch,
  });

async function mockSession(page: Page, initial: Record<string, unknown>) {
  const mock = {
    current: initial,
    next: null as Record<string, unknown> | null,
    posts: [] as string[],
  };
  await mockGames(page);
  await page.route('**/api/sessions', (route) => route.fulfill({ json: { id: 'ab12' } }));
  await page.route(/\/api\/sessions\/ab12(\/.*)?$/, async (route) => {
    if (route.request().method() === 'POST') {
      mock.posts.push(new URL(route.request().url()).pathname.replace(/^.*\//, ''));
      if (mock.next !== null) mock.current = mock.next;
    }
    await route.fulfill({ json: mock.current });
  });
  return mock;
}

test('the result of a game between two bots is in view at once, under the list', async ({
  page,
}) => {
  await mockSession(page, over({ seats: [bot('uttt-v010'), bot('uttt-v009')] }));
  await page.goto('/#/game/uttt/ab12');
  await expect(page.getByTestId('result')).toBeInViewport({ ratio: 1 });
  await expect(page.getByTestId('result')).toContainText('0–1 · O wins');
  await expect(page.getByTestId('result')).not.toContainText('You');
  // It is not part of the scrolling list, so no position of the list hides it.
  await expect(page.getByLabel('Moves', { exact: true }).getByTestId('result')).toHaveCount(0);
});

test('against a bot the result says whether you won', async ({ page }) => {
  await mockSession(page, over({ seats: [human('Player 1'), bot('uttt-v009')] }, 4));
  await page.goto('/#/game/uttt/ab12');
  await expect(page.getByTestId('result')).toContainText('You lost · 0–1 · O wins');
});

test('Resign clicked twice in the same place resigns: nothing moves between', async ({ page }) => {
  const mock = await mockSession(page, session({ turns: turnsOf(2), frames: framesOf(2) }));
  mock.next = over({ result: { winner: 1, end: { kind: 'resigned', seat: 0 } } }, 2);
  await page.goto('/#/game/uttt/ab12');
  const resign = page.getByRole('button', { name: 'Resign', exact: true });
  const exportFile = page.getByRole('button', { name: 'Export file' });
  const before = (await resign.boundingBox())!;
  const exportAt = (await exportFile.boundingBox())!;
  const spot = [before.x + before.width / 2, before.y + before.height / 2] as const;
  await page.mouse.click(...spot);
  const confirm = page.getByRole('button', { name: 'Confirm resign' });
  await expect(confirm).toBeVisible();
  expect(await confirm.boundingBox()).toEqual(before);
  expect(await exportFile.boundingBox()).toEqual(exportAt);
  await page.mouse.click(...spot);
  await expect(page.getByTestId('result')).toBeVisible();
  // One resignation, and the finished game saved by itself.
  await expect.poll(() => mock.posts).toEqual(['end', 'save']);
});

test('after a move the board has the focus, and the move and the result are said', async ({
  page,
}) => {
  const mock = await mockSession(page, session({ seats: [human('Player 1'), bot('uttt-v009')] }));
  mock.next = session({
    seats: [human('Player 1'), bot('uttt-v009')],
    turns: [answer(0, '4 4'), answer(1, '3 4')],
    frames: framesOf(2),
  });
  await page.goto('/#/game/uttt/ab12');
  const said = page.getByTestId('announce');
  await expect(said).toHaveAttribute('aria-live', 'polite');
  await expect(said).toHaveText('');
  await page.getByRole('button', { name: 'play row 4 column 4' }).press('Enter');
  await expect(said).toHaveText('O played 3 4. Your turn.');
  await expect(page.getByTestId('board-slot').filter({ visible: true })).toBeFocused();
  // Tab goes on into the board's cells.
  await page.keyboard.press('Tab');
  await expect(page.getByRole('button', { name: 'play row 0 column 0' })).toBeFocused();
  mock.next = over({ seats: [human('Player 1'), bot('uttt-v009')] }, 4);
  await page.keyboard.press('Enter');
  await expect(said).toHaveText('You lost. O wins. Small boards won: 0–0.');
});

test('after Start the board has the focus', async ({ page }) => {
  await mockSession(page, session());
  await page.goto('/#/game/uttt');
  const menu = page.getByRole('dialog', { name: 'Game setup' });
  await menu.getByRole('button', { name: 'Start' }).press('Enter');
  await expect(page.getByTestId('board-slot').filter({ visible: true })).toBeFocused();
});

test('every page has its title, and a game without an engine is replayed', async ({ page }) => {
  await mockSession(page, over({}, 4));
  await page.route('**/api/history*', (route) => route.fulfill({ json: [] }));
  await page.route('**/api/history/x1/view', (route) => route.fulfill({ json: recordView() }));
  await page.goto('/');
  await expect(page).toHaveTitle('studio');
  await page.goto('/#/game/uttt/history');
  await expect(page).toHaveTitle('History · Ultimate Tic-Tac-Toe · studio');
  await page.goto('/#/game/uttt/ab12');
  await expect(page).toHaveTitle('Ultimate Tic-Tac-Toe · studio');
  // A game played here is looked back at on its page: an old address of its board leads there.
  const slider = page.getByRole('slider', { name: 'Position in the game' });
  await page.goto('/#/game/uttt/analysis/session/ab12');
  await expect(page).toHaveURL(/#\/game\/uttt\/ab12$/);
  await expect(page.getByTestId('play-tab')).toBeVisible();
  await expect(slider).toHaveValue('4');
  // A game of the history has the same screen.
  await page.goto('/#/game/uttt/analysis/saved/x1');
  await expect(page).toHaveTitle('Replay · Ultimate Tic-Tac-Toe · studio');
  await expect(page.getByRole('heading', { name: 'Replay' })).toBeAttached();
  await expect(page.getByTestId('replay-tab')).toBeVisible();
  await expect(slider.filter({ visible: true })).toHaveValue('0');
});

test('the playable small board is outlined', async ({ page }) => {
  const one = {
    ...frame([[0, 4, 0]]),
    playable: [
      [3, 3],
      [3, 4],
    ],
  };
  await mockSession(page, session({ frames: [one], human_moves: [] }));
  await page.goto('/#/game/uttt/ab12');
  await expect(page.locator('.uttt-sb.open')).toHaveCount(1);
  await expect(page.locator('.uttt-sb.open')).toHaveAttribute('aria-label', 'small board 1 1');
});

for (const [width, height, least] of [
  [390, 664, 320],
  [320, 568, 230],
] as const) {
  test(`a finished game at ${width}x${height} keeps a large board and a row of buttons`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height });
    await mockSession(page, over({ seats: [human('Player 1'), bot('uttt-v009')] }, 6));
    await page.goto('/#/game/uttt/ab12');
    const board = page.getByTestId('board-wrap').filter({ visible: true });
    await expect(page.getByTestId('end-block')).toBeVisible();
    const box = (await board.boundingBox())!;
    expect(box.width).toBeGreaterThanOrEqual(least);
    const result = (await page.getByTestId('result').boundingBox())!;
    expect(result.height).toBeLessThanOrEqual(30);
    const tops = new Set<number>();
    for (const button of await page.getByTestId('end-block').locator('.btn').all()) {
      const at = (await button.boundingBox())!;
      tops.add(at.y);
      expect(at.height).toBeGreaterThanOrEqual(44);
      expect(at.y + at.height).toBeLessThanOrEqual(height);
    }
    expect(tops.size).toBe(1);
    await page.getByRole('button', { name: 'Previous move' }).click();
    expect(await board.boundingBox()).toEqual(box);
  });
}

for (const [width, height] of [
  [844, 340],
  [740, 310],
] as const) {
  test(`sideways at ${width}x${height} the caption shows and the result covers nothing`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height });
    await mockSession(page, over({ seats: [bot('uttt-v010'), bot('uttt-v009')] }, 6));
    await page.goto('/#/game/uttt/ab12');
    await expect(page.locator('.timeline-caption')).toBeVisible();
    const box = async (selector: string) =>
      (await page.locator(selector).filter({ visible: true }).first().boundingBox())!;
    const order = [
      await box('[data-testid="player-1"]'),
      await box('[data-testid="result"]'),
      await box('[data-testid="end-block"]'),
      await box('[data-testid="player-0"]'),
      await box('.timeline-caption'),
    ];
    for (let i = 1; i < order.length; i++) {
      expect(order[i]!.y, `part ${i}`).toBeGreaterThanOrEqual(
        order[i - 1]!.y + order[i - 1]!.height - 0.5,
      );
    }
    const last = order[order.length - 1]!;
    expect(last.y + last.height).toBeLessThanOrEqual(height);
  });
}

test('the end of a name stays when the room is short', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 568 });
  const long = 'ultimate-tic-tac-toe-release-v047';
  await mockSession(page, over({ seats: [bot(long), bot('uttt-v009')] }, 4));
  await page.goto('/#/game/uttt/ab12');
  const name = page.getByTestId('player-0').locator('b');
  await expect(name).toHaveAttribute('title', long);
  const whole = (await name.boundingBox())!;
  const tail = name.locator('.tail');
  await expect(tail).toHaveText('-v047');
  const end = (await tail.boundingBox())!;
  expect(end.width).toBeGreaterThan(20);
  expect(end.x + end.width).toBeLessThanOrEqual(whole.x + whole.width + 0.5);
});

test('on a phone a saved game is a card, and a tap opens it', async ({ browser }) => {
  const context = await browser.newContext({
    viewport: { width: 320, height: 568 },
    hasTouch: true,
    storageState: {
      cookies: [],
      origins: [
        {
          origin: 'http://127.0.0.1:' + (process.env.E2E_PORT ?? '4173'),
          localStorage: [{ name: 'studio.engine', value: 'server' }],
        },
      ],
    },
  });
  const page = await context.newPage();
  await mockGames(page);
  const entry = {
    id: 'uttt-1760000000-aaaaaaaaaaaa',
    game: 'uttt',
    unix_time: 1_760_000_000,
    players: ['uttt-v010', 'uttt-v009'],
    winner: 0,
    end: 'finished',
    turns: 41,
    source: 'arena match',
  };
  await page.route(
    (url) => url.pathname === '/api/history',
    (route) => route.fulfill({ json: [entry] }),
  );
  await page.route('**/api/history/*/view', (route) => route.fulfill({ json: recordView() }));
  await page.goto('/#/game/uttt/history');
  const row = page.getByTestId('history-row');
  await expect(row).toBeVisible();
  expect(
    await page.evaluate<boolean>(
      'document.querySelector(".tbl-wrap").scrollWidth <= document.querySelector(".tbl-wrap").clientWidth',
    ),
  ).toBe(true);
  for (const name of ['Replay', 'Export', 'Delete']) {
    const box = (await row.getByText(name, { exact: true }).boundingBox())!;
    expect(box.height, name).toBeGreaterThanOrEqual(40);
    expect(box.x + box.width, name).toBeLessThanOrEqual(320);
  }
  await row.getByText('uttt-v009').tap();
  await expect(page).toHaveURL(/#\/game\/uttt\/analysis\/saved\/uttt-1760000000-aaaaaaaaaaaa$/);
  await context.close();
});
