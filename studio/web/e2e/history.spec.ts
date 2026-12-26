import { readFile } from 'node:fs/promises';
import { expect, test, type Page } from '@playwright/test';
import { mockGames, record, recordView } from './fixtures';

// The server is not run by this job: the API is mocked with page.route.

interface Entry {
  id: string;
  game: string;
  unix_time: number;
  players: [string, string];
  winner: number | null;
  end: string;
  turns: number;
  source: string;
}

const entry = (patch: Partial<Entry>): Entry => ({
  id: 'uttt-1760000000-aaaaaaaaaaaa',
  game: 'uttt',
  unix_time: 1_760_000_000,
  players: ['uttt-v010', 'uttt-v009'],
  winner: 0,
  end: 'finished',
  turns: 41,
  source: 'arena match',
  ...patch,
});

const ROWS: Entry[] = [
  entry({}),
  entry({
    id: 'uttt-1759990000-bbbbbbbbbbbb',
    unix_time: 1_759_990_000,
    players: ['You', 'uttt-v010'],
    winner: 1,
    turns: 30,
    source: 'studio',
  }),
  entry({
    id: 'uttt-1759980000-cccccccccccc',
    unix_time: 1_759_980_000,
    winner: null,
    turns: 81,
  }),
  entry({
    id: 'uttt-1759970000-dddddddddddd',
    unix_time: 1_759_970_000,
    winner: 0,
    end: 'timeout',
    turns: 12,
  }),
  entry({
    id: 'uttt-1759960000-eeeeeeeeeeee',
    unix_time: 1_759_960_000,
    winner: null,
    end: 'aborted',
    turns: 5,
    source: 'studio',
  }),
];

interface Mock {
  rows: Entry[];
  queries: string[];
  deleted: string[];
  posted: unknown[];
  /** What POST /api/history answers for a record, by its seed. */
  answer: (record: { seed: number }) => { status: number; json: unknown };
  viewed: unknown[];
  /** When set, a delete waits for it. */
  gate: Promise<void> | null;
}

async function mockHistory(page: Page, rows: Entry[] = ROWS): Promise<Mock> {
  const mock: Mock = {
    rows: [...rows],
    queries: [],
    deleted: [],
    posted: [],
    answer: () => ({ status: 200, json: { id: 'x', duplicate: false } }),
    viewed: [],
    gate: null,
  };
  await mockGames(page);
  await page.route(
    (url) => url.pathname === '/api/history',
    async (route) => {
      const request = route.request();
      if (request.method() === 'POST') {
        const body = request.postDataJSON() as { seed: number };
        mock.posted.push(body);
        const { status, json } = mock.answer(body);
        await route.fulfill({ status, json });
      } else {
        mock.queries.push(new URL(request.url()).search);
        await route.fulfill({ json: mock.rows });
      }
    },
  );
  await page.route(/\/api\/history\/[a-z0-9-]+$/, async (route) => {
    const request = route.request();
    const id = new URL(request.url()).pathname.split('/').pop() ?? '';
    if (request.method() === 'DELETE') {
      mock.deleted.push(id);
      await mock.gate;
      mock.rows = mock.rows.filter((row) => row.id !== id);
      await route.fulfill({ status: 204, body: '' });
    } else {
      await route.fulfill({ json: record({ seed: 4242 }) });
    }
  });
  await page.route(/\/api\/history\/[a-z0-9-]+\/view$/, (route) =>
    route.fulfill({ json: recordView() }),
  );
  await page.route('**/api/view', async (route) => {
    mock.viewed.push(route.request().postDataJSON());
    await route.fulfill({ json: recordView() });
  });
  return mock;
}

const rows = (page: Page) => page.getByTestId('history-row');
/** The panel beside the board that says what the game is and where it comes from. */
const openOptions = (page: Page) =>
  page.getByRole('tab', { name: 'Options' }).filter({ visible: true }).click();

test('the table shows the saved games with their results and tags', async ({ page }) => {
  await mockHistory(page);
  await page.goto('/#/game/uttt/history');
  await expect(rows(page)).toHaveCount(5);
  await expect(page.getByRole('link', { name: 'History' })).toHaveAttribute('aria-current', 'page');

  const first = rows(page).nth(0);
  await expect(first).toContainText('uttt-v010');
  await expect(first).toContainText('uttt-v009');
  await expect(first).toContainText('1–0');
  await expect(first).toContainText('41');
  await expect(first).toContainText('arena');
  await expect(first).toContainText(/\d{4}-\d{2}-\d{2} \d{2}:\d{2}/);

  await expect(rows(page).nth(1)).toContainText('0–1');
  await expect(rows(page).nth(1)).toContainText('studio');
  await expect(rows(page).nth(2)).toContainText('½–½');
  await expect(rows(page).nth(3)).toContainText('timeout');
  await expect(rows(page).nth(4)).toContainText('—');
  await expect(first.locator('.tag.keep')).toHaveCount(0);
});

test('the filters send their query, and an empty answer says nothing matches', async ({ page }) => {
  const mock = await mockHistory(page);
  await page.goto('/#/game/uttt/history');
  await expect(rows(page)).toHaveCount(5);
  expect(mock.queries).toEqual(['?game=uttt']);

  await page.getByLabel('Release', { exact: true }).selectOption('uttt-v009');
  await expect.poll(() => mock.queries.at(-1)).toBe('?game=uttt&release=uttt-v009');
  await page.getByLabel('Result').selectOption({ label: 'Faults' });
  await expect.poll(() => mock.queries.at(-1)).toBe('?game=uttt&release=uttt-v009&result=fault');
  await page.getByLabel('Source').selectOption({ label: 'Arena samples' });
  await page.getByLabel('From (UTC)').fill('2026-10-01');
  await page.getByLabel('To (UTC)').fill('2026-10-10');
  await expect
    .poll(() => mock.queries.at(-1))
    .toBe('?game=uttt&release=uttt-v009&result=fault&source=arena&from=2026-10-01&to=2026-10-10');

  mock.rows = [];
  await page.getByLabel('Result').selectOption({ label: 'X wins' });
  await expect.poll(() => mock.queries.at(-1)).toContain('result=x');
  await expect(page.getByTestId('history-empty')).toHaveText(
    'No saved game matches these filters.',
  );

  await page.getByLabel('Release', { exact: true }).selectOption('');
  await page.getByLabel('Result').selectOption('');
  await page.getByLabel('Source').selectOption('');
  await page.getByLabel('From (UTC)').fill('');
  await page.getByLabel('To (UTC)').fill('');
  await expect.poll(() => mock.queries.at(-1)).toBe('?game=uttt');
  await expect(page.getByTestId('history-empty')).toContainText('No saved games yet');
});

test('the release filter offers the releases of the games', async ({ page }) => {
  await mockHistory(page);
  await page.goto('/#/game/uttt/history');
  await expect(page.getByLabel('Release', { exact: true }).locator('option')).toHaveText([
    'All releases',
    'uttt-v010',
    'uttt-v009',
    'uttt-v001',
  ]);
});

test('the history is the game’s own: its query, its releases, its links', async ({ page }) => {
  const mock = await mockHistory(page);
  await page.route('**/api/games', (route) =>
    route.fulfill({
      json: [
        { id: 'uttt', name: 'Ultimate Tic-Tac-Toe', releases: ['uttt-v010', 'uttt-v009'] },
        { id: 'other', name: 'Other', releases: ['other-v001'] },
      ],
    }),
  );
  await page.goto('/#/game/other/history');
  await expect(rows(page)).toHaveCount(5);
  expect(mock.queries).toEqual(['?game=other']);
  await expect(page.getByLabel('Release', { exact: true }).locator('option')).toHaveText([
    'All releases',
    'other-v001',
  ]);
  await expect(page.getByRole('link', { name: 'Arena games' })).toHaveAttribute(
    'href',
    '#/game/other/history/arena',
  );
  await expect(page.getByRole('link', { name: 'My games' })).toHaveAttribute(
    'href',
    '#/game/other/history',
  );
  await expect(rows(page).first().getByRole('link', { name: 'Replay' })).toHaveAttribute(
    'href',
    '#/game/other/analysis/saved/uttt-1760000000-aaaaaaaaaaaa',
  );
});

test('Analysis board opens the saved game', async ({ page }) => {
  await mockHistory(page);
  await page.goto('/#/game/uttt/history');
  await rows(page).nth(1).getByRole('link', { name: 'Replay' }).click();
  await expect(page).toHaveURL(/#\/game\/uttt\/analysis\/saved\/uttt-1759990000-bbbbbbbbbbbb$/);
  await expect(page.getByRole('button', { name: 'First move' })).toBeVisible();
  await expect(page.getByTestId('result')).toBeVisible();
});

test('Export downloads the record', async ({ page }) => {
  await mockHistory(page);
  await page.goto('/#/game/uttt/history');
  const exported = page.waitForEvent('download');
  await rows(page).nth(2).getByRole('button', { name: 'Export' }).click();
  const download = await exported;
  expect(download.suggestedFilename()).toBe('uttt-1759980000-cccccccccccc.json');
  const path = await download.path();
  expect(path).not.toBeNull();
});

test('Delete asks again in the row, and only the second click deletes', async ({ page }) => {
  const mock = await mockHistory(page);
  let dialogs = 0;
  page.on('dialog', (dialog) => {
    dialogs += 1;
    void dialog.dismiss();
  });
  await page.goto('/#/game/uttt/history');
  await expect(rows(page)).toHaveCount(5);

  const second = rows(page).nth(1);
  await second.getByRole('button', { name: 'Delete', exact: true }).click();
  await expect(second.getByRole('button', { name: 'Delete for good' })).toBeVisible();
  expect(mock.deleted).toEqual([]);

  // Cancel puts the row back.
  await second.getByRole('button', { name: 'Cancel' }).click();
  await expect(second.getByRole('button', { name: 'Delete', exact: true })).toBeVisible();
  await expect(second.getByRole('button', { name: 'Delete for good' })).toHaveCount(0);
  expect(mock.deleted).toEqual([]);

  await second.getByRole('button', { name: 'Delete', exact: true }).click();
  await second.getByRole('button', { name: 'Delete for good' }).click();
  await expect(rows(page)).toHaveCount(4);
  expect(mock.deleted).toEqual(['uttt-1759990000-bbbbbbbbbbbb']);
  await expect(page.getByText('uttt-1759990000')).toHaveCount(0);
  expect(dialogs).toBe(0);
});

test('loading three files shows what was imported, what was there, and what was refused', async ({
  page,
}) => {
  const mock = await mockHistory(page);
  mock.answer = ({ seed }) => {
    if (seed === 2) return { status: 200, json: { id: 'x', duplicate: true } };
    if (seed === 3) {
      return {
        status: 400,
        json: { error: 'invalid game record: the record does not replay: turn 4 is not legal' },
      };
    }
    return { status: 200, json: { id: 'x', duplicate: false } };
  };
  await page.goto('/#/game/uttt/history');
  await expect(rows(page)).toHaveCount(5);
  await expect(page.getByText('Workflow artifacts come zipped: unzip them first.')).toBeVisible();

  const file = (name: string, seed: number) => ({
    name,
    mimeType: 'application/json',
    buffer: Buffer.from(JSON.stringify(record({ seed }))),
  });
  await page
    .getByLabel('Load game files')
    .setInputFiles([file('one.json', 1), file('two.json', 2), file('three.json', 3)]);

  await expect(
    page.getByRole('status').filter({ hasText: 'Imported 1, 1 already there, 1 refused' }),
  ).toBeVisible();
  const refused = page.getByRole('alert', { name: 'Refused files' });
  await expect(refused).toContainText('three.json');
  await expect(refused).toContainText('the record does not replay: turn 4 is not legal');
  await expect(refused).not.toContainText('one.json');
  expect(mock.posted).toHaveLength(3);
  // The list is read again.
  await expect.poll(() => mock.queries.length).toBeGreaterThan(1);
});

test('a file that is not JSON is refused without asking the server', async ({ page }) => {
  const mock = await mockHistory(page);
  await page.goto('/#/game/uttt/history');
  await expect(rows(page)).toHaveCount(5);
  await page.getByLabel('Load game files').setInputFiles({
    name: 'artifact.zip.json',
    mimeType: 'application/json',
    buffer: Buffer.from('PK\u0003\u0004 not json'),
  });
  await expect(
    page.getByRole('status').filter({ hasText: 'Imported 0, 0 already there, 1 refused' }),
  ).toBeVisible();
  await expect(page.getByRole('alert', { name: 'Refused files' })).toContainText(
    'artifact.zip.json: not a JSON file',
  );
  expect(mock.posted).toEqual([]);
});

test('a file can be opened without being saved, then saved from its page', async ({ page }) => {
  const mock = await mockHistory(page);
  await page.goto('/#/game/uttt/history');
  const loaded = record({ seed: 777 });
  await page.getByLabel('Open a file').setInputFiles({
    name: 'sample.json',
    mimeType: 'application/json',
    buffer: Buffer.from(JSON.stringify(loaded)),
  });
  await expect(page).toHaveURL(/#\/game\/uttt\/analysis\/file\/f[0-9a-z]+$/);
  await openOptions(page);
  await expect(page.getByText('sample.json')).toBeVisible();
  expect(mock.viewed).toEqual([loaded]);
  expect(mock.posted).toEqual([]);

  await page.getByRole('tab', { name: 'Play' }).filter({ visible: true }).click();
  await page.getByRole('button', { name: 'Save', exact: true }).click();
  await expect(page.getByRole('status').filter({ hasText: 'Saved to your history' })).toBeVisible();
  expect(mock.posted).toEqual([loaded]);
  await expect(page.getByRole('button', { name: 'In your history' })).toBeDisabled();

  const exported = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Export file' }).click();
  expect((await exported).suggestedFilename()).toBe('sample.json');
});

test('a file names its game: the analysis board opens on that game’s page when the app has it', async ({
  page,
}) => {
  await mockHistory(page);
  await page.route('**/api/games', (route) =>
    route.fulfill({
      json: [
        { id: 'uttt', name: 'Ultimate Tic-Tac-Toe', releases: ['uttt-v001'] },
        { id: 'other', name: 'Other', releases: [] },
      ],
    }),
  );
  // The rules' view of a record of that game names it, so the page does not move it elsewhere.
  await page.route('**/api/view', (route) =>
    route.fulfill({ json: recordView({ game: 'other' }) }),
  );
  await page.goto('/#/game/uttt/history');
  await expect(rows(page)).toHaveCount(5);
  // The games are loaded once their releases are offered.
  await expect(page.getByLabel('Release', { exact: true }).locator('option')).toHaveCount(2);
  await page.getByLabel('Open a file').setInputFiles({
    name: 'other.json',
    mimeType: 'application/json',
    buffer: Buffer.from(JSON.stringify(record({ game: 'other' }))),
  });
  await expect(page).toHaveURL(/#\/game\/other\/analysis\/file\/f[0-9a-z]+$/);
  await expect(page.getByRole('button', { name: 'First move' })).toBeVisible();
  await expect(page).toHaveURL(/#\/game\/other\/analysis\/file\/f[0-9a-z]+$/);
});

test('a file naming a game the app does not have opens on the current game, as plain text', async ({
  page,
}) => {
  await mockHistory(page);
  await page.goto('/#/game/uttt/history');
  await expect(rows(page)).toHaveCount(5);
  await page.getByLabel('Open a file').setInputFiles({
    name: 'odd.json',
    mimeType: 'application/json',
    buffer: Buffer.from(JSON.stringify(record({ game: '<img src=x onerror=alert(1)> ../a b' }))),
  });
  await expect(page).toHaveURL(/#\/game\/uttt\/analysis\/file\/f[0-9a-z]+$/);
  await expect(page.locator('img[src="x"]')).toHaveCount(0);
});

test('a file whose game is not a name opens on the current game', async ({ page }) => {
  await mockHistory(page);
  await page.goto('/#/game/uttt/history');
  await page.getByLabel('Open a file').setInputFiles({
    name: 'nameless.json',
    mimeType: 'application/json',
    buffer: Buffer.from(JSON.stringify(record({ game: 7 }))),
  });
  await expect(page).toHaveURL(/#\/game\/uttt\/analysis\/file\/f[0-9a-z]+$/);
});

test('a double click on Delete for good sends one request', async ({ page }) => {
  const mock = await mockHistory(page);
  let release: () => void = () => {};
  mock.gate = new Promise<void>((resolve) => (release = resolve));
  await page.goto('/#/game/uttt/history');
  const first = rows(page).nth(0);
  await first.getByRole('button', { name: 'Delete', exact: true }).click();
  const confirm = first.getByRole('button', { name: 'Delete for good' });
  await confirm.dblclick();
  await expect(confirm).toBeDisabled();
  await expect.poll(() => mock.deleted.length).toBe(1);
  release();
  await expect(rows(page)).toHaveCount(4);
  expect(mock.deleted).toHaveLength(1);
});

test('the list of refused files goes away with a filter change or a later import', async ({
  page,
}) => {
  const mock = await mockHistory(page);
  mock.answer = ({ seed }) =>
    seed === 3
      ? { status: 400, json: { error: 'invalid game record: nope' } }
      : { status: 200, json: { id: 'x', duplicate: false } };
  await page.goto('/#/game/uttt/history');
  await expect(rows(page)).toHaveCount(5);
  const file = (name: string, seed: number) => ({
    name,
    mimeType: 'application/json',
    buffer: Buffer.from(JSON.stringify(record({ seed }))),
  });
  const refused = page.getByRole('alert', { name: 'Refused files' });

  await page.getByLabel('Load game files').setInputFiles(file('bad.json', 3));
  await expect(refused).toContainText('bad.json');
  await page.getByLabel('Result').selectOption({ label: 'Draw' });
  await expect(refused).toHaveCount(0);

  await page.getByLabel('Load game files').setInputFiles(file('bad.json', 3));
  await expect(refused).toContainText('bad.json');
  await page.getByLabel('Load game files').setInputFiles(file('good.json', 1));
  await expect(
    page.getByRole('status').filter({ hasText: 'Imported 1, 0 already there, 0 refused' }),
  ).toBeVisible();
  await expect(refused).toHaveCount(0);
});

test('a seed beyond 2^53 is sent, shown and exported with its exact digits', async ({ page }) => {
  const mock = await mockHistory(page);
  const BIG = '18446744073709551557';
  const BOT = '9007199254740993';
  // Text, not objects: a JavaScript number cannot hold these digits.
  const withSeeds = (json: string) =>
    json.replace('"seed":99,', `"seed":${BIG},`).replace('"bot_seed":1,', `"bot_seed":${BOT},`);
  const text = withSeeds(JSON.stringify(record()));
  expect(text).toContain(BIG);
  expect(text).toContain(BOT);
  const bodies: (string | null)[] = [];
  const viewText = withSeeds(JSON.stringify(recordView()));
  await page.route('**/api/view', async (route) => {
    bodies.push(route.request().postData());
    await route.fulfill({ contentType: 'application/json', body: viewText });
  });
  await page.route(
    (url) => url.pathname === '/api/history',
    async (route) => {
      if (route.request().method() !== 'POST') return route.fallback();
      bodies.push(route.request().postData());
      return route.fulfill({ json: { id: 'x', duplicate: false } });
    },
  );
  await page.route(/\/api\/history\/[a-z0-9-]+$/, async (route) => {
    if (route.request().method() !== 'GET') return route.fallback();
    return route.fulfill({ contentType: 'application/json', body: text });
  });
  await page.route(/\/api\/history\/[a-z0-9-]+\/view$/, (route) =>
    route.fulfill({ contentType: 'application/json', body: viewText }),
  );
  await page.goto('/#/game/uttt/history');
  await expect(rows(page)).toHaveCount(5);

  // Load game files: the text of the file goes to the server unchanged (CRLF included).
  const crlf = text.replace(/,/g, ',\r\n');
  await page.getByLabel('Load game files').setInputFiles({
    name: 'big.json',
    mimeType: 'application/json',
    buffer: Buffer.from(crlf),
  });
  await expect(
    page.getByRole('status').filter({ hasText: 'Imported 1, 0 already there, 0 refused' }),
  ).toBeVisible();
  expect(bodies).toEqual([crlf]);

  // Export of a saved game: the server's text, byte for byte.
  const fromList = page.waitForEvent('download');
  await rows(page).nth(2).getByRole('button', { name: 'Export' }).click();
  expect(await readFile(await (await fromList).path(), 'utf8')).toBe(text);

  // A saved game's board shows the seed.
  await rows(page).nth(2).getByRole('link', { name: 'Replay' }).click();
  await openOptions(page);
  await expect(page.getByText(BIG)).toBeVisible();
  await page.getByRole('link', { name: 'History', exact: true }).click();

  // A file opened without saving: viewed from its text, shown with the seed, exported unchanged.
  bodies.length = 0;
  await page.getByLabel('Open a file').setInputFiles({
    name: 'big.json',
    mimeType: 'application/json',
    buffer: Buffer.from(crlf),
  });
  await openOptions(page);
  await expect(page.getByText(BIG)).toBeVisible();
  await page.getByRole('tab', { name: 'Play' }).filter({ visible: true }).click();
  expect(bodies).toEqual([crlf]);
  const fromFile = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Export file' }).click();
  expect(await readFile(await (await fromFile).path(), 'utf8')).toBe(crlf);
  expect(mock.posted).toEqual([]);
});
