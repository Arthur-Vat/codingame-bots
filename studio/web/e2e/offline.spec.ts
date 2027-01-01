import { createHash } from 'node:crypto';
import { expect, test, type Page } from '@playwright/test';
import { view } from './iceAndFire';
import { serveSite, type Site } from './site';

// The site without a network: after one visit, it opens and plays from the copy it has kept.

let site: Site;
test.beforeEach(async () => {
  site = await serveSite();
});
test.afterEach(() => site.stop());

const ready = (page: Page) =>
  expect(page.getByText('Ready to play offline')).toBeVisible({ timeout: 60_000 });

/** Opens the home page and waits for the kept copy to be whole. */
async function visit(page: Page): Promise<void> {
  await page.goto(site.url);
  await ready(page);
}

/** How many versions of the page are in the browser's cache: the one kept, and the one before. */
const keptVersions = (page: Page) =>
  page.evaluate<number>(
    `caches.open('studio-offline').then((cache) => cache.keys()).then((keys) =>
      keys.filter((key) => key.url.includes('/index.html?')).length)`,
  );

test('visited once, the site opens without a network, and a bot plays', async ({ page }) => {
  test.setTimeout(180_000);
  await visit(page);
  await site.stop();

  await page.goto(`${site.url}#/game/ice-and-fire`);
  await page.reload();
  // Isolated too: without that no bot runs.
  expect(await page.evaluate('crossOriginIsolated')).toBe(true);
  const dialog = page.getByRole('dialog', { name: 'Game setup' });
  await expect(dialog).toBeVisible({ timeout: 30_000 });
  // A bot that was never played here.
  await dialog.getByRole('button', { name: 'Human vs bot' }).click();
  await dialog.getByLabel('Release', { exact: true }).selectOption('ice-and-fire-random');
  await dialog.getByRole('button', { name: 'Play Red' }).click();
  await dialog.getByRole('button', { name: 'Start' }).click();
  const end = page.getByRole('button', { name: 'End turn' });
  await expect(end).toBeVisible({ timeout: 120_000 });
  await expect(view(page).locator('.iaf-map')).toBeVisible();
  await end.click();
  // With no action it asks for a second press, which a double click is not.
  const sure = page.getByRole('button', { name: 'End turn with no action?' });
  await expect(sure).toBeVisible();
  await page.waitForTimeout(260);
  await sure.click();
  await expect(page.getByText(/^Turn 2 of 100$/)).toBeVisible({ timeout: 60_000 });

  // The finished game is in the history, and its replay opens.
  await page.getByRole('button', { name: 'Resign' }).click();
  await page.getByRole('button', { name: 'Confirm resign' }).click();
  await expect(page.getByTestId('playback')).toBeVisible();
  await expect(page.getByRole('button', { name: 'In your history' })).toBeVisible();
  await page.goto(`${site.url}#/game/ice-and-fire/history`);
  await page.getByRole('link', { name: 'Replay' }).first().click();
  await expect(page.getByTestId('chance').filter({ visible: true })).toHaveCount(1);
});

test('a network that never answers does not hold the page', async ({ page }) => {
  await visit(page);
  site.silence();
  await page.reload();
  // A few seconds of patience for the page, and as many for a studio server; then the copy.
  await expect(page.getByRole('heading', { name: 'Choose a game' })).toBeVisible({
    timeout: 15_000,
  });
  await expect(page.getByRole('link', { name: /A Code of Ice and Fire/ })).toBeVisible();
});

/** Publishes a new version of the site, whose page has a mark. */
async function publish(): Promise<void> {
  let html = '';
  await site.edit(
    'index.html',
    (text) => (html = text.replace('<body>', '<body data-version="new">')),
  );
  await site.edit('offline.json', (text) => {
    const list = JSON.parse(text) as { files: Record<string, string> };
    list.files['index.html'] = createHash('sha256').update(html).digest('hex').slice(0, 16);
    return JSON.stringify(list);
  });
}

test('online, a new version shows at once, and is the one kept for offline play', async ({
  page,
}) => {
  await visit(page);
  await publish();
  await page.reload();
  const body = page.locator('body[data-version="new"]');
  await expect(body).toHaveCount(1);
  await expect.poll(() => keptVersions(page)).toBe(2);
  await site.stop();
  await page.reload();
  await expect(body).toHaveCount(1);
  await expect(page.getByRole('heading', { name: 'Choose a game' })).toBeVisible();
});

test('on a network too slow for the page, the new version is kept and shows the next time', async ({
  page,
}) => {
  await visit(page);
  await publish();
  site.slow(3500);
  await page.reload();
  const body = page.locator('body[data-version="new"]');
  await expect(page.getByRole('heading', { name: 'Choose a game' })).toBeVisible({
    timeout: 15_000,
  });
  await expect(body).toHaveCount(0);
  await expect.poll(() => keptVersions(page), { timeout: 30_000 }).toBe(2);
  await page.reload();
  await expect(body).toHaveCount(1);
});
