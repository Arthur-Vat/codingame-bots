import { expect, test } from '@playwright/test';
import { open, openRecord, view } from './iceAndFire';

// The game screen of A Code of Ice and Fire once a game is over, whoever played it: the evaluation
// bar, the note at the mouse, and no setting for the bots' thinking time.

const share = `parseFloat(getComputedStyle([...document
  .querySelectorAll('.chance')].find((bar) => bar.offsetParent !== null)).getPropertyValue('--share'))`;

test('a game against a bot has no bar while it is played, and the replay with its bar once over', async ({
  page,
}) => {
  test.setTimeout(180_000);
  await open(page, '/#/game/ice-and-fire');
  const dialog = page.getByRole('dialog', { name: 'Game setup' });
  await expect(dialog).toBeVisible({ timeout: 30_000 });
  await expect(dialog.getByText(/think|time per/i)).toHaveCount(0);
  await dialog.getByLabel('Release', { exact: true }).selectOption('ice-and-fire-random');
  await dialog.getByRole('button', { name: 'Play Red' }).click();
  await dialog.getByRole('button', { name: 'Start' }).click();
  const end = page.getByRole('button', { name: 'End turn' });
  await expect(end).toBeVisible({ timeout: 120_000 });
  await end.click();
  await expect(end).toBeVisible({ timeout: 60_000 });
  await expect(page.getByTestId('chance')).toHaveCount(0);
  const map = (await view(page).locator('.iaf-map').boundingBox())!;

  await page.getByRole('button', { name: 'Resign' }).click();
  await page.getByRole('button', { name: 'Confirm resign' }).click();
  const bar = page.getByTestId('chance');
  await expect(bar).toBeVisible();
  await expect(bar).toHaveAttribute('aria-label', /^Chances of winning: .*%, .*%$/);
  await expect(page.getByTestId('playback')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Rematch' })).toBeVisible();
  // The bar has its own room: the board does not move, and nothing touches the bar.
  expect(await view(page).locator('.iaf-map').boundingBox()).toEqual(map);
  const box = (await bar.boundingBox())!;
  const panel = (await page.locator('.moves').filter({ visible: true }).boundingBox())!;
  expect(box.x).toBeGreaterThanOrEqual(map.x + map.width + 4);
  expect(box.x + box.width).toBeLessThanOrEqual(panel.x - 4);
});

test('the bar follows the position, glides with the pieces, and can be turned off', async ({
  page,
}) => {
  await openRecord(page);
  const bar = page.getByTestId('chance');
  await expect(bar).toBeVisible();
  const start = await page.evaluate<number>(share);
  expect(Math.abs(start - 50)).toBeLessThan(25);
  // The same bar grows, over the time the pieces take: one drawn anew would jump.
  await expect(bar.locator('i')).toHaveCSS('transition-duration', /0\.22s/);
  await bar.locator('i').evaluate((fill) => ((fill as unknown as { same: boolean }).same = true));
  await page.getByRole('button', { name: 'Last move' }).click();
  // Red, at the foot, has captured the HQ.
  await expect.poll(() => page.evaluate<number>(share)).toBeGreaterThan(95);
  expect(
    await bar.locator('i').evaluate((fill) => (fill as unknown as { same?: boolean }).same),
  ).toBe(true);

  await page.getByRole('tab', { name: 'Options' }).filter({ visible: true }).click();
  const box = page.getByLabel('Evaluation bar after a game').filter({ visible: true });
  await expect(box).toBeChecked();
  await box.uncheck();
  await expect(bar).toHaveCount(0);
  await page.reload();
  await expect(page.getByTestId('playback')).toBeVisible({ timeout: 30_000 });
  await expect(bar).toHaveCount(0);
});

test('the bar moves once a turn, when the turn is complete', async ({ page }) => {
  await openRecord(page);
  await expect(page.getByTestId('chance')).toBeVisible();
  const caption = page.locator('.timeline-caption');
  const next = page.getByRole('button', { name: 'Next action' });
  let value = await page.evaluate<number>(share);
  let [inside, moves] = [0, 0];
  while (await next.isEnabled()) {
    await next.click();
    const [, at, of] = /· (\d+) of (\d+) ·/.exec(await caption.innerText()) ?? [];
    const now = await page.evaluate<number>(share);
    if (at !== undefined && at !== of) {
      expect(now, await caption.innerText()).toBe(value);
      inside++;
    } else if (now !== value) moves++;
    value = now;
  }
  expect(inside).toBeGreaterThan(5);
  expect(moves).toBeGreaterThan(5);
});

test('on a phone the bar lies under the board, off the map and the strip', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await openRecord(page);
  const box = async (selector: string) =>
    (await page.locator(selector).filter({ visible: true }).first().boundingBox())!;
  const [map, bar] = [await box('.iaf-map svg.iaf-svg'), await box('.chance')];
  const strip = await box('[data-testid="player-0"]');
  expect(bar.width).toBeGreaterThan(300);
  expect(bar.y).toBeGreaterThanOrEqual(map.y + map.height + 2);
  expect(bar.y + bar.height).toBeLessThanOrEqual(strip.y - 2);
});

test('the mouse on a cell shows its coordinates and what it holds', async ({ page }) => {
  await openRecord(page);
  await page.getByRole('button', { name: 'Next action' }).click();
  const map = (await view(page).locator('.iaf-map').boundingBox())!;
  const over = (x: number, y: number) =>
    page.mouse.move(map.x + ((x + 0.5) * map.width) / 12, map.y + ((y + 0.5) * map.height) / 12);
  const note = view(page).getByTestId('cell-note').locator('span');
  await expect(note).toHaveCount(0);
  await over(0, 0);
  await expect(note).toHaveText('0, 0HQ');
  await over(1, 0);
  await expect(note).toHaveText('1, 0Level 1 unit');
  await page.mouse.move(map.x + map.width + 60, map.y + 60);
  await expect(note).toHaveCount(0);
});

test('the bar turned off in a replay is off in the finished game of the Play tab too', async ({
  page,
}) => {
  test.setTimeout(120_000);
  await open(page, '/#/game/ice-and-fire');
  const dialog = page.getByRole('dialog', { name: 'Game setup' });
  await expect(dialog).toBeVisible({ timeout: 30_000 });
  await dialog.getByRole('button', { name: 'Human vs human' }).click();
  await dialog.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByRole('button', { name: 'End turn' })).toBeVisible({ timeout: 60_000 });
  await page.getByRole('button', { name: 'Resign' }).click();
  await page.getByRole('button', { name: 'Confirm resign' }).click();
  const bar = page.getByTestId('chance').filter({ visible: true });
  await expect(bar).toHaveCount(1);
  const played = new URL(page.url()).hash;

  // The Play tab stays in the page behind the replay: no reload reads the setting again.
  await openRecord(page);
  await expect(bar).toHaveCount(1);
  await page.getByRole('tab', { name: 'Options' }).filter({ visible: true }).click();
  await page.getByLabel('Evaluation bar after a game').filter({ visible: true }).uncheck();
  await expect(bar).toHaveCount(0);
  await page.goto(`/${played}`);
  await expect(page.getByRole('button', { name: 'Rematch' })).toBeVisible();
  await expect(bar).toHaveCount(0);
});
