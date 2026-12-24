import { readFile } from 'node:fs/promises';
import { expect, type Page } from '@playwright/test';

// A game of A Code of Ice and Fire on the analysis board, by the browser engine as GitHub Pages
// serves it (nothing mocked; it runs in the project "browser-engine"): the rules program knows the
// game, reads the record and gives the frames the board draws. The record is a real game of the
// arena, bronze (red) against random (blue), ended by the capture of blue's HQ after 21 answers:
// ice-and-fire-game.json, made by `ice-and-fire-arena match --pairs 1 --seed 2 --records DIR`.

/** The board shown: the hidden Play tab draws an empty board of its own. */
export const view = (page: Page) => page.locator('.iaf').filter({ visible: true });

export async function isolated(page: Page): Promise<boolean> {
  try {
    return await page.evaluate<boolean>('crossOriginIsolated');
  } catch {
    // The page is reloading.
    return false;
  }
}

/** Opens `hash` and waits until the page is cross-origin isolated (after its one reload). */
export async function open(page: Page, hash: string): Promise<void> {
  await page.goto(hash);
  await expect.poll(() => isolated(page), { timeout: 30_000 }).toBe(true);
}

/** Loads the record into the history and opens it on the analysis board. */
export async function openRecord(page: Page): Promise<void> {
  const buffer = await readFile(new URL('./ice-and-fire-game.json', import.meta.url));
  await open(page, '/#/game/ice-and-fire/history');
  await page
    .getByLabel('Load game files')
    .setInputFiles({ name: 'ice-and-fire-game.json', mimeType: 'application/json', buffer });
  await expect(
    page.getByRole('status').filter({ hasText: 'Imported 1, 0 already there, 0 refused' }),
  ).toBeVisible();
  const rows = page.getByTestId('history-row');
  await expect(rows).toHaveCount(1);
  await expect(rows.first()).toContainText('bronze');
  await expect(rows.first()).toContainText('random');
  await rows.first().getByRole('link', { name: 'Analysis board' }).click();
  await expect(page).toHaveURL(
    /#\/game\/ice-and-fire\/analysis\/saved\/ice-and-fire-\d+-[0-9a-f]{12}$/,
  );
}
