import { readFile } from 'node:fs/promises';
import { expect, test } from '@playwright/test';
import { open, openRecord } from './iceAndFire';

// Reading a game of A Code of Ice and Fire, with the real rules (the browser engine).

test('the move list says each action in a few characters, one a line, the raw text in the title', async ({
  page,
}) => {
  await page.setViewportSize({ width: 1366, height: 768 });
  await openRecord(page);
  const list = page.getByLabel('Moves', { exact: true }).filter({ visible: true });
  const first = list.locator('button').first();
  await expect(first).toHaveAttribute('title', /^(MOVE|TRAIN|BUILD|WAIT)/);
  await expect(list).not.toContainText(/MOVE \d|TRAIN \d/);
  await expect(list).toContainText(/L\d at \d+,\d+/);
  // No action is broken over two lines, and none sticks out of its cell.
  const broken = await page.evaluate<string[]>(`
    [...document.querySelectorAll('.moves button .action')]
      .filter((line) => line.offsetParent !== null)
      .filter((line) =>
        line.getClientRects()[0].height > 24 ||
        line.scrollWidth > line.clientWidth + 1 ||
        line.getBoundingClientRect().right >
          line.closest('button').getBoundingClientRect().right + 0.5)
      .map((line) => line.textContent)
  `);
  expect(broken).toEqual([]);
});

test("a file of the other game is named, with a link to that game's history", async ({ page }) => {
  const buffer = await readFile(new URL('./ice-and-fire-game.json', import.meta.url));
  await open(page, '/#/game/uttt/history');
  await page
    .getByLabel('Load game files')
    .setInputFiles({ name: 'game.json', mimeType: 'application/json', buffer });
  const note = page.getByRole('status').filter({ hasText: 'A Code of Ice and Fire' });
  await expect(note).toContainText('Imported 1 game of A Code of Ice and Fire');
  await note.getByRole('link').click();
  await expect(page).toHaveURL(/#\/game\/ice-and-fire\/history$/);
  await expect(page.getByTestId('history-row')).toHaveCount(1);
});
