import { expect, test, type Page } from '@playwright/test';
import { isolated, open, openRecord, view } from './iceAndFire';
import { releasesOf } from './releases';

const [NEWEST, SECOND] = releasesOf('ice-and-fire') as [string, string, ...string[]];

test('a record is loaded into the history and stepped through on the game screen', async ({
  page,
}) => {
  await openRecord(page);
  const board = view(page);
  const units = view(page).locator('.unit');
  const next = page.getByRole('button', { name: 'Next action' });

  // The start: red to move, nothing on the map but the two HQs, no last answer.
  await expect(page.getByRole('button', { name: 'First move' })).toBeVisible();
  await expect(board).toHaveAttribute('aria-label', /turn 1 \/ 100, Red to move/);
  await expect(view(page).locator('.building')).toHaveCount(2);
  await expect(units).toHaveCount(0);
  await expect(view(page).locator('.iaf-answer')).toHaveText('');

  // Red trains two units, one after the other: each appears with a ring, and its action is named.
  await next.click();
  await expect(units).toHaveCount(1);
  await expect(view(page).locator('.iaf-answer')).toHaveText('Red: Train level 1 at (1, 0)');
  await expect(board).toHaveAttribute('aria-label', /Red to move/);
  await next.click();
  await expect(units).toHaveCount(2);
  await expect(view(page).locator('.unit.r')).toHaveCount(2);
  await expect(view(page).locator('.trained')).toHaveCount(2);
  await expect(view(page).locator('.iaf-answer')).toHaveText('Red: Train level 1 at (2, 0)');
  await expect(board).toHaveAttribute('aria-label', /Blue to move/);

  // Blue trains one.
  await next.click();
  await expect(view(page).locator('.unit.b')).toHaveCount(1);
  await expect(view(page).locator('.iaf-answer')).toHaveText('Blue: Train level 2 at (11, 10)');

  // Red moves both: a streak for each move, and the rings are gone.
  await next.click();
  await expect(view(page).locator('.move')).toHaveCount(1);
  await next.click();
  await expect(view(page).locator('.move')).toHaveCount(2);
  await expect(view(page).locator('.trained')).toHaveCount(0);
  await expect(view(page).locator('.iaf-answer')).toHaveText('Red: Level 1: (1, 0) → (1, 1)');

  // The end: the capture of blue's HQ, in the result and on the board.
  await page.getByRole('button', { name: 'Last move' }).click();
  await expect(page.getByTestId('result').filter({ visible: true })).toContainText(
    "Red captured Blue's HQ.",
  );
  await expect(view(page).locator('.iaf-turn .to-move')).toHaveText('Game over');
  await expect(page.getByTestId('result').filter({ visible: true })).toContainText(
    '1–0 · Red wins',
  );

  // The seats are Red and Blue, not X and O.
  await expect(page.getByTestId('player-0').filter({ visible: true })).toContainText('Red');
  await expect(page.getByTestId('player-1').filter({ visible: true })).toContainText('Blue');
});

test('the board fits a phone: no sideways scrolling at 360 px wide', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 740 });
  await openRecord(page);
  await page.getByRole('button', { name: 'Next action' }).click();
  await page.getByRole('button', { name: 'Next action' }).click();
  await expect(view(page).locator('.unit')).toHaveCount(2);
  const box = await view(page).boundingBox();
  expect(box).not.toBeNull();
  expect(box!.x).toBeGreaterThanOrEqual(0);
  expect(box!.x + box!.width).toBeLessThanOrEqual(360);
  const wider = await page.evaluate<boolean>(
    'document.documentElement.scrollWidth > document.documentElement.clientWidth',
  );
  expect(wider).toBe(false);
});

test('on a phone the Play page fits the screen: the map, the strips, the turn and a bar, never a scroll', async ({
  page,
}) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page, '/#/game/ice-and-fire');
  const dialog = page.getByRole('dialog', { name: 'Game setup' });
  await expect(dialog).toBeVisible({ timeout: 30_000 });
  await dialog.getByLabel('Release', { exact: true }).selectOption('ice-and-fire-random');
  await dialog.getByRole('button', { name: 'Play Red' }).click();
  await dialog.getByRole('button', { name: 'Start' }).click();
  const panel = page.getByRole('region', { name: 'Your turn' });
  await expect(panel).toBeVisible({ timeout: 120_000 });

  // The page is the screen: nothing to scroll, either way.
  const fits = () =>
    page.evaluate<boolean>(
      'document.documentElement.scrollHeight <= innerHeight && document.documentElement.scrollWidth <= innerWidth',
    );
  expect(await fits()).toBe(true);
  // On a tall phone the map spans the width, square, with the coordinates off by default.
  const map = await page.getByRole('application', { name: /^Turn editor map/ }).boundingBox();
  expect(map).not.toBeNull();
  expect(map!.x).toBeLessThanOrEqual(12);
  expect(map!.width).toBeGreaterThanOrEqual(390 - 24);
  expect(Math.abs(map!.height - map!.width)).toBeLessThanOrEqual(1);
  // The opponent's strip is above the map and ours below, as in a chess app.
  const top = await page.getByTestId('player-1').boundingBox();
  const bottom = await page.getByTestId('player-0').boundingBox();
  expect(top!.y + top!.height).toBeLessThanOrEqual(map!.y);
  expect(bottom!.y).toBeGreaterThanOrEqual(map!.y + map!.height);
  await expect(page.getByLabel('Moves', { exact: true })).toBeHidden();
  // One bar at the bottom: its buttons, with their names under their icons, then End turn, large,
  // at its right.
  const end = await panel.getByRole('button', { name: 'End turn' }).boundingBox();
  const bar = await page.locator('.phone-bar').boundingBox();
  const last = await page.getByRole('button', { name: 'Take back the last turn' }).boundingBox();
  expect(bar!.y).toBeGreaterThan(bottom!.y + bottom!.height);
  expect(bar!.y + bar!.height).toBeLessThanOrEqual(844);
  expect(end!.y).toBeGreaterThanOrEqual(bar!.y);
  expect(end!.x).toBeGreaterThanOrEqual(last!.x + last!.width);
  expect(end!.x + end!.width).toBeLessThanOrEqual(390);
  expect(end!.y + end!.height).toBeLessThanOrEqual(844);
  expect(end!.width).toBeGreaterThan(390 / 3);
  expect(end!.height).toBeGreaterThanOrEqual(44);
  await expect(page.locator('.phone-bar')).toContainText('Options');
  // Nothing of the turn reaches under the bar, and the bar's steps are not covered.
  const turn = await panel.boundingBox();
  expect(turn!.y + turn!.height).toBeLessThanOrEqual(bar!.y);
  const onTop = (label: string) =>
    page.evaluate<boolean>(`(() => {
      const button = document.querySelector('.phone-bar [aria-label="${label}"]');
      const box = button.getBoundingClientRect();
      return button.contains(document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2));
    })()`);
  expect(await onTop('Step back')).toBe(true);
  // Takeback is in the bar too, with nothing to take back yet.
  const takeback = page.getByRole('button', { name: 'Take back the last turn' });
  expect(await onTop('Take back the last turn')).toBe(true);
  await expect(takeback).toBeDisabled();

  // Little text: the figures are chips in the strips, and the turn counter is in the top bar.
  const ours = page.getByTestId('player-0');
  await expect(ours.getByRole('img', { name: /^\d+ gold, income [+-]\d+$/ })).toBeVisible();
  await expect(ours.getByRole('img', { name: /^military power \d+$/ })).toBeVisible();
  await expect(page.locator('.phone-turn')).toHaveText('Turn 1/100');
  const counter = await page.locator('.phone-turn').boundingBox();
  expect(counter!.y + counter!.height).toBeLessThanOrEqual(map!.y);
  const gold = await ours.getByRole('img', { name: /gold/ }).getAttribute('aria-label');

  // A tap on the cell right of the HQ lists its actions under the map, not over it.
  const cell = map!.width / 12;
  await page.mouse.click(map!.x + 1.5 * cell, map!.y + 0.5 * cell);
  const actions = page.getByRole('group', { name: 'Actions at 1, 0' });
  await expect(actions).toBeVisible();
  await expect(page.locator('.iaf-picker')).toBeHidden();
  const row = await actions.boundingBox();
  expect(row!.y).toBeGreaterThanOrEqual(bottom!.y + bottom!.height);
  expect(row!.y + row!.height).toBeLessThanOrEqual(bar!.y);
  expect(await fits()).toBe(true);
  await actions.getByRole('button', { name: /^Level 1 at 1, 0/ }).click();
  await expect(actions).toBeHidden();
  const listed = panel.getByRole('list', { name: 'Actions of this turn' });
  await expect(listed).toBeVisible();
  // Our gold counts the training.
  await expect(ours.getByRole('img', { name: /gold/ })).not.toHaveAttribute('aria-label', gold!);

  // A cell's choices are in view, whole, and the listed actions with them; where the browser's own
  // bars leave a short screen, the choices take the actions' place until they are closed.
  for (const height of [844, 664, 640]) {
    await page.setViewportSize({ width: 390, height });
    const board = await page.getByRole('application', { name: /^Turn editor map/ }).boundingBox();
    const step = board!.width / 12;
    await page.mouse.click(board!.x + 0.5 * step, board!.y + 1.5 * step);
    const choices = page.getByRole('group', { name: 'Actions at 0, 1' });
    await expect(choices).toBeVisible();
    const together = height >= 740;
    await expect(listed).toBeVisible({ visible: together });
    // Whether the chips (when they are there) are whole between our strip and `below`.
    const chipFits = async (below: number) => {
      const chip = (await listed.getByRole('listitem').first().boundingBox())!;
      const strip = (await ours.boundingBox())!;
      return chip.y >= strip.y + strip.height && chip.height >= 40 && chip.y + chip.height <= below;
    };
    // The chip and the row slide in: their places count once they are still.
    await expect
      .poll(
        async () => {
          const pieces = (await choices.boundingBox())!;
          const strip = (await ours.boundingBox())!;
          const foot = (await page.locator('.phone-bar').boundingBox())!;
          return (
            pieces.y >= strip.y + strip.height &&
            pieces.y + pieces.height <= foot.y &&
            (!together || (await chipFits(pieces.y)))
          );
        },
        { message: `at ${height} px` },
      )
      .toBe(true);
    expect(await fits()).toBe(true);
    await choices.getByRole('button', { name: 'Close the actions' }).click();
    await expect(choices).toBeHidden();
    await expect(listed).toBeVisible();
    await expect
      .poll(async () => chipFits((await page.locator('.phone-bar').boundingBox())!.y))
      .toBe(true);
  }

  // On the narrowest phones nothing is clipped: each part of the top bar and of the strips ends
  // inside its box (both hide what overflows, so the page itself would not scroll).
  await page.setViewportSize({ width: 320, height: 640 });
  const clipped = () =>
    page.evaluate<string[]>(`(() => {
      const out = [];
      const boxes = [
        document.querySelector('.top'),
        document.querySelector('.phone-bar'),
        ...document.querySelectorAll('.game.play .player'),
      ];
      for (const box of boxes) {
        const outer = box.getBoundingClientRect();
        for (const child of box.children) {
          const inner = child.getBoundingClientRect();
          if (inner.width > 0 && (inner.left < outer.left - 0.5 || inner.right > outer.right + 0.5))
            out.push(box.className + ' > ' + child.className);
        }
      }
      const turn = document.querySelector('.phone-turn').getBoundingClientRect();
      const tabs = document.querySelector('.top .tabs').getBoundingClientRect();
      if (tabs.right > turn.left) out.push('tabs under the turn counter');
      return out;
    })()`);
  expect(await clipped()).toEqual([]);
  // With actions listed, Take back undoes the last one.
  expect(await onTop('Undo the last action')).toBe(true);
  expect(await onTop('Step back')).toBe(true);
  expect(await fits()).toBe(true);
  await page.setViewportSize({ width: 390, height: 844 });

  // End turn, then take it back from the bar: the turn and the unit are gone.
  await panel.getByRole('button', { name: 'End turn' }).click();
  await expect(page.locator('.phone-turn')).toHaveText('Turn 2/100', { timeout: 60_000 });
  await expect(takeback).toBeEnabled();
  expect(await onTop('Take back the last turn')).toBe(true);
  await takeback.click();
  // A played turn is removed only when asked again.
  await page.getByRole('button', { name: 'Take back turn?' }).click();
  await expect(page.locator('.phone-turn')).toHaveText('Turn 1/100');
  // The bot replays its turns first; then the turn is ours again, with no action listed.
  await expect(panel.getByRole('button', { name: 'End turn' })).toBeVisible({ timeout: 60_000 });
  await expect(panel.getByRole('list', { name: 'Actions of this turn' })).toBeHidden();
  await expect(takeback).toBeDisabled();

  // The table's buttons are in the menu; after a resignation the result is shown, still in one screen.
  const options = page.getByRole('button', { name: 'Options' });
  await options.click();
  await expect(options).toHaveAttribute('aria-expanded', 'true');
  await page.getByRole('button', { name: 'Resign', exact: true }).click();
  await page.getByRole('button', { name: 'Confirm resign' }).click();
  await expect(page.getByTestId('result')).toBeVisible();
  await expect(page.getByTestId('result')).toContainText('wins');
  await expect(options).toHaveAttribute('aria-expanded', 'false');
  await expect(page.getByRole('button', { name: 'Previous action' })).toBeVisible();
  expect(await fits()).toBe(true);
  const after = await page.getByTestId('end-block').boundingBox();
  const playback = await page.getByTestId('playback').boundingBox();
  expect(after!.y + after!.height).toBeLessThanOrEqual(playback!.y);
});

test('the board is drawn with the default themes, and the choice is made in the theme gallery and remembered', async ({
  page,
}) => {
  await openRecord(page);
  const board = view(page);
  await expect(board).toHaveAttribute('data-pieces', 'lava');
  await expect(board).toHaveAttribute('data-board', 'scandinavian');
  // Every cell has a ground image, a file of the build.
  const tiles = board.locator('image.tile');
  await expect(tiles).toHaveCount(144);
  expect(
    await tiles.evaluateAll((images) =>
      images.every((image) => /\.svg$/.test(image.getAttribute('href') ?? '')),
    ),
  ).toBe(true);

  await page.getByRole('button', { name: 'Theme', exact: true }).click();
  const gallery = page.getByRole('dialog', { name: 'Theme' });
  const pieces = gallery.getByRole('group', { name: 'Pieces' });
  const ground = gallery.getByRole('group', { name: 'Board' });
  const pressed = { pressed: true } as const;
  await expect(pieces.getByRole('button', pressed)).toHaveText('Lava and glacier');
  await expect(ground.getByRole('button', pressed)).toHaveText('Scandinavian');
  await expect(pieces.getByRole('button')).toHaveText([
    'Lava and glacier',
    'Storybook',
    'Ink and watercolour',
    'Japanese print',
    'Bauhaus',
    'Scandinavian minimal',
    'Art deco',
    'Slate',
    'Chess club',
    'Staff map',
    'Origami',
    'Greek vase',
    'Stained glass',
    'Kupka',
    'Klimt',
    'Azulejos',
    'Pixels',
    'Art nouveau',
  ]);

  // The board changes at once, behind the gallery, which stays open to try several.
  await pieces.getByRole('button', { name: 'Storybook' }).click();
  await ground.getByRole('button', { name: 'Japanese' }).click();
  await expect(board).toHaveAttribute('data-pieces', 'storybook');
  await expect(board).toHaveAttribute('data-board', 'japanese');
  // The page's keys do not act while the gallery has the focus: the board stays on its frame.
  const label = await board.getAttribute('aria-label');
  await page.keyboard.press('ArrowRight');
  expect(await board.getAttribute('aria-label')).toBe(label);
  // Tab stays in the gallery.
  for (let i = 0; i < 20; i++) await page.keyboard.press('Tab');
  await expect(gallery.locator(':focus')).toHaveCount(1);
  await page.keyboard.press('Escape');
  await expect(gallery).toBeHidden();

  await page.reload();
  await expect.poll(() => isolated(page), { timeout: 30_000 }).toBe(true);
  await expect(view(page)).toHaveAttribute('data-pieces', 'storybook');
  await expect(view(page)).toHaveAttribute('data-board', 'japanese');
  await page.getByRole('button', { name: 'Theme', exact: true }).click();
  await expect(pieces.getByRole('button', pressed)).toHaveText('Storybook');
});

/** Whether an element shows all of its text. */
const whole = (element: {
  scrollWidth: number;
  scrollHeight: number;
  clientWidth: number;
  clientHeight: number;
}) => element.scrollWidth <= element.clientWidth && element.scrollHeight <= element.clientHeight;

/** Starts a human against human game and waits for the first turn's panel. */
async function twoHumans(page: Page, timed = false) {
  await open(page, '/#/game/ice-and-fire');
  const dialog = page.getByRole('dialog', { name: 'Game setup' });
  await expect(dialog).toBeVisible({ timeout: 30_000 });
  await dialog.getByRole('button', { name: 'Human vs human' }).click();
  if (timed) await dialog.getByRole('checkbox', { name: 'Time limit' }).check();
  await dialog.getByRole('button', { name: 'Start' }).click();
  const panel = page.getByRole('region', { name: 'Your turn' });
  await expect(panel).toBeVisible({ timeout: 60_000 });
  return panel;
}

test('the listed actions: a press marks the cell, and a phone says why one was refused', async ({
  page,
}) => {
  test.setTimeout(120_000);
  const panel = await twoHumans(page);
  const map = page.getByRole('application', { name: /^Turn editor map/ });
  const list = panel.getByRole('list', { name: 'Actions of this turn' });
  // Red trains two units and blue waits; then red sends both onto its own HQ, which refuses them.
  for (const [x, y] of [
    [1, 0],
    [0, 1],
  ]) {
    await map.locator(`[data-cell="${x},${y}"]`).click();
    await page
      .getByRole('group', { name: `Actions at ${x}, ${y}` })
      .filter({ visible: true })
      .getByRole('button', { name: /^Level 1/ })
      .click();
  }
  const end = panel.getByRole('button', { name: 'End turn' });
  await end.click();
  await expect(panel.getByRole('heading', { name: 'Your turn as Blue' })).toBeVisible();
  // A turn with no action asks for a second press.
  await end.click();
  await expect(page.getByRole('button', { name: 'End turn with no action?' })).toBeVisible();
  // Sooner, it would be a double click.
  await page.waitForTimeout(260);
  await end.click();
  await expect(panel.getByRole('heading', { name: 'Your turn as Red' })).toBeVisible();
  for (const cell of ['1,0', '0,1']) {
    await map.locator(`[data-cell="${cell}"]`).click();
    await map.locator('[data-cell="0,0"]').click();
  }
  await expect(list.getByRole('listitem')).toHaveCount(2);
  await expect(list.getByRole('img', { name: 'refused' })).toHaveCount(2);

  // The mouse marks a cell while it is on the action; a press keeps the mark.
  const first = list.getByRole('button', { name: /^Level 1: \(1, 0\) → \(0, 0\)/ });
  const marked = map.locator('.edit-marks .marked');
  await first.click();
  await expect(marked).toHaveCount(1);
  await expect(first).toHaveAttribute('aria-pressed', 'true');
  await page.mouse.move(0, 0);
  await expect(marked).toHaveCount(1);
  await first.click();
  await page.mouse.move(0, 0);
  await expect(marked).toHaveCount(0);

  // Here each refused action has its reason under it, once; on a phone, one line says the last
  // one's, or that of the action pressed.
  const refusal = panel.locator('.refusal');
  await expect(refusal).toBeHidden();
  await expect(list.locator('.reason').first()).toBeVisible();
  await page.setViewportSize({ width: 390, height: 664 });
  await expect(refusal).toContainText('Level 1: (0, 1) → (0, 0) is left out');
  await first.click();
  await expect(refusal).toContainText('Level 1: (1, 0) → (0, 0) is left out');
  for (const viewport of [
    { width: 390, height: 664 },
    { width: 360, height: 640 },
    { width: 320, height: 568 },
  ]) {
    const name = `${viewport.width}x${viewport.height}`;
    await page.setViewportSize(viewport);
    const line = await refusal.boundingBox();
    const bar = await page.locator('.phone-bar').boundingBox();
    expect(line!.y + line!.height, name).toBeLessThanOrEqual(bar!.y);
    expect(await refusal.evaluate(whole), name).toBe(true);
  }
});

test('a phone held sideways shows the whole map beside the turn, and an upright tablet a wide one', async ({
  page,
}) => {
  test.setTimeout(120_000);
  const panel = await twoHumans(page, true);
  const map = page.getByRole('application', { name: /^Turn editor map/ });

  for (const viewport of [
    { width: 844, height: 390 },
    { width: 667, height: 375 },
  ]) {
    const name = `${viewport.width}x${viewport.height}`;
    await page.setViewportSize(viewport);
    const board = await map.boundingBox();
    expect(board!.y + board!.height, name).toBeLessThanOrEqual(viewport.height);
    expect(board!.height, name).toBeGreaterThan(viewport.height * 0.8);
    for (const part of [
      page.getByTestId('player-1'),
      panel,
      page.getByTestId('player-0'),
      page.locator('.phone-bar'),
      panel.getByRole('button', { name: 'End turn' }),
    ]) {
      const box = await part.boundingBox();
      expect(box!.x, name).toBeGreaterThanOrEqual(board!.x + board!.width);
      expect(box!.x + box!.width, name).toBeLessThanOrEqual(viewport.width);
      expect(box!.y + box!.height, name).toBeLessThanOrEqual(viewport.height);
    }
    // The names under the bar's icons never run into each other.
    const names = await page.locator('.phone-bar small').filter({ visible: true }).all();
    const boxes = await Promise.all(names.map((each) => each.boundingBox()));
    for (let i = 1; i < boxes.length; i++) {
      expect(boxes[i]!.x, name).toBeGreaterThanOrEqual(boxes[i - 1]!.x + boxes[i - 1]!.width);
    }
  }

  // In a small or low window the players' names keep their room, and nothing covers them.
  const figures = async (viewport: { width: number; height: number }) => {
    const name = `${viewport.width}x${viewport.height}`;
    await page.setViewportSize(viewport);
    for (const seat of [0, 1]) {
      const strip = page.getByTestId(`player-${seat}`);
      if (viewport.width >= 1280) {
        // A wide window has cards beside the board: the name, the clock, the figures and the
        // pieces, one under the other, none cut nor over another.
        const card = (await strip.boundingBox())!;
        let foot = card.y;
        for (const part of ['.id', '.clock', '.figures', '.army']) {
          const box = (await strip.locator(part).boundingBox())!;
          expect(box.y, `${name}, ${part}`).toBeGreaterThanOrEqual(foot);
          expect(box.x, `${name}, ${part}`).toBeGreaterThanOrEqual(card.x);
          expect(box.x + box.width, `${name}, ${part}`).toBeLessThanOrEqual(card.x + card.width);
          foot = box.y + box.height;
        }
        expect(foot, name).toBeLessThanOrEqual(card.y + card.height);
        for (const cell of await strip.locator('.figures dt, .figures dd').all()) {
          expect(await cell.evaluate(whole), `${name}, the figures`).toBe(true);
        }
        expect(await strip.locator('.clock').evaluate(whole), `${name}, the clock`).toBe(true);
        continue;
      }
      const [card, id, stats, clock] = await Promise.all(
        [strip, strip.locator('.id'), strip.locator('.stats'), strip.locator('.clock')].map(
          (each) => each.boundingBox(),
        ),
      );
      expect(stats!.x, name).toBeGreaterThanOrEqual(id!.x + id!.width);
      expect(clock!.x, name).toBeGreaterThanOrEqual(stats!.x + stats!.width);
      expect(clock!.x + clock!.width, name).toBeLessThanOrEqual(card!.x + card!.width);
      expect(await strip.locator('.clock').evaluate(whole), `${name}, the clock`).toBe(true);
    }
  };
  const windows = [
    { width: 1280, height: 600 },
    { width: 1024, height: 600 },
    { width: 1001, height: 500 },
    { width: 850, height: 900 },
    { width: 1366, height: 650 },
  ];
  for (const viewport of windows) {
    await figures(viewport);
    for (const seat of [0, 1]) {
      const name = page.getByTestId(`player-${seat}`).locator('.id b');
      expect(await name.evaluate(whole), `${viewport.width}x${viewport.height}`).toBe(true);
    }
  }

  await page.setViewportSize({ width: 820, height: 1180 });
  const board = await map.boundingBox();
  const turn = await panel.boundingBox();
  expect(board!.width).toBeGreaterThan(820 * 0.7);
  expect(turn!.y).toBeGreaterThanOrEqual(board!.y + board!.height);
  expect(turn!.y + turn!.height).toBeLessThanOrEqual(1180);

  // Under a narrow window's small map, the turn's buttons stay in their half of the panel.
  for (const viewport of [
    { width: 850, height: 900 },
    { width: 801, height: 1000 },
    { width: 900, height: 1000 },
  ]) {
    await page.setViewportSize(viewport);
    const room = await panel.boundingBox();
    for (const button of await panel.locator('.row .btn').all()) {
      const box = await button.boundingBox();
      expect(box!.x + box!.width, `${viewport.width}x${viewport.height}`).toBeLessThanOrEqual(
        room!.x + room!.width,
      );
    }
  }

  // A long name is cut, never the figures nor the clock.
  for (const seat of [0, 1]) {
    await page
      .getByTestId(`player-${seat}`)
      .locator('.id b')
      .evaluate((element) => (element.textContent = 'ice-and-fire-v100'));
  }
  for (const viewport of [
    ...windows,
    { width: 390, height: 664 },
    { width: 320, height: 568 },
    { width: 667, height: 375 },
    { width: 568, height: 320 },
  ]) {
    await figures(viewport);
  }
});

test('on a wide screen a card beside the board counts each player’s figures and pieces, in the chosen themes', async ({
  page,
}) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1366, height: 650 });
  const panel = await twoHumans(page);
  const red = page.getByTestId('player-0');
  const blue = page.getByTestId('player-1');
  await expect(red.locator('.figures > div')).toHaveText([
    /^Gold\d+$/,
    'Income+1',
    'Upkeep0',
    /^Power\d+$/,
  ]);
  await expect(red.locator('.army li')).toHaveCount(5);
  await expect(red.locator('.army li').first()).toHaveText('Level 1 units: 0');
  // The strip's own chips are not there twice.
  await expect(red.locator('.stats')).toBeHidden();

  // Red lists a training: its card counts the unit and what it costs at once, and Blue's does not.
  const map = page.getByRole('application', { name: /^Turn editor map/ });
  const box = (await map.boundingBox())!;
  const cell = box.width / 12;
  await page.mouse.click(box.x + cell * 1.5, box.y + cell * 0.5);
  await page
    .getByRole('button', { name: /^(Train )?level 1/i })
    .first()
    .click();
  await expect(red.locator('.army li').first()).toHaveText('Level 1 units: 1');
  await expect(red.locator('.figures > div').nth(2)).toHaveText('Upkeep1');
  await expect(blue.locator('.army li').first()).toHaveText('Level 1 units: 0');
  await expect(panel).toBeVisible();

  // The gallery leaves the cards in view, and each choice shows on them.
  const banner = red.locator('.banner');
  const hq = banner.locator('img');
  const oldTile = await banner.getAttribute('style');
  const oldHq = (await hq.getAttribute('src'))!;
  await page.getByRole('button', { name: 'Theme' }).click();
  const gallery = page.getByRole('dialog', { name: 'Theme' });
  const right = (await gallery.boundingBox())!.x;
  for (const card of [red, blue]) {
    const place = (await card.boundingBox())!;
    expect(place.x + place.width).toBeLessThanOrEqual(right);
  }
  await gallery
    .getByRole('group', { name: 'Board' })
    .getByRole('button', { name: 'Art deco' })
    .click();
  await expect(red).toHaveCSS('background-color', 'rgb(107, 26, 18)');
  await expect(banner).not.toHaveAttribute('style', oldTile!);
  await gallery
    .getByRole('group', { name: 'Pieces' })
    .getByRole('button', { name: 'Japanese print' })
    .click();
  await expect(hq).not.toHaveAttribute('src', oldHq);
});

// How many of the cards' clocks the message covers, and the room between two neighbour figures of a
// card when each has four digits; null when no message is shown.
const MEASURE = `(() => {
  const toast = document.querySelector('.toast')?.getBoundingClientRect();
  if (!toast) return null;
  const box = (element) => {
    const range = document.createRange();
    range.selectNodeContents(element);
    return range.getBoundingClientRect();
  };
  const covered = [...document.querySelectorAll('.seat-card .clock')].map(box).filter((at) =>
    at.left < toast.right && at.right > toast.left && at.top < toast.bottom && at.bottom > toast.top);
  const gaps = [...document.querySelectorAll('.seat-card')].flatMap((card) => {
    const row = [...card.querySelectorAll('.figures dd')].map((figure) => {
      const text = figure.textContent;
      figure.textContent = '1234';
      const at = box(figure);
      figure.textContent = text;
      return at;
    });
    return row.slice(1).map((at, i) => at.left - row[i].right);
  });
  return { covered: covered.length, gaps };
})()`;

test('on a wide screen a message leaves the cards’ clocks in view, and long figures stay apart', async ({
  page,
}) => {
  test.setTimeout(240_000);
  const sizes = [
    { width: 1280, height: 760 },
    { width: 1366, height: 650 },
    { width: 1440, height: 900 },
    { width: 1536, height: 960 },
    { width: 1912, height: 852 },
  ];
  await page.setViewportSize(sizes[0]!);
  await open(page, '/#/game/ice-and-fire');
  const dialog = page.getByRole('dialog', { name: 'Game setup' });
  await expect(dialog).toBeVisible({ timeout: 30_000 });
  await dialog
    .getByRole('group', { name: 'Mode' })
    .getByRole('button', { name: 'Bot vs bot' })
    .click();
  await dialog.getByLabel(/^Red \(moves first\)/).selectOption('ice-and-fire-bronze');
  await dialog.getByLabel('Blue', { exact: true }).selectOption('ice-and-fire-random');
  await page.evaluate(`IDBObjectStore.prototype.put = () => {
    throw new Error('the history is full');
  }`);
  await dialog.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByTestId('playback')).toBeVisible({ timeout: 180_000 });

  // The game could not be saved by itself: the button says why, in a message that stays 2.6 s, so
  // every size is measured at once, with four digits in each figure.
  await page.getByRole('button', { name: 'Save', exact: true }).click();
  await expect(page.locator('.toast')).toBeVisible();
  for (const size of sizes) {
    const name = `${size.width}x${size.height}`;
    await page.setViewportSize(size);
    const found = await page.evaluate<{ covered: number; gaps: number[] } | null>(MEASURE);
    expect(found, `${name}: the message is shown`).not.toBeNull();
    expect(found!.covered, `${name}: clocks under the message`).toBe(0);
    expect(found!.gaps, name).toHaveLength(6);
    expect(Math.min(...found!.gaps), `${name}: between two figures`).toBeGreaterThanOrEqual(5);
  }
});

test('the board still fits 360 px wide with other themes chosen', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 740 });
  await openRecord(page);
  await page.evaluate(() => {
    localStorage.setItem('studio.theme.ice-and-fire.pieces', 'bauhaus');
    localStorage.setItem('studio.theme.ice-and-fire.board', 'deco');
  });
  await page.reload();
  await expect.poll(() => isolated(page), { timeout: 30_000 }).toBe(true);
  await expect(view(page)).toHaveAttribute('data-board', 'deco');
  const box = await view(page).boundingBox();
  expect(box).not.toBeNull();
  expect(box!.x).toBeGreaterThanOrEqual(0);
  expect(box!.x + box!.width).toBeLessThanOrEqual(360);
  const wider = await page.evaluate<boolean>(
    'document.documentElement.scrollWidth > document.documentElement.clientWidth',
  );
  expect(wider).toBe(false);
});

test('the setup menu offers the three modes, human against a bot first', async ({ page }) => {
  await open(page, '/#/game/ice-and-fire');
  const dialog = page.getByRole('dialog', { name: 'Game setup' });
  await expect(dialog).toBeVisible({ timeout: 30_000 });
  const modes = dialog.getByRole('group', { name: 'Mode' }).getByRole('button');
  await expect(modes).toHaveText(['Human vs human', 'Human vs bot', 'Bot vs bot']);
  await expect(dialog.getByRole('button', { name: 'Human vs bot', exact: true })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
});

test('against random: a training by keyboard, End turn, and the bot answers', async ({ page }) => {
  test.setTimeout(180_000);
  await open(page, '/#/game/ice-and-fire');
  const dialog = page.getByRole('dialog', { name: 'Game setup' });
  await expect(dialog).toBeVisible({ timeout: 30_000 });
  await dialog.getByLabel('Release', { exact: true }).selectOption('ice-and-fire-random');
  await dialog.getByRole('button', { name: 'Play Red' }).click();
  await dialog.getByRole('button', { name: 'Start' }).click();

  // The cursor starts on red's HQ at (0, 0); the cell to its right takes a level 1 unit.
  const panel = page.getByRole('region', { name: 'Your turn' });
  await expect(panel).toBeVisible({ timeout: 120_000 });
  const map = page.getByRole('application', { name: /^Turn editor map/ });
  await map.focus();
  await map.press('ArrowRight');
  await map.press('Enter');
  await page
    .getByRole('group', { name: 'Actions at 1, 0' })
    .getByRole('button', { name: /^Level 1 at 1, 0/ })
    .click();
  const actions = panel.getByRole('list', { name: 'Actions of this turn' }).getByRole('listitem');
  await expect(actions).toHaveCount(1);
  await expect(actions.first().getByRole('img', { name: 'accepted' })).toBeVisible();

  await panel.getByRole('button', { name: 'End turn' }).click();
  // The bot answers and the editor opens again on an empty turn, with the unit on the board.
  await expect(actions).toHaveCount(0, { timeout: 60_000 });
  await expect(panel.getByRole('button', { name: 'End turn' })).toBeVisible({ timeout: 60_000 });
  await expect(page.getByRole('alert')).toHaveCount(0);

  // Looking back goes action by action too, and takes no input; the latest position is the turn.
  await page.keyboard.press('Home');
  await expect(map).toHaveCount(0);
  await expect(view(page).locator('.unit')).toHaveCount(0);
  await page.keyboard.press('ArrowRight');
  await expect(view(page).locator('.unit')).toHaveCount(1);
  await expect(view(page).locator('.iaf-answer')).toHaveText('Red: Train level 1 at (1, 0)');
  await page.keyboard.press('End');
  await expect(map).toBeVisible();
});

test('the setup menu offers the releases, then the baseline bots, the two newest releases first', async ({
  page,
}) => {
  await open(page, '/#/game/ice-and-fire');
  const dialog = page.getByRole('dialog', { name: 'Game setup' });
  await expect(dialog).toBeVisible({ timeout: 30_000 });
  await dialog
    .getByRole('group', { name: 'Mode' })
    .getByRole('button', { name: 'Bot vs bot' })
    .click();
  await expect(dialog.getByText('This game has no bot yet')).toHaveCount(0);
  const red = dialog.getByLabel(/^Red \(moves first\)/);
  const blue = dialog.getByLabel('Blue', { exact: true });
  await expect(red).toHaveValue(NEWEST);
  await expect(blue).toHaveValue(SECOND);
  // The releases first, newest first, then the baseline bots in a group, by their folder.
  await expect(red.locator(':scope > option')).toHaveText([
    `${NEWEST} (latest)`,
    ...releasesOf('ice-and-fire').slice(1),
  ]);
  await expect(red.locator('optgroup')).toHaveAttribute('label', 'Baseline bots');
  await expect(red.locator('optgroup option')).toHaveText([
    'cutter',
    'guard',
    'chain',
    'bronze',
    'wood1',
    'wood2',
    'wood3',
    'random',
  ]);
  await expect(dialog.getByRole('button', { name: 'Start' })).toBeEnabled();
});

test('the release plays random to the end in the browser and wins', async ({ page }) => {
  test.setTimeout(240_000);
  await open(page, '/#/game/ice-and-fire');
  const dialog = page.getByRole('dialog', { name: 'Game setup' });
  await expect(dialog).toBeVisible({ timeout: 30_000 });
  await dialog
    .getByRole('group', { name: 'Mode' })
    .getByRole('button', { name: 'Bot vs bot' })
    .click();
  await dialog.getByLabel('Blue', { exact: true }).selectOption('ice-and-fire-random');
  await dialog.getByRole('button', { name: 'Start' }).click();

  await expect(page.getByTestId('playback')).toBeVisible({ timeout: 180_000 });
  await expect(page.getByTestId('result').filter({ visible: true })).toContainText('Red');
  await expect(page.getByTestId('player-0').filter({ visible: true })).toContainText(NEWEST);
});

test('bronze plays random to the end in the browser, and the game is kept under their names', async ({
  page,
}) => {
  test.setTimeout(240_000);
  await open(page, '/#/game/ice-and-fire');
  const dialog = page.getByRole('dialog', { name: 'Game setup' });
  await expect(dialog).toBeVisible({ timeout: 30_000 });
  await dialog
    .getByRole('group', { name: 'Mode' })
    .getByRole('button', { name: 'Bot vs bot' })
    .click();
  await dialog.getByLabel(/^Red \(moves first\)/).selectOption('ice-and-fire-bronze');
  await dialog.getByLabel('Blue', { exact: true }).selectOption('ice-and-fire-random');
  await dialog.getByRole('button', { name: 'Start' }).click();

  // A game between two bots stays in the Play tab with its playback when it is over.
  await expect(page.getByTestId('playback')).toBeVisible({ timeout: 180_000 });
  await expect(page.getByTestId('result').filter({ visible: true })).toContainText('Red');
  await expect(page.getByTestId('player-0').filter({ visible: true })).toContainText(
    'ice-and-fire-bronze',
  );
  await expect(page.getByTestId('player-1').filter({ visible: true })).toContainText(
    'ice-and-fire-random',
  );
  // The playback opens on the first move; the last one shows the end.
  await expect(view(page).locator('.building')).toHaveCount(2);
  await page.getByRole('button', { name: 'Last move' }).click();
  await expect(view(page).locator('.iaf-turn .to-move')).toHaveText('Game over');

  // The record names the bots where a release would be, and the history lists it.
  await expect(page.getByRole('button', { name: 'In your history' })).toBeDisabled();
  await page.getByRole('link', { name: 'History', exact: true }).click();
  const rows = page.getByTestId('history-row');
  await expect(rows).toHaveCount(1);
  await expect(rows.first()).toContainText('ice-and-fire-bronze');
  await expect(rows.first()).toContainText('ice-and-fire-random');
  const filter = page.getByLabel('Release', { exact: true });
  await filter.selectOption('ice-and-fire-bronze');
  await expect(rows).toHaveCount(1);
  await filter.selectOption('ice-and-fire-wood1');
  await expect(page.getByTestId('history-empty')).toHaveText(
    'No saved game matches these filters.',
  );
});
